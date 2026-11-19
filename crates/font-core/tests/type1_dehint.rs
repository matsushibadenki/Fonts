use font_core::{
    font_formats::{export, Format},
    hinting, Contour, FontDocument, Segment,
};

#[test]
fn type1_dehint_keeps_container_and_exported_font_data() {
    let mut document = FontDocument::new("Type1Check", "A").unwrap();
    document.glyphs.get_mut(&1).unwrap().contours.push(Contour {
        start: [10., 0.],
        segments: vec![
            Segment::Line { end: [100., 0.] },
            Segment::Line { end: [60., 200.] },
        ],
        closed: true,
        identity: Default::default(),
        smooth: Default::default(),
    });
    for format in [Format::Pfa, Format::Pfb] {
        let bytes = export(&document, format).unwrap();
        let output = hinting::export(&bytes, 0, true).unwrap();
        assert_eq!(
            hinting::info(&output, 0).unwrap().extension,
            format.extension()
        );
    }
}
