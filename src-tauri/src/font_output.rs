//! Preserve source basenames when exporting an existing font.
use std::path::Path;
pub fn stem(source: &Path) -> String {
    source
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Font".into())
}
pub fn filename(source: &Path, extension: &str) -> String {
    format!("{}.{}", stem(source), extension)
}
pub fn same_source(destination: &Path, source: &Path) -> bool {
    destination
        .canonicalize()
        .ok()
        .zip(source.canonicalize().ok())
        .is_some_and(|(a, b)| a == b)
}

pub fn named(
    fallback: String,
    extension: &str,
    bytes: &[u8],
    index: u32,
    use_postscript_name: bool,
) -> String {
    if use_postscript_name && extension != "cmap" {
        if let Some(name) = font_core::font_names::embedded_postscript_name(bytes, index) {
            if !name.is_empty()
                && name.len() <= 200
                && !name.starts_with('.')
                && !name.ends_with('.')
                && name
                    .bytes()
                    .all(|c| c.is_ascii_graphic() && !b"/\\:*?\"<>|".contains(&c))
            {
                let device = name
                    .split('.')
                    .next()
                    .unwrap_or_default()
                    .to_ascii_uppercase();
                if !matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                    && !((device.starts_with("COM") || device.starts_with("LPT"))
                        && device.len() == 4
                        && device.as_bytes()[3].is_ascii_digit())
                {
                    return if extension.is_empty() {
                        name
                    } else {
                        format!("{name}.{extension}")
                    };
                }
            }
        }
    }
    fallback
}

pub async fn prepare_name(
    fallback: String,
    extension: &str,
    bytes: Vec<u8>,
    use_postscript_name: bool,
) -> Result<(String, Vec<u8>), String> {
    if !use_postscript_name || extension == "cmap" {
        return Ok((fallback, bytes));
    }
    let extension = extension.to_owned();
    tauri::async_runtime::spawn_blocking(move || {
        let filename = named(fallback, &extension, &bytes, 0, true);
        (filename, bytes)
    })
    .await
    .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use font_core::font_formats::{export, Format};

    #[test]
    fn suggested_name_comes_from_each_exported_format() {
        let doc = font_core::FontDocument::new("Filename Sample", "A").unwrap();
        for format in [
            Format::Ttf,
            Format::Otf,
            Format::Woff2,
            Format::Pfb,
            Format::Cff,
        ] {
            let bytes = export(&doc, format).unwrap();
            let extension = format.extension();
            let fallback = format!("original.{extension}");
            let stem = if format == Format::Pfb {
                "FilenameSample"
            } else {
                "FilenameSample-Regular"
            };
            let expected = format!("{stem}.{extension}");
            assert_eq!(
                named(fallback.clone(), extension, &bytes, 0, true),
                expected
            );
            assert_eq!(
                named(fallback.clone(), extension, &bytes, 0, false),
                fallback
            );
            assert_eq!(named(fallback.clone(), extension, b"", 0, true), fallback);
        }
    }
}
