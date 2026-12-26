use super::*;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use ego_tree::NodeRef;
use scraper::{Html, Node, Selector};
use std::collections::HashSet;

pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn target(from: &str, href: &str) -> Option<(String, String)> {
    let (href, anchor) = href.split_once('#').unwrap_or((href, ""));
    let decoded = percent_encoding::percent_decode_str(href)
        .decode_utf8()
        .ok()?;
    if decoded.contains([':', '\\', '\0', '?']) || decoded.starts_with('/') {
        return None;
    }
    // EPUB members and Markdown chapter IDs are URL paths, including on Windows.
    let mut parts = from.split('/').collect::<Vec<_>>();
    if !decoded.is_empty() {
        parts.pop();
        for part in decoded.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop()?;
                }
                name => parts.push(name),
            }
        }
    }
    Some((
        parts.join("/"),
        percent_encoding::percent_decode_str(anchor)
            .decode_utf8_lossy()
            .into_owned(),
    ))
}

pub fn image_data(path: &str, bytes: Vec<u8>) -> Option<String> {
    let mime = match extension(Path::new(path)).as_str() {
        "jpg" | "jpeg" => "jpeg",
        "png" => "png",
        "gif" => "gif",
        "webp" => "webp",
        "avif" => "avif",
        _ => return None,
    };
    Some(format!(
        "data:image/{mime};base64,{}",
        STANDARD.encode(bytes)
    ))
}

/// A picture shown in a chapter, by its path in the book: its kind (`png`) and its bytes.
pub fn picture(chapter: &Chapter, path: &str) -> Option<(String, Vec<u8>)> {
    let open = format!("<img data-src=\"{}\" src=\"data:image/", escape(path));
    let (_, rest) = chapter.html.split_once(&open)?;
    let (kind, rest) = rest.split_once(";base64,")?;
    let (data, _) = rest.split_once('"')?;
    let kind = if kind == "jpeg" { "jpg" } else { kind };
    Some((kind.to_owned(), STANDARD.decode(data).ok()?))
}

pub fn clean(
    id: &str,
    title: &str,
    source: &str,
    inset: &HashSet<String>,
    image: &mut dyn FnMut(&str) -> Option<String>,
) -> Chapter {
    let dom = Html::parse_document(source);
    let body = dom
        .select(&Selector::parse("body").unwrap())
        .next()
        .unwrap_or_else(|| dom.root_element());
    let fallback = || {
        let headings = Selector::parse("h1,h2,h3").unwrap();
        body.select(&headings)
            .map(|h| h.text().collect::<String>().trim().to_owned())
            .find(|s| !s.is_empty())
    };
    // With no heading either, the title is left empty for the caller, who knows the chapters
    // around this one.
    let title = if title.is_empty() {
        fallback().unwrap_or_default()
    } else {
        title.to_owned()
    };
    let mut html = String::new();
    let mut text = String::new();
    for child in body.children() {
        render(child, id, inset, image, &mut html, &mut text);
    }
    Chapter {
        id: id.to_owned(),
        title,
        html,
        text,
        continued: false,
    }
}

fn render(
    node: NodeRef<'_, Node>,
    id: &str,
    inset: &HashSet<String>,
    image: &mut dyn FnMut(&str) -> Option<String>,
    html: &mut String,
    text: &mut String,
) {
    if let Node::Text(s) = node.value() {
        html.push_str(&escape(s));
        text.push_str(s);
        return;
    }
    let Node::Element(el) = node.value() else {
        return;
    };
    let tag = el.name();
    if matches!(
        tag,
        "script"
            | "style"
            | "title"
            | "noscript"
            | "iframe"
            | "object"
            | "template"
            | "form"
            | "head"
            | "audio"
            | "video"
    ) {
        return;
    }
    if tag == "img" || tag == "image" {
        let src = el
            .attr("src")
            .or_else(|| el.attr("href"))
            .or_else(|| el.attr("xlink:href"));
        if let Some((path, _)) = src.and_then(|s| target(id, s))
            && let Some(data) = image(&path)
        {
            html.push_str(&format!(
                "<img data-src=\"{}\" src=\"{data}\" alt=\"{}\">",
                escape(&path),
                escape(el.attr("alt").unwrap_or_default())
            ));
        }
        return;
    }
    let allow = matches!(
        tag,
        "p" | "div"
            | "span"
            | "section"
            | "article"
            | "aside"
            | "header"
            | "footer"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "blockquote"
            | "strong"
            | "b"
            | "em"
            | "i"
            | "sup"
            | "sub"
            | "s"
            | "del"
            | "small"
            | "mark"
            | "u"
            | "code"
            | "pre"
            | "ol"
            | "ul"
            | "li"
            | "dl"
            | "dt"
            | "dd"
            | "a"
            | "figure"
            | "figcaption"
            | "table"
            | "thead"
            | "tbody"
            | "tfoot"
            | "tr"
            | "td"
            | "th"
            | "caption"
            | "br"
            | "hr"
            | "ruby"
            | "rt"
            | "rp"
            | "kbd"
    );
    if allow {
        html.push('<');
        html.push_str(tag);
        for attr in ["id", "lang", "dir", "start", "colspan", "rowspan", "title"] {
            if let Some(value) = el.attr(attr) {
                html.push_str(&format!(" {attr}=\"{}\"", escape(value)));
            }
        }
        // The book's own classes and semantics, kept as data so the page can spot epigraphs
        // and footnotes without the book's styles reaching the page.
        if let Some(value) = el.attr("class") {
            html.push_str(&format!(" data-class=\"{}\"", escape(value)));
            // The book's stylesheet sets this block in from the left: an extract or a list.
            if matches!(tag, "p" | "div") && value.split_whitespace().any(|c| inset.contains(c)) {
                html.push_str(" data-inset=\"\"");
            }
        }
        let kind = [el.attr("epub:type"), el.attr("role")]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        if !kind.is_empty() {
            html.push_str(&format!(" data-type=\"{}\"", escape(&kind)));
        }
        if tag == "a"
            && let Some(href) = el.attr("href")
        {
            if let Some((chapter, anchor)) = target(id, href) {
                html.push_str(&format!(
                    " data-chapter=\"{}\" data-fragment=\"{}\" href=\"#{}\"",
                    escape(&chapter),
                    escape(&anchor),
                    escape(&anchor)
                ));
            } else if href.starts_with("https://") || href.starts_with("http://") {
                html.push_str(&format!(" href=\"{}\"", escape(href)));
            }
        }
        html.push('>');
    }
    for child in node.children() {
        render(child, id, inset, image, html, text);
    }
    if allow && !matches!(tag, "hr" | "br") {
        html.push_str("</");
        html.push_str(tag);
        html.push('>');
    }
    if matches!(
        tag,
        "br" | "p" | "div" | "li" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "tr" | "hr"
    ) {
        // Give adjoining block elements a text-node boundary for portable multi-paragraph quotes.
        html.push('\n');
        text.push('\n')
    }
}

pub fn markdown_export(ch: &Chapter) -> String {
    let doc = Html::parse_fragment(&ch.html);
    let mut out = String::new();
    if doc
        .select(&Selector::parse("h1,h2,h3,h4,h5,h6").unwrap())
        .next()
        .is_none()
    {
        out.push_str(&format!("## {}\n\n", ch.title));
    }
    for child in doc.root_element().children() {
        export_node(child, &mut out);
    }
    out.trim().to_owned()
}

fn export_node(node: NodeRef<'_, Node>, out: &mut String) {
    if let Node::Text(t) = node.value() {
        out.push_str(t);
        return;
    }
    let Node::Element(el) = node.value() else {
        return;
    };
    let (start, end) = match el.name() {
        "h1" => ("\n# ", "\n\n"),
        "h2" => ("\n## ", "\n\n"),
        "h3" => ("\n### ", "\n\n"),
        "h4" | "h5" | "h6" => ("\n#### ", "\n\n"),
        "p" | "div" | "table" => ("", "\n\n"),
        "strong" | "b" => ("**", "**"),
        "em" | "i" => ("*", "*"),
        "pre" => ("\n```\n", "\n```\n"),
        "code" => ("`", "`"),
        "br" => ("", "  \n"),
        "li" => ("- ", "\n"),
        "blockquote" => ("> ", "\n\n"),
        "a" => ("[", "]"),
        "tr" => ("", "\n"),
        "td" | "th" => ("", " | "),
        _ => ("", ""),
    };
    out.push_str(start);
    for child in node.children() {
        export_node(child, out);
    }
    out.push_str(end);
    if el.name() == "a"
        && let Some(href) = el.attr("href")
    {
        out.push('(');
        if let Some(path) = el.attr("data-chapter") {
            out.push_str(path)
        }
        out.push_str(href);
        out.push(')');
    }
}
