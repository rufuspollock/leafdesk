fn main() {
    // On the Mac, PDF pages and their text come from PDFKit through a small bridge.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rerun-if-changed=src/book/pdf.m");
        cc::Build::new()
            .file("src/book/pdf.m")
            .flag("-fobjc-arc")
            .compile("leafdesk_pdf");
        println!("cargo:rustc-link-lib=framework=PDFKit");
        println!("cargo:rustc-link-lib=framework=AppKit");
    }
}
