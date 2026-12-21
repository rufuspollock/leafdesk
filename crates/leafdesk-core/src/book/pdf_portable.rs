//! Poppler tools supply page images and exact word boxes. A text-backed PDF is
//! still readable and annotatable with the built-in decoder when Poppler is absent.
use super::*;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use std::io::ErrorKind;
use std::process::Command;

fn run(tool: &str, args: &[&str], path: &Path, stdout_arg: bool) -> Result<Option<Vec<u8>>> {
    let mut command = Command::new(tool);
    command.args(args).arg(path);
    if stdout_arg {
        command.arg("-");
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW for desktop launches
    }
    let output = match command.output() {
        Ok(value) => value,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    ensure!(
        output.status.success(),
        "{tool}: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(Some(output.stdout))
}

pub fn read(path: &Path, _extract_text: bool) -> Result<(String, String, Vec<Chapter>)> {
    let pages = if let Some(output) = run("pdftotext", &["-enc", "UTF-8"], path, true)? {
        let text = String::from_utf8(output)?;
        text.strip_suffix('\x0c')
            .unwrap_or(&text)
            .split('\x0c')
            .map(str::to_owned)
            .collect()
    } else {
        pdf_extract::extract_text_by_pages(path).context("Cannot extract PDF text")?
    };
    let chapters = pages
        .into_iter()
        .enumerate()
        .map(|(i, text)| {
            let html = text
                .split("\n\n")
                .filter(|p| !p.trim().is_empty())
                .map(|p| {
                    format!(
                        "<p>{}</p>\n",
                        markup::escape(&p.split_whitespace().collect::<Vec<_>>().join(" "))
                    )
                })
                .collect();
            Chapter {
                id: format!("page-{}", i + 1),
                title: format!("Page {}", i + 1),
                text,
                html,
                continued: false,
            }
        })
        .collect();
    Ok((file_title(path), String::new(), chapters))
}

fn reflow(chapter: &Chapter) -> Result<String> {
    ensure!(
        !chapter.text.trim().is_empty(),
        "This page has no extractable text. Install Poppler’s pdftoppm and pdftotext to display the original page."
    );
    Ok(chapter.html.clone())
}

pub fn page_html(book: &Book, index: usize) -> Result<String> {
    use std::fmt::Write;
    let chapter = book.chapters.get(index).context("Invalid PDF page")?;
    let page_num = (index + 1).to_string();
    let Some(jpeg) = run(
        "pdftoppm",
        &[
            "-f",
            &page_num,
            "-l",
            &page_num,
            "-singlefile",
            "-scale-to",
            "1800",
            "-jpeg",
        ],
        &book.path,
        false,
    )?
    else {
        return reflow(chapter);
    };
    let Some(boxes) = run(
        "pdftotext",
        &["-f", &page_num, "-l", &page_num, "-bbox", "-enc", "UTF-8"],
        &book.path,
        true,
    )?
    else {
        return reflow(chapter);
    };
    let bbox = String::from_utf8(boxes)?;
    let dom = scraper::Html::parse_document(&bbox);
    let page = dom
        .select(&scraper::Selector::parse("page").unwrap())
        .next()
        .context("Poppler returned no PDF page")?;
    let coord = |el: scraper::ElementRef<'_>, name: &str| -> Result<f64> {
        el.attr(name)
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|v| v.is_finite())
            .context("Invalid PDF word coordinates")
    };
    let w = coord(page, "width")?;
    let h = coord(page, "height")?;
    ensure!(w > 0. && h > 0., "Invalid PDF page dimensions");
    let mut html = format!(
        "<div class=\"pdf-sheet\" style=\"aspect-ratio:{w}/{h};background-image:url(data:image/jpeg;base64,{})\">",
        STANDARD.encode(jpeg)
    );
    for word in page.select(&scraper::Selector::parse("word").unwrap()) {
        let left = coord(word, "xmin")?;
        let top = coord(word, "ymin")?;
        let width = (coord(word, "xmax")? - left) / w;
        let size = (coord(word, "ymax")? - top) * 100. / w;
        write!(
            html,
            "<span class=\"pdf-word\" data-width=\"{width}\" style=\"left:{:.4}%;top:{:.4}%;font-size:{size:.4}cqw\">{} </span>",
            left * 100. / w,
            top * 100. / h,
            markup::escape(&word.text().collect::<String>())
        )?;
    }
    html.push_str("</div>");
    Ok(html)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn read_pdf_without_apple_frameworks() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/selection.pdf");
        let book = crate::book::load_for_reader(&path).unwrap();
        assert!(book.chapters[0].text.contains("reader"));
        assert!(page_html(&book, 0).unwrap().contains("reader"));
    }
}
