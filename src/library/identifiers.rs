//! Map identifiers found on books and papers to their public landing pages.
use url::Url;

fn strip_label<'a>(input: &'a str, label: &str) -> Option<&'a str> {
    let (prefix, rest) = input.split_at_checked(label.len())?;
    if !prefix.eq_ignore_ascii_case(label) {
        return None;
    }
    let rest = rest.trim_start();
    Some(rest.strip_prefix(':').unwrap_or(rest).trim_start())
}

pub(super) fn isbn(input: &str) -> Option<String> {
    let text = input.trim();
    let value = ["ISBN-13", "ISBN-10", "ISBN"]
        .iter()
        .find_map(|label| strip_label(text, label))
        .unwrap_or(text);
    let compact: String = value
        .chars()
        .filter(|c| !matches!(c, ' ' | '-' | '‐' | '‑' | '–' | '\u{a0}'))
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let bytes = compact.as_bytes();
    let valid = match bytes.len() {
        10 => {
            let checksum: Option<u32> = bytes
                .iter()
                .enumerate()
                .map(|(i, &c)| {
                    let digit = if i == 9 && c == b'X' {
                        10
                    } else {
                        char::from(c).to_digit(10)?
                    };
                    Some((10 - i as u32) * digit)
                })
                .sum();
            checksum.is_some_and(|sum| sum % 11 == 0)
        }
        13 if compact.starts_with("978") || compact.starts_with("979") => {
            let checksum: Option<u32> = bytes
                .iter()
                .enumerate()
                .map(|(i, &c)| Some(char::from(c).to_digit(10)? * if i % 2 == 0 { 1 } else { 3 }))
                .sum();
            checksum.is_some_and(|sum| sum % 10 == 0)
        }
        _ => false,
    };
    valid.then_some(compact)
}

fn doi_url(input: &str) -> Option<String> {
    let value = strip_label(input, "doi").unwrap_or(input);
    let (prefix, suffix) = value.split_once('/')?;
    let registrant = prefix.strip_prefix("10.")?;
    if registrant.is_empty()
        || !registrant
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|c| c.is_ascii_digit()))
        || suffix.is_empty()
        || suffix.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return None;
    }
    let mut url = Url::parse("https://doi.org").ok()?;
    {
        let mut path = url.path_segments_mut().ok()?;
        path.push(prefix);
        for part in suffix.split('/') {
            if matches!(part, "." | "..") {
                return None;
            }
            path.push(part);
        }
    }
    Some(url.into())
}

pub(crate) fn source_url(input: &str) -> Option<String> {
    let text = input.trim();
    super::capture::web_url(text)
        .map(Into::into)
        .or_else(|| doi_url(text))
        .or_else(|| isbn(text).map(|id| format!("https://openlibrary.org/isbn/{id}")))
}

/// Resolver and authentication pages sometimes return their own title. Retain the
/// identifier when the publisher has not supplied a usable title.
pub(super) fn landing_title(url: &Url, title: &str) -> String {
    let path = url.path().trim_start_matches('/');
    let identifier = match url.host_str() {
        Some("openlibrary.org" | "www.openlibrary.org") => path
            .strip_prefix("isbn/")
            .and_then(isbn)
            .map(|id| format!("ISBN {id}")),
        Some("doi.org" | "dx.doi.org") if path.starts_with("10.") => Some(format!("DOI {path}")),
        _ => None,
    };
    if let Some(label) = identifier {
        let lower = title.trim().to_ascii_lowercase();
        let fallback = lower.is_empty()
            || lower == path.rsplit('/').next().unwrap_or("").to_ascii_lowercase()
            || [
                "human verification",
                "just a moment",
                "access denied",
                "attention required",
                "robot check",
                "captcha",
                "doi not found",
            ]
            .iter()
            .any(|message| lower.contains(message));
        if fallback {
            return label;
        }
    }
    title.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unavailable_landing_pages_keep_the_identifier() {
        let book = Url::parse("https://openlibrary.org/isbn/9780140328721").unwrap();
        assert_eq!(
            landing_title(&book, "Human Verification | Open Library"),
            "ISBN 9780140328721"
        );
        assert_eq!(landing_title(&book, "Matilda"), "Matilda");
        let paper = Url::parse("https://doi.org/10.1000/example").unwrap();
        assert_eq!(landing_title(&paper, "example"), "DOI 10.1000/example");
    }

    #[test]
    fn isbn_checksums_and_labels() {
        for (text, id) in [
            ("isbn-13: 978-0-14-032872-1", "9780140328721"),
            ("ISBN 0-8044-2957-x", "080442957X"),
            ("978 0 306 40615 7", "9780306406157"),
        ] {
            assert_eq!(isbn(text).as_deref(), Some(id));
            assert_eq!(
                source_url(text),
                Some(format!("https://openlibrary.org/isbn/{id}"))
            );
        }
        for bad in [
            "9780140328720",
            "0804429571",
            "X804429570",
            "4006381333931",
            "ISBN of my book",
        ] {
            assert!(source_url(bad).is_none());
        }
    }
    #[test]
    fn doi_preserves_reserved_characters_and_rejects_prose() {
        assert_eq!(
            source_url("DOI: 10.1000/ABC/xy#z?").as_deref(),
            Some("https://doi.org/10.1000/ABC/xy%23z%3F")
        );
        assert_eq!(
            source_url("10.1038/s41586-020-2649-2").as_deref(),
            Some("https://doi.org/10.1038/s41586-020-2649-2")
        );
        assert_eq!(
            source_url("https://example.org/a?b").as_deref(),
            Some("https://example.org/a?b")
        );
        for bad in [
            "10.wrong/abc",
            "10.1234/",
            "10.1234/a sentence",
            "see DOI: 10.1234/hello",
            "javascript:alert(1)",
            "10.1234/../path",
        ] {
            assert!(source_url(bad).is_none());
        }
    }
}
