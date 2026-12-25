use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::sync::OnceLock;

/// The bundled typefaces, shared by the window (GPUI) and the reading page.
pub(crate) const FACES: [(&str, &str, u16, &[u8]); 16] = [
    (
        "Literata",
        "normal",
        400,
        include_bytes!("../../assets/fonts/Literata-Regular.ttf"),
    ),
    (
        "Literata",
        "italic",
        400,
        include_bytes!("../../assets/fonts/Literata-Italic.ttf"),
    ),
    (
        "Literata",
        "normal",
        500,
        include_bytes!("../../assets/fonts/Literata-Medium.ttf"),
    ),
    (
        "Literata",
        "normal",
        700,
        include_bytes!("../../assets/fonts/Literata-Bold.ttf"),
    ),
    (
        "Source Sans 3",
        "normal",
        400,
        include_bytes!("../../assets/fonts/SourceSans3-Regular.ttf"),
    ),
    (
        "Source Sans 3",
        "italic",
        400,
        include_bytes!("../../assets/fonts/SourceSans3-It.ttf"),
    ),
    (
        "Source Sans 3",
        "normal",
        500,
        include_bytes!("../../assets/fonts/SourceSans3-Medium.ttf"),
    ),
    (
        "Source Sans 3",
        "normal",
        600,
        include_bytes!("../../assets/fonts/SourceSans3-Semibold.ttf"),
    ),
    (
        "IBM Plex Mono",
        "normal",
        400,
        include_bytes!("../../assets/fonts/IBMPlexMono-Regular.ttf"),
    ),
    (
        "IBM Plex Mono",
        "normal",
        500,
        include_bytes!("../../assets/fonts/IBMPlexMono-Medium.ttf"),
    ),
    (
        "ET Book",
        "normal",
        400,
        include_bytes!("../../assets/fonts/ETBook-Regular.ttf"),
    ),
    (
        "ET Book",
        "italic",
        400,
        include_bytes!("../../assets/fonts/ETBook-Italic.ttf"),
    ),
    (
        "ET Book",
        "normal",
        700,
        include_bytes!("../../assets/fonts/ETBook-Bold.ttf"),
    ),
    (
        "iA Writer Quattro S",
        "normal",
        400,
        include_bytes!("../../assets/fonts/iAWriterQuattroS-Regular.ttf"),
    ),
    (
        "iA Writer Quattro S",
        "italic",
        400,
        include_bytes!("../../assets/fonts/iAWriterQuattroS-Italic.ttf"),
    ),
    (
        "iA Writer Quattro S",
        "normal",
        700,
        include_bytes!("../../assets/fonts/iAWriterQuattroS-Bold.ttf"),
    ),
];

pub(super) fn page_html() -> &'static str {
    static PAGE: OnceLock<String> = OnceLock::new();
    PAGE.get_or_init(|| {
        let mut faces = String::new();
        for (family, style, weight, data) in FACES {
            let font = STANDARD.encode(data);
            faces.push_str(&format!("@font-face{{font-family:\"{family}\";font-style:{style};font-weight:{weight};src:url(data:font/ttf;base64,{font}) format('truetype')}}"));
        }
        include_str!("page.html")
            .replace("/* FONT_FACES */", &faces)
            .replace(
                "/* STYLES */",
                concat!(include_str!("page.css"), "\n", include_str!("../../crates/leafdesk-core/src/book/pdf.css")),
            )
    })
}
