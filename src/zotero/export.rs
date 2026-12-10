//! The fallback input: a Zotero export as BibTeX (with "Export Files" for the attachments) or
//! CSL JSON. Neither format carries collections or reader annotations.
use super::*;

pub(super) fn read(file: &Path) -> Result<Source> {
    let text =
        fs::read_to_string(file).with_context(|| format!("Cannot read {}", file.display()))?;
    let base = file.parent().unwrap_or(Path::new("."));
    let mut items = match ext(file).as_str() {
        "bib" => bibtex(&text, base),
        "json" => csl(&text)?,
        _ => bail!("Give a Zotero folder, a .bib file or a CSL .json file"),
    };
    ensure!(!items.is_empty(), "No items found in {}", file.display());
    for item in &mut items {
        item.library = "Zotero export".into();
        if item.title.trim().is_empty() {
            item.title = "Untitled".into();
        }
    }
    Ok(Source {
        items,
        collections: Vec::new(),
        // An export is a throwaway copy, not a folder to protect.
        home: None,
        caveats: vec![
            "An export carries no collections or reader annotations. Import the Zotero data folder to keep those.".into(),
        ],
    })
}

fn csl(text: &str) -> Result<Vec<Item>> {
    let json: serde_json::Value = serde_json::from_str(text).context("Not CSL JSON")?;
    let rows = json
        .as_array()
        .or_else(|| json["items"].as_array())
        .context("Not a CSL JSON list")?;
    let mut items = Vec::new();
    for (n, row) in rows.iter().enumerate() {
        let text = |key: &str| match &row[key] {
            serde_json::Value::String(s) => Some(s.clone()),
            serde_json::Value::Number(n) => Some(n.to_string()),
            _ => None,
        };
        let mut item = Item {
            uid: format!("x:{}", text("id").unwrap_or_else(|| n.to_string())),
            kind: text("type").unwrap_or_default(),
            title: text("title").unwrap_or_default(),
            ..Default::default()
        };
        for (csl, zotero) in [
            ("DOI", "DOI"),
            ("ISBN", "ISBN"),
            ("URL", "url"),
            ("abstract", "abstractNote"),
            ("container-title", "publicationTitle"),
            ("publisher", "publisher"),
            ("volume", "volume"),
            ("issue", "issue"),
            ("page", "pages"),
        ] {
            if let Some(value) = text(csl) {
                item.fields.insert(zotero.into(), value);
            }
        }
        if let Some(parts) = row["issued"]["date-parts"][0].as_array() {
            let date = parts
                .iter()
                .filter_map(|p| p.as_u64().or_else(|| p.as_str()?.parse().ok()))
                .enumerate()
                .map(|(i, p)| {
                    if i == 0 {
                        format!("{p:04}")
                    } else {
                        format!("{p:02}")
                    }
                })
                .collect::<Vec<_>>()
                .join("-");
            item.fields.insert("date".into(), date);
        } else if let Some(raw) = row["issued"]["raw"]
            .as_str()
            .or(row["issued"]["literal"].as_str())
        {
            item.fields.insert("date".into(), raw.into());
        }
        for role in ["author", "editor", "translator"] {
            for person in row[role].as_array().into_iter().flatten() {
                let name = match person["literal"].as_str() {
                    Some(name) => name.to_owned(),
                    None => one_line(&format!(
                        "{} {}",
                        person["given"].as_str().unwrap_or_default(),
                        person["family"].as_str().unwrap_or_default()
                    )),
                };
                item.creators.push(Creator {
                    name,
                    role: role.into(),
                });
            }
        }
        if let Some(keywords) = text("keyword") {
            item.tags = split_tags(&keywords);
        }
        if let Some(note) = text("note") {
            item.notes.push(note);
        }
        items.push(item);
    }
    Ok(items)
}

fn split_tags(text: &str) -> Vec<String> {
    let separator = if text.contains(';') { ';' } else { ',' };
    text.split(separator)
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Entries of a BibTeX file as (type, key, fields). Lenient: a malformed entry is skipped.
pub(super) fn bibtex_entries(text: &str) -> Vec<(String, String, BTreeMap<String, String>)> {
    let chars: Vec<char> = text.chars().collect();
    let mut entries = Vec::new();
    let mut i = 0;
    let skip_space = |i: &mut usize| {
        while *i < chars.len() && chars[*i].is_whitespace() {
            *i += 1;
        }
    };
    while i < chars.len() {
        if chars[i] != '@' {
            i += 1;
            continue;
        }
        i += 1;
        let start = i;
        while i < chars.len() && chars[i].is_alphanumeric() {
            i += 1;
        }
        let kind: String = chars[start..i].iter().collect::<String>().to_lowercase();
        skip_space(&mut i);
        if i >= chars.len()
            || !matches!(chars[i], '{' | '(')
            || matches!(kind.as_str(), "comment" | "preamble" | "string")
        {
            continue;
        }
        i += 1;
        let start = i;
        while i < chars.len() && !matches!(chars[i], ',' | '}') {
            i += 1;
        }
        let key: String = chars[start..i].iter().collect::<String>().trim().to_owned();
        let mut fields = BTreeMap::new();
        'fields: while i < chars.len() && chars[i] == ',' {
            i += 1;
            skip_space(&mut i);
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || matches!(chars[i], '_' | '-')) {
                i += 1;
            }
            let name: String = chars[start..i].iter().collect::<String>().to_lowercase();
            skip_space(&mut i);
            if name.is_empty() || i >= chars.len() || chars[i] != '=' {
                break;
            }
            i += 1;
            let mut value = String::new();
            loop {
                skip_space(&mut i);
                if i >= chars.len() {
                    break 'fields;
                }
                match chars[i] {
                    open @ ('{' | '"') => {
                        i += 1;
                        let (start, mut depth) = (i, 0usize);
                        while i < chars.len() {
                            match chars[i] {
                                '\\' => i += 1,
                                '{' => depth += 1,
                                '}' if depth > 0 => depth -= 1,
                                '}' if open == '{' => break,
                                '"' if open == '"' && depth == 0 => break,
                                _ => {}
                            }
                            i += 1;
                        }
                        value.extend(&chars[start..i.min(chars.len())]);
                        i += 1;
                    }
                    _ => {
                        let start = i;
                        while i < chars.len()
                            && !matches!(chars[i], ',' | '}' | '#')
                            && !chars[i].is_whitespace()
                        {
                            i += 1;
                        }
                        value.extend(&chars[start..i]);
                    }
                }
                skip_space(&mut i);
                if i < chars.len() && chars[i] == '#' {
                    i += 1;
                } else {
                    break;
                }
            }
            fields.insert(name, value);
        }
        if !key.is_empty() {
            entries.push((kind, key, fields));
        }
    }
    entries
}

/// Drop BibTeX's protective braces and the escapes Zotero writes.
fn plain(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' | '}' => {}
            '\\' if chars.peek().is_some_and(|n| "&%_#$:;{}".contains(*n)) => {
                out.push(chars.next().unwrap())
            }
            '~' => out.push(' '),
            _ => out.push(c),
        }
    }
    one_line(&out.replace("---", "—").replace("--", "–"))
}

/// Zotero writes `Title:path:type;…`; Better BibTeX may write just a path. `\:` and `\;` are literal.
fn bibtex_files(value: &str, base: &Path) -> Vec<(String, PathBuf)> {
    // Split on an unescaped separator; `keep` leaves the backslashes for a later split.
    let split = |text: &str, on: char, keep: bool| -> Vec<String> {
        let (mut parts, mut current, mut escaped) = (Vec::new(), String::new(), false);
        for c in text.chars() {
            if escaped {
                current.push(c);
                escaped = false;
            } else if c == '\\' {
                escaped = true;
                if keep {
                    current.push(c);
                }
            } else if c == on {
                parts.push(std::mem::take(&mut current));
            } else {
                current.push(c);
            }
        }
        parts.push(current);
        parts
    };
    let mut files = Vec::new();
    for entry in split(value, ';', true) {
        let parts = split(&entry, ':', false);
        let (title, path) = match parts.as_slice() {
            [title, path, _kind] => (title.clone(), path.clone()),
            [path] => (String::new(), path.clone()),
            _ => continue,
        };
        if path.trim().is_empty() {
            continue;
        }
        let path = PathBuf::from(path.trim());
        files.push((
            title,
            if path.is_absolute() {
                path
            } else {
                base.join(path)
            },
        ));
    }
    files
}

fn bibtex(text: &str, base: &Path) -> Vec<Item> {
    let mut items = Vec::new();
    for (kind, key, fields) in bibtex_entries(text) {
        let get = |name: &str| fields.get(name).map(|v| plain(v)).filter(|v| !v.is_empty());
        let mut item = Item {
            uid: format!("x:{key}"),
            kind,
            title: get("title").unwrap_or_default(),
            ..Default::default()
        };
        for (bib, zotero) in [
            ("doi", "DOI"),
            ("isbn", "ISBN"),
            ("url", "url"),
            ("journal", "publicationTitle"),
            ("journaltitle", "publicationTitle"),
            ("booktitle", "bookTitle"),
            ("publisher", "publisher"),
            ("volume", "volume"),
            ("number", "issue"),
            ("pages", "pages"),
            ("year", "date"),
            ("date", "date"),
        ] {
            if let Some(value) = get(bib) {
                item.fields.insert(zotero.into(), value);
            }
        }
        if let Some(text) = fields.get("abstract") {
            item.fields.insert("abstractNote".into(), plain(text));
        }
        item.fields.insert("citationKey".into(), key);
        for role in ["author", "editor"] {
            for name in fields
                .get(role)
                .map(|v| v.split(" and "))
                .into_iter()
                .flatten()
            {
                let name = plain(name);
                let name = match name.split_once(',') {
                    Some((last, first)) => one_line(&format!("{first} {last}")),
                    None => name,
                };
                if !name.is_empty() {
                    item.creators.push(Creator {
                        name,
                        role: role.into(),
                    });
                }
            }
        }
        if let Some(keywords) = get("keywords") {
            item.tags = split_tags(&keywords);
        }
        for name in ["note", "annote", "annotation"] {
            if let Some(note) = get(name) {
                item.notes.push(note);
            }
        }
        for (n, (title, path)) in fields
            .get("file")
            .map(|v| bibtex_files(v, base))
            .unwrap_or_default()
            .into_iter()
            .enumerate()
        {
            let web_page = matches!(ext(&path).as_str(), "html" | "htm");
            item.attachments.push(Attachment {
                uid: format!("{}:file{n}", item.uid),
                title,
                kind: if web_page {
                    AttachmentKind::Snapshot
                } else {
                    AttachmentKind::File
                },
                file: (!web_page).then_some(path),
                ..Default::default()
            });
        }
        items.push(item);
    }
    items
}
