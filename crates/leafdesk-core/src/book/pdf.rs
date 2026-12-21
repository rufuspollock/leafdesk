use super::*;
use serde::Deserialize;
use std::ffi::{CStr, CString, c_char};
use std::os::unix::ffi::OsStrExt;

unsafe extern "C" {
    fn leafdesk_pdf(path: *const c_char, page: isize, extract_text: bool) -> *mut c_char;
}

fn request<T: serde::de::DeserializeOwned>(path: &Path, page: isize, text: bool) -> Result<T> {
    let path = CString::new(path.as_os_str().as_bytes())?;
    // The bridge returns malloc-owned JSON and releases its PDFKit autorelease pool before return.
    let raw = unsafe { leafdesk_pdf(path.as_ptr(), page, text) };
    ensure!(!raw.is_null(), "PDFKit could not render this document");
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Response<T> {
        Error { error: String },
        Data(T),
    }
    let result = serde_json::from_slice::<Response<T>>(unsafe { CStr::from_ptr(raw) }.to_bytes());
    unsafe { libc::free(raw.cast()) };
    match result.context("Invalid PDFKit response")? {
        Response::Error { error } => bail!("{error}"),
        Response::Data(data) => Ok(data),
    }
}

#[derive(Deserialize)]
struct Pdf {
    title: String,
    author: String,
    pages: Vec<PdfPage>,
}
#[derive(Deserialize)]
struct PdfPage {
    label: String,
    text: String,
}

pub fn read(path: &Path, extract_text: bool) -> Result<(String, String, Vec<Chapter>)> {
    let doc: Pdf = request(path, -1, extract_text)?;
    let chapters = doc
        .pages
        .into_iter()
        .enumerate()
        .map(|(i, page)| {
            let html = page
                .text
                .split("\n\n")
                .map(|p| {
                    format!(
                        "<p>{}</p>",
                        markup::escape(&p.split_whitespace().collect::<Vec<_>>().join(" "))
                    )
                })
                .collect();
            Chapter {
                id: format!("page-{}", i + 1),
                title: format!("Page {}", page.label),
                html,
                text: page.text,
                continued: false,
            }
        })
        .collect();
    Ok((
        if doc.title.trim().is_empty() {
            file_title(path)
        } else {
            doc.title
        },
        doc.author,
        chapters,
    ))
}

#[derive(Deserialize)]
struct Layout {
    image: String,
    width: f64,
    height: f64,
    words: Vec<Word>,
}
#[derive(Deserialize)]
struct Word {
    text: String,
    separator: String,
    left: f64,
    top: f64,
    size: f64,
    scale: f64,
    rotation: i32,
}

pub fn page_html(book: &Book, index: usize) -> Result<String> {
    ensure!(
        book.format == "PDF" && index < book.chapters.len(),
        "Invalid PDF page"
    );
    let page: Layout = request(&book.path, index.try_into()?, false)?;
    let mut html = format!(
        "<div class=\"pdf-sheet\" style=\"aspect-ratio:{}/{};background-image:url(data:image/jpeg;base64,{})\">",
        page.width, page.height, page.image
    );
    use std::fmt::Write;
    for w in page.words {
        write!(
            html,
            "<span class=\"pdf-word\" style=\"left:{:.4}%;top:{:.4}%;font-size:{:.4}cqw;transform:rotate({}deg) scaleX({:.4})\">{}{}</span>",
            w.left,
            w.top,
            w.size,
            w.rotation,
            w.scale,
            markup::escape(&w.text),
            w.separator
        )?;
    }
    html.push_str("</div>");
    Ok(html)
}
