fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rerun-if-changed=src/reader/webview.m");
        println!("cargo:rerun-if-changed=src/book/pdf.m");
        println!("cargo:rerun-if-changed=src/remote.m");
        println!("cargo:rerun-if-changed=src/library/browser_drop.m");
        cc::Build::new()
            .file("src/library/browser_drop.m")
            .file("src/reader/webview.m")
            .file("src/book/pdf.m")
            .file("src/remote.m")
            .flag("-fobjc-arc")
            .compile("leafdesk_reader");
        println!("cargo:rustc-link-lib=framework=PDFKit");
        println!("cargo:rustc-link-lib=framework=WebKit");
        println!("cargo:rustc-link-lib=framework=AppKit");
    }
}
