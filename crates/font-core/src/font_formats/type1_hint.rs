//! Type 1 hint removal. Read programs through FreeType's dictionary API, never
//! copy executable PostScript from an input font into the generated dictionary.
use super::{legacy, postscript};
use crate::font_io::Result;
use freetype::{ffi, Face};
use std::ffi::c_void;

// PS_Dict_Keys in the bundled FreeType t1tables.h.
const CHAR_STRING: u32 = 8;
const SUBR: u32 = 12;
unsafe extern "C" {
    fn FT_Get_PS_Font_Value(
        face: ffi::FT_Face,
        key: u32,
        index: u32,
        value: *mut c_void,
        len: ffi::FT_Long,
    ) -> ffi::FT_Long;
}

fn filled(face: &Face) -> bool {
    const PAINT_TYPE: u32 = 3;
    let mut paint = 0u8;
    // SAFETY: PS_DICT_PAINT_TYPE returns a single FT_Byte for a live Type 1 face.
    let len = unsafe {
        FT_Get_PS_Font_Value(
            face.raw() as *const _ as _,
            PAINT_TYPE,
            0,
            std::ptr::from_mut(&mut paint).cast(),
            1,
        )
    };
    len == 1 && paint == 0
}

fn font_matrix(face: &Face) -> Result<[ffi::FT_Fixed; 4]> {
    const FONT_MATRIX: u32 = 1;
    let mut matrix = [0; 4];
    // FreeType exposes xx, xy, yx, yy normalized to the em. PostScript
    // uses xx, yx, xy, yy. Oblique faces can rely on this shear alone.
    for (value, index) in matrix.iter_mut().zip([0, 2, 1, 3]) {
        let size = std::mem::size_of::<ffi::FT_Fixed>() as ffi::FT_Long;
        // SAFETY: PS_DICT_FONT_MATRIX writes one FT_Fixed per valid index.
        let len = unsafe {
            FT_Get_PS_Font_Value(
                face.raw() as *const _ as _,
                FONT_MATRIX,
                index,
                std::ptr::from_mut(value).cast(),
                size,
            )
        };
        if len != size {
            return Err("hinting_invalid".into());
        }
    }
    Ok(matrix)
}

// FreeType appends one NUL even to binary programs.
fn program(face: &Face, key: u32, index: u32) -> Option<Vec<u8>> {
    let raw = face.raw() as *const _ as _;
    // SAFETY: the face is live. Query the size first, then supply exactly that many bytes.
    unsafe {
        let len = FT_Get_PS_Font_Value(raw, key, index, std::ptr::null_mut(), 0);
        if !(2..=65536).contains(&len) {
            return None;
        }
        let mut data = vec![0u8; len as usize];
        if FT_Get_PS_Font_Value(raw, key, index, data.as_mut_ptr().cast(), len) != len
            || data.pop() != Some(0)
        {
            return None;
        }
        Some(data)
    }
}

// Keep number encodings (including div expressions) intact. A subroutine can
// consume operands pushed by its caller or leave some for a later operator.
#[derive(Default)]
struct Strip {
    output: Vec<u8>,
    operands: Vec<(usize, Option<i32>)>,
    work: usize,
}
impl Strip {
    fn run(
        &mut self,
        bytes: &[u8],
        depth: usize,
        subr: &impl Fn(u32) -> Option<Vec<u8>>,
    ) -> Option<bool> {
        self.work += bytes.len();
        if depth > 10 || self.work > 65535 {
            return None;
        }
        let mut pos = 0;
        while pos < bytes.len() {
            let start = pos;
            let op = bytes[pos];
            pos += 1;
            if op >= 32 {
                if self.operands.len() >= 24 {
                    return None;
                }
                let value = match op {
                    32..=246 => i32::from(op) - 139,
                    247..=254 => {
                        let b = i32::from(*bytes.get(pos)?);
                        pos += 1;
                        if op < 251 {
                            (i32::from(op) - 247) * 256 + b + 108
                        } else {
                            -(i32::from(op) - 251) * 256 - b - 108
                        }
                    }
                    _ => {
                        pos += 4;
                        i32::from_be_bytes(bytes.get(start + 1..pos)?.try_into().ok()?)
                    }
                };
                self.operands.push((self.output.len(), Some(value)));
                self.output.extend_from_slice(&bytes[start..pos]);
                continue;
            }
            let code = if op == 12 {
                pos += 1;
                0x100 | u16::from(*bytes.get(pos - 1)?)
            } else {
                u16::from(op)
            };
            match code {
                1 | 3 | 0x101 | 0x102 => {
                    let count = if code < 256 { 2 } else { 6 };
                    if self.operands.len() != count {
                        return None;
                    }
                    self.output.truncate(self.operands[0].0);
                    self.operands.clear();
                }
                0x100 if self.operands.is_empty() => {} // dotsection
                0x10c => {
                    let (_, divisor) = self.operands.pop()?;
                    if divisor == Some(0) {
                        return None;
                    }
                    self.operands.last_mut()?.1 = None;
                    self.output.extend([12, 12]);
                }
                10 => {
                    let (offset, number) = self.operands.pop()?;
                    self.output.truncate(offset);
                    let id = u32::try_from(number?).ok()?;
                    if self.run(&subr(id)?, depth + 1, subr)? {
                        return Some(true);
                    }
                }
                11 if depth > 0 => return Some(false),
                // Standard hint replacement: <subr> 1 3 callothersubr pop callsubr.
                // Keep the index on our stack for the following callsubr.
                0x110 if bytes.get(pos..pos + 3)? == [12, 17, 10] => {
                    let (_, Some(3)) = self.operands.pop()? else {
                        return None;
                    };
                    let (offset, Some(1)) = self.operands.pop()? else {
                        return None;
                    };
                    self.output.truncate(offset);
                    pos += 2;
                }
                _ => {
                    let count = match code {
                        9 | 14 => 0,
                        4 | 6 | 7 | 22 => 1,
                        5 | 13 | 21 => 2,
                        30 | 31 | 0x107 => 4,
                        0x106 => 5, // seac
                        8 => 6,
                        _ => return None,
                    };
                    if self.operands.len() != count {
                        return None;
                    }
                    self.operands.clear();
                    self.output.extend_from_slice(&bytes[start..pos]);
                    if matches!(code, 14 | 0x106) {
                        return Some(true);
                    }
                }
            }
        }
        None
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 127
        && name
            .bytes()
            .all(|b| b.is_ascii_graphic() && !b"()<>[]{}/%#".contains(&b))
}

pub(crate) fn remove(bytes: &[u8], index: u32, pfb: bool) -> Result<Vec<u8>> {
    let original = legacy::legacy_import(bytes, index)?;
    let library = freetype::Library::init().map_err(|_| "font_engine_unavailable")?;
    let face = library
        .new_memory_face(bytes.to_vec(), index as isize)
        .map_err(|_| "font_invalid")?;
    let name = face.postscript_name().ok_or("hinting_invalid")?;
    let names: Vec<_> = original.glyphs.values().map(|g| g.name.clone()).collect();
    if !valid_name(&name)
        || !names.iter().all(|s| valid_name(s))
        || face.raw().face_flags & ffi::FT_FACE_FLAG_MULTIPLE_MASTERS != 0
        || !filled(&face)
    {
        return Err("hinting_unsupported".into());
    }
    let encoding = legacy::type1_encoding(&face)?;
    let matrix = font_matrix(&face)?;
    let [xx, yx, xy, yy] = matrix.map(|v| v as f64 / 65536. / f64::from(original.units_per_em));
    let b = face.raw().bbox;
    let info = legacy::type1_font_info(&face)?;
    let mut clear = format!(
        "%!PS-AdobeFont-1.0: {name} 1.0\n11 dict begin\n/FontName /{name} def\n/FontType 1 def\n/PaintType 0 def\n/FontMatrix [{xx:.12} {yx:.12} {xy:.12} {yy:.12} 0 0] readonly def\n/FontBBox [{} {} {} {}] readonly def\n{info}",
        b.xMin,b.yMin,b.xMax,b.yMax
    );
    // Adobe encoding slots are not Unicode. Multiple codes may name the same glyph.
    clear.push_str("/Encoding 256 array\n0 1 255 {1 index exch /.notdef put} for\n");
    for &(code, id) in &encoding {
        let glyph = names.get(id as usize).ok_or("hinting_invalid")?;
        if code > 255 {
            return Err("hinting_unsupported".into());
        }
        clear.push_str(&format!("dup {code} /{glyph} put\n"));
    }
    clear.push_str("readonly def\ncurrentdict end\ncurrentfile eexec\n");
    let mut budget = crate::font_io::MAX_FONT_BYTES as usize;
    let programs = original.glyphs.values().map(|g| {
        let mut strip = Strip::default();
        let data = program(&face, CHAR_STRING, g.id).ok_or("hinting_invalid")?;
        let done = strip.run(&data, 0, &|id| program(&face, SUBR, id));
        budget = budget.checked_sub(strip.work).ok_or("font_too_large")?;
        if done == Some(true) {
            Ok(strip.output)
        } else {
            // Flex and nonstandard OtherSubrs cannot be copied without their
            // PostScript definitions. Rebuild only this glyph and verify below.
            postscript::charstring(g)
        }
    });
    let output = postscript::write_type1(clear, pfb, &names, programs)?;
    drop(face);
    let actual = legacy::legacy_import(&output, 0)?;
    let checked = library
        .new_memory_face(output.clone(), 0)
        .map_err(|_| "hinting_invalid")?;
    if !original.same_font_data(&actual)
        || checked.postscript_name().as_ref() != Some(&name)
        || font_matrix(&checked)? != matrix
        || legacy::type1_encoding(&checked)? != encoding
        || legacy::type1_font_info(&checked)? != info
    {
        return Err("hinting_invalid".into());
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{hinting, hinting_preview};

    #[test]
    fn stems_in_nested_subrs_and_div_operands_are_stripped_without_rounding() {
        let mut strip = Strip::default();
        let subr = |id| match id {
            0 => Some(vec![3, 140, 10, 11]),
            1 => Some(vec![139, 149, 159, 149, 179, 149, 12, 2, 11]),
            4 => Some(vec![140, 142, 12, 16, 12, 17, 10, 11]),
            _ => None,
        };
        let input = [
            139, 248, 136, 13, 139, 159, 141, 12, 12, 139, 10, // hsbw; two args for subr 0
            140, 143, 10, 12, 0, // replace hints through subr 4; dotsection
            140, 141, 12, 12, 139, 21, 14,
        ];
        assert_eq!(strip.run(&input, 0, &subr), Some(true));
        assert_eq!(
            strip.output,
            [139, 248, 136, 13, 140, 141, 12, 12, 139, 21, 14]
        );
    }

    #[test]
    fn bounded_program_reader_rejects_recursion_and_truncated_operands() {
        for input in [
            &[139, 10][..],
            &[255, 1, 2, 3],
            &[247],
            &[12],
            &[139, 1],
            &[11],
            &[139, 139, 12, 12, 14],
        ] {
            assert_eq!(
                Strip::default().run(input, 0, &|_| Some(vec![139, 10, 11])),
                None
            );
        }
        for name in ["", "a/b", "a b", "x\nend", "foo%bar"] {
            assert!(!valid_name(name));
        }
    }

    #[test]
    fn real_stems_custom_names_and_non_unicode_encoding_round_trip() {
        let clear = "%!PS-AdobeFont-1.0: QA.Type1 1.0\n11 dict begin\n/FontName /QA.Type1 def\n/FontType 1 def\n/PaintType 0 def\n/FontMatrix [0.001 0 0.00019438 0.001 0 0] readonly def\n/FontBBox [-20 -200 700 800] readonly def\n/FontInfo 5 dict dup begin\n/FamilyName (QA) def\n/FullName (QA Bold) def\n/Weight (Bold) def\n/isFixedPitch true def\n/ItalicAngle -12 def\nend readonly def\n/Encoding 256 array\n0 1 255 {1 index exch /.notdef put} for\ndup 33 /A put\ndup 90 /logo.alt put\ndup 201 /A put\nreadonly def\ncurrentdict end\ncurrentfile eexec\n";
        let names = [".notdef".into(), "A".into(), "logo.alt".into()];
        // Preserve a nonzero sidebearing, the compact h/vlineto operators
        // and a fractional move. Rebuilding from rounded outlines cannot do this.
        let width = [149, 248, 136, 13];
        let hints = [
            139, 159, 1, 139, 159, 3, 139, 149, 159, 149, 179, 149, 12, 1,
        ];
        let outline = [140, 141, 12, 12, 139, 21, 239, 6, 239, 7, 39, 6, 9, 14];
        let hinted = [width.as_slice(), &hints, &outline].concat();
        let expected = [width.as_slice(), &outline].concat();
        for pfb in [false, true] {
            let input = postscript::write_type1(
                clear.into(),
                pfb,
                &names,
                [
                    Ok(vec![139, 139, 13, 14]),
                    Ok(hinted.clone()),
                    Ok(hinted.clone()),
                ]
                .into_iter(),
            )
            .unwrap();
            assert_eq!(hinting::export(&input, 0, false).unwrap(), input);
            let output = hinting::export(&input, 0, true).unwrap();
            assert_eq!(hinting::export(&output, 0, true).unwrap(), output);
            let library = freetype::Library::init().unwrap();
            let face = library.new_memory_face(output, 0).unwrap();
            assert_eq!(program(&face, CHAR_STRING, 1).unwrap(), expected);
            assert_eq!(program(&face, CHAR_STRING, 2).unwrap(), expected);
            assert_eq!(
                legacy::type1_encoding(&face).unwrap(),
                [(33, 1), (90, 2), (201, 1)]
            );
            let preview = hinting_preview::compare(&input, 0, "A水").unwrap();
            assert_eq!(preview.missing, 1);
            assert_eq!(preview.images.len(), 8);
            assert!(preview.auto_error.is_none());
            assert!(preview
                .images
                .iter()
                .all(|image| image::load_from_memory(image)
                    .unwrap()
                    .to_luma8()
                    .pixels()
                    .any(|p| p.0[0] < 255)));
        }
    }
}
