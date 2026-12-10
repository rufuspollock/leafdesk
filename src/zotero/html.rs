//! Zotero keeps notes as HTML. Records are Markdown, so convert the common structure and keep
//! the text of anything else.
use ego_tree::NodeRef;
use scraper::{Html, Node};

pub(super) fn to_markdown(html: &str) -> String {
    let dom = Html::parse_fragment(html);
    let mut out = String::new();
    block(dom.tree.root(), &mut out, "");
    let mut tidy = String::new();
    let mut blank = 0;
    for line in out.trim().lines() {
        let line = line.trim_end();
        blank = if line.trim_matches('>').trim().is_empty() && !line.starts_with('>') {
            blank + 1
        } else {
            0
        };
        if blank < 2 {
            tidy.push_str(line);
            tidy.push('\n');
        }
    }
    tidy.trim().to_owned()
}

fn block(node: NodeRef<Node>, out: &mut String, indent: &str) {
    for child in node.children() {
        match child.value() {
            Node::Text(text) => {
                out.push_str(&text.split_whitespace().collect::<Vec<_>>().join(" "))
            }
            Node::Element(e) => match e.name() {
                "p" => {
                    out.push_str("\n\n");
                    out.push_str(indent);
                    out.push_str(&inline(child));
                    out.push_str("\n\n");
                }
                name @ ("h1" | "h2" | "h3" | "h4" | "h5" | "h6") => {
                    // Notes sit under a second-level heading in the record.
                    let level = name[1..].parse::<usize>().unwrap_or(1).clamp(1, 4) + 2;
                    out.push_str(&format!("\n\n{} {}\n\n", "#".repeat(level), inline(child)));
                }
                "ul" | "ol" => {
                    out.push('\n');
                    list(child, out, indent);
                    out.push_str("\n\n");
                }
                "blockquote" => {
                    let mut inner = String::new();
                    block(child, &mut inner, "");
                    out.push_str("\n\n");
                    for line in inner.trim().lines() {
                        out.push_str(&format!("> {line}\n"));
                    }
                    out.push('\n');
                }
                "pre" => {
                    let text: String = child
                        .descendants()
                        .filter_map(|n| n.value().as_text().map(|t| t.to_string()))
                        .collect();
                    out.push_str(&format!("\n\n```\n{}\n```\n\n", text.trim_end()));
                }
                "br" => out.push_str("\n"),
                "html" | "body" | "section" | "article" | "div" => block(child, out, indent),
                _ => out.push_str(&inline_one(child)),
            },
            _ => block(child, out, indent),
        }
    }
}
fn list(node: NodeRef<Node>, out: &mut String, indent: &str) {
    let ordered = node.value().as_element().is_some_and(|e| e.name() == "ol");
    for (n, li) in node
        .children()
        .filter(|c| c.value().as_element().is_some_and(|e| e.name() == "li"))
        .enumerate()
    {
        let mark = if ordered {
            format!("{}. ", n + 1)
        } else {
            "- ".into()
        };
        out.push_str(&format!("\n{indent}{mark}{}", inline_without_lists(li)));
        for part in li.children() {
            if matches!(
                part.value().as_element().map(|e| e.name()),
                Some("ul" | "ol")
            ) {
                list(part, out, &format!("{indent}  "));
            }
        }
    }
}

fn inline_without_lists(node: NodeRef<Node>) -> String {
    node.children()
        .filter(|c| !matches!(c.value().as_element().map(|e| e.name()), Some("ul" | "ol")))
        .map(inline_one)
        .collect::<String>()
        .trim()
        .to_owned()
}
fn inline(node: NodeRef<Node>) -> String {
    node.children()
        .map(inline_one)
        .collect::<String>()
        .trim()
        .to_owned()
}
fn inline_one(node: NodeRef<Node>) -> String {
    match node.value() {
        Node::Text(text) => {
            let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
            let lead = if text.starts_with(char::is_whitespace) && !joined.is_empty() {
                " "
            } else {
                ""
            };
            let trail = if text.ends_with(char::is_whitespace) {
                " "
            } else {
                ""
            };
            format!("{lead}{joined}{trail}")
        }
        Node::Element(e) => {
            let inner: String = node.children().map(inline_one).collect();
            let wrap = |mark: &str| {
                let text = inner.trim();
                if text.is_empty() {
                    String::new()
                } else {
                    format!("{mark}{text}{mark}")
                }
            };
            match e.name() {
                "strong" | "b" => wrap("**"),
                "em" | "i" => wrap("*"),
                "code" => wrap("`"),
                "br" => "\n".into(),
                "a" => match e.attr("href") {
                    Some(href) if !inner.trim().is_empty() => {
                        format!("[{}](<{href}>)", inner.trim())
                    }
                    _ => inner,
                },
                "p" | "div" => format!("{}\n", inner.trim()),
                _ => inner,
            }
        }
        _ => String::new(),
    }
}
