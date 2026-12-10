use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::sync::OnceLock;

pub(super) fn page_html() -> &'static str {
    static PAGE: OnceLock<String> = OnceLock::new();
    PAGE.get_or_init(|| {
        let mut faces = String::new();
        for (family,style,weight,data) in [
            ("Reading","normal","200 900",include_bytes!("../../assets/fonts/source-serif-4-var.woff2").as_slice()),
            ("Reading","italic","200 900",include_bytes!("../../assets/fonts/source-serif-4-italic.woff2").as_slice()),
            ("Aile","normal","400",include_bytes!("../../assets/fonts/iosevka-aile-400.woff2").as_slice()),
            ("Aile","normal","600",include_bytes!("../../assets/fonts/iosevka-aile-600.woff2").as_slice()),
            ("Etoile","normal","800",include_bytes!("../../assets/fonts/iosevka-etoile-800.woff2").as_slice()),
            ("Extended","normal","400",include_bytes!("../../assets/fonts/iosevka-ext-400.woff2").as_slice()),
            ("PlexSans","normal","400",include_bytes!("../../assets/fonts/ibm-plex-sans-400.woff2").as_slice()),
            ("PlexMono","normal","400",include_bytes!("../../assets/fonts/ibm-plex-mono-400.woff2").as_slice())
        ] {
            let font = STANDARD.encode(data);
            faces.push_str(&format!("@font-face{{font-family:{family};font-style:{style};font-weight:{weight};src:url(data:font/woff2;base64,{font}) format('woff2')}}"));
        }
        include_str!("page.html").replace("/* FONT_FACES */",&faces).replace("/* STYLES */",concat!(include_str!("page.css"),"\n",include_str!("../book/pdf.css")))
    })
}
