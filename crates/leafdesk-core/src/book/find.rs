//! Finding words inside one open book. Text and query are folded the same way, so case,
//! accents, curly quotes, ligatures and hyphens at line ends don't hide a match, and every
//! match is given back as a place in the original text.
use std::ops::Range;
use unicode_normalization::char::decompose_compatible;

/// Marks a source character that is two UTF-16 units long.
const PAIR: u32 = 1 << 31;

struct Folded {
    text: String,
    /// For each byte of `text`, where its source character starts, in UTF-16 units.
    from: Vec<u32>,
}

fn is_accent(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36f}' | '\u{1ab0}'..='\u{1aff}' | '\u{1dc0}'..='\u{1dff}' | '\u{20d0}'..='\u{20ff}')
}
/// Characters that take no part in a word: soft hyphens (PDFKit gives some as U+0002) and
/// zero-width marks.
fn is_unseen(c: char) -> bool {
    matches!(
        c,
        '\u{ad}' | '\u{2}' | '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}'
    )
}
fn is_hyphen(c: char) -> bool {
    matches!(c, '-' | '\u{2010}' | '\u{2011}')
}

impl Folded {
    fn new(source: &str) -> Self {
        let mut folded = Folded {
            text: String::with_capacity(source.len()),
            from: Vec::with_capacity(source.len()),
        };
        let mut chars = source.chars().peekable();
        let mut at = 0u32;
        let mut last = ' ';
        while let Some(c) = chars.next() {
            let here = at | if c.len_utf16() == 2 { PAIR } else { 0 };
            at += c.len_utf16() as u32;
            if is_hyphen(c) || is_unseen(c) {
                // A hyphen that ends a line: the word carries on after the break.
                let mut ahead = chars.clone();
                let mut broke = false;
                let mut skipped = 0;
                while let Some(space) = ahead.next_if(|c| c.is_whitespace()) {
                    broke |= matches!(space, '\n' | '\r' | '\u{2028}');
                    skipped += 1;
                }
                let next = ahead.peek().copied().unwrap_or(' ');
                let carries_on = broke && last.is_alphanumeric() && next.is_alphanumeric();
                if carries_on {
                    for _ in 0..skipped {
                        at += chars.next().map_or(0, |c| c.len_utf16() as u32);
                    }
                }
                if is_hyphen(c) && !(carries_on && last.is_alphabetic() && next.is_alphabetic()) {
                    folded.push('-', here);
                    last = '-';
                }
                continue;
            }
            if c.is_whitespace() {
                if !folded.text.ends_with(' ') {
                    folded.push(' ', here);
                }
                last = ' ';
                continue;
            }
            last = c;
            if c.is_ascii() {
                folded.push(
                    if c == '`' {
                        '\''
                    } else {
                        c.to_ascii_lowercase()
                    },
                    here,
                );
                continue;
            }
            let plain = match c {
                '‘' | '’' | '‚' | '‛' | '′' | '´' | 'ʼ' => "'",
                '“' | '”' | '„' | '‟' | '″' | '«' | '»' => "\"",
                '–' | '—' | '―' | '−' | '‒' => "-",
                'ß' | 'ẞ' => "ss",
                'æ' | 'Æ' => "ae",
                'œ' | 'Œ' => "oe",
                'ø' | 'Ø' => "o",
                'ł' | 'Ł' => "l",
                'đ' | 'Đ' => "d",
                'ı' => "i",
                _ => "",
            };
            if !plain.is_empty() {
                for p in plain.chars() {
                    folded.push(p, here);
                }
                continue;
            }
            decompose_compatible(c, |part| {
                if !is_accent(part) {
                    for lower in part.to_lowercase().filter(|c| !is_accent(*c)) {
                        folded.push(lower, here);
                    }
                }
            });
        }
        folded
    }
    fn push(&mut self, c: char, from: u32) {
        self.text.push(c);
        self.from.resize(self.text.len(), from);
    }
    fn matches(&self, query: &str) -> impl Iterator<Item = Range<u32>> {
        self.text.match_indices(query).map(|(at, found)| {
            let last = self.from[at + found.len() - 1];
            let end = (last & !PAIR) + if last & PAIR != 0 { 2 } else { 1 };
            self.from[at] & !PAIR..end
        })
    }
}

/// Text as finding compares it: lower case, without accents, with plain quotes and hyphens.
pub fn fold(text: &str) -> String {
    Folded::new(text).text
}

/// The spellings to look for, or none when nothing is typed. A hyphen that ended a line was
/// taken out of the text, so a hyphenated word is looked for with each hyphen and without it.
fn wanted(query: &str) -> Vec<String> {
    let mut spellings = vec![String::new()];
    let folded = Folded::new(query.trim()).text;
    let chars: Vec<char> = folded.trim().chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        let inside = c == '-'
            && i > 0
            && chars[i - 1].is_alphabetic()
            && chars.get(i + 1).is_some_and(|c| c.is_alphabetic());
        let without = if inside && spellings.len() < 8 {
            spellings.clone()
        } else {
            Vec::new()
        };
        for s in &mut spellings {
            s.push(c);
        }
        spellings.extend(without);
    }
    spellings.retain(|s| !s.is_empty());
    spellings
}

/// One match: the chapter it is in and its place there, in UTF-16 units of the chapter's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub chapter: usize,
    pub place: Range<u32>,
}

/// A whole book, folded once so that each search is answered at once.
pub struct Finder {
    chapters: Vec<Folded>,
}

impl Finder {
    pub fn new<S: AsRef<str>>(chapters: impl IntoIterator<Item = S>) -> Self {
        Self {
            chapters: chapters
                .into_iter()
                .map(|text| Folded::new(text.as_ref()))
                .collect(),
        }
    }
    /// How many chapters or pages have no words at all. All of them, for a scan.
    pub fn blank(&self) -> usize {
        self.chapters
            .iter()
            .filter(|c| !c.text.contains(char::is_alphanumeric))
            .count()
    }
    pub fn len(&self) -> usize {
        self.chapters.len()
    }
    pub fn is_empty(&self) -> bool {
        self.chapters.is_empty()
    }
    /// Every match in reading order, or None when there is nothing to look for.
    pub fn find(&self, query: &str) -> Option<Vec<Hit>> {
        let spellings = wanted(query);
        if spellings.is_empty() {
            return None;
        }
        let mut hits = Vec::new();
        for (chapter, text) in self.chapters.iter().enumerate() {
            let first = hits.len();
            for spelling in &spellings {
                hits.extend(text.matches(spelling).map(|place| Hit { chapter, place }));
            }
            hits[first..].sort_by_key(|hit: &Hit| hit.place.start);
        }
        Some(hits)
    }
}

/// The first match at or after a place in the book, going round to the start at the end.
pub fn first_from(hits: &[Hit], chapter: usize, at: u32) -> Option<usize> {
    let next = hits.partition_point(|h| (h.chapter, h.place.end) <= (chapter, at));
    (!hits.is_empty()).then(|| next % hits.len())
}

/// The words of a drawn PDF page as the page holds them, which leaves out words that could
/// not be placed. `html` is the page's own markup, never a book's.
pub fn drawn_text(html: &str) -> String {
    let mut text = String::new();
    for piece in html.split('<') {
        if let Some((_, words)) = piece.split_once('>') {
            text.push_str(words);
        }
    }
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words found, cut from the source by UTF-16 place as the page does.
    fn found(source: &str, query: &str) -> Vec<String> {
        let units: Vec<u16> = source.encode_utf16().collect();
        Finder::new([source])
            .find(query)
            .unwrap_or_default()
            .into_iter()
            .map(|h| {
                String::from_utf16(&units[h.place.start as usize..h.place.end as usize]).unwrap()
            })
            .collect()
    }

    #[test]
    fn case_accents_quotes_and_ligatures_do_not_hide_a_match() {
        assert_eq!(
            found("The Holon and the HOLON.", "holon"),
            ["Holon", "HOLON"]
        );
        assert_eq!(found("Kosmos, naïve, naive", "naïve"), ["naïve", "naive"]);
        assert_eq!(found("a decomposed cafe\u{301}.", "café"), ["cafe"]);
        assert_eq!(found("It’s “here”", "it's \"here\""), ["It’s “here”"]);
        assert_eq!(found("It's here", "it’s"), ["It's"]);
        assert_eq!(found("the ﬁnal eﬀort", "final"), ["ﬁnal"]);
        assert_eq!(found("the ﬁnal eﬀort", "effort"), ["eﬀort"]);
        assert_eq!(
            found("Encyclopædia, Straße", "encyclopaedia"),
            ["Encyclopædia"]
        );
        assert_eq!(found("Encyclopædia, Straße", "strasse"), ["Straße"]);
        assert_eq!(found("wait… what", "wait..."), ["wait…"]);
    }

    #[test]
    fn line_breaks_and_hyphens() {
        assert_eq!(
            found("a slow\n  argument", "slow argument"),
            ["slow\n  argument"]
        );
        assert_eq!(found("an argu-\nment here", "argument"), ["argu-\nment"]);
        assert_eq!(
            found("an argu\u{ad}\nment", "argument"),
            ["argu\u{ad}\nment"]
        );
        assert_eq!(found("hy\u{ad}phen", "hyphen"), ["hy\u{ad}phen"]);
        assert_eq!(
            found("self-\nesteem, self-esteem, self‑esteem", "self-esteem"),
            ["self-\nesteem", "self-esteem", "self‑esteem"]
        );
        assert_eq!(found("state-of-\nthe-art", "state-of-the-art").len(), 1);
        // A hyphen in a word is not skipped, or "th" would turn up in "eight-hundred".
        assert!(found("eight-hundred", "th").is_empty());
        assert_eq!(found("the years 1914–1918", "1914-1918"), ["1914–1918"]);
        assert!(found("in 19141918", "1914-1918").is_empty());
        assert_eq!(found("pre- and post-war", "pre- and"), ["pre- and"]);
        assert_eq!(found("one — two", "one - two"), ["one — two"]);
        assert_eq!(found("COVID-\n19", "covid-19"), ["COVID-\n19"]);
    }

    #[test]
    fn places_are_utf16_and_survive_characters_outside_the_first_plane() {
        let hits = Finder::new(["🙂 é word 🙂 word"]).find("word").unwrap();
        let places: Vec<_> = hits.into_iter().map(|h| h.place).collect();
        assert_eq!(places, [5..9, 13..17]);
        assert_eq!(found("a 🙂 b", "🙂"), ["🙂"]);
    }

    #[test]
    fn the_whole_book_in_order_and_where_to_start() {
        let book = Finder::new(["holon", "nothing", "a holon, a holon"]);
        let hits = book.find("holon").unwrap();
        let at: Vec<_> = hits.iter().map(|h| (h.chapter, h.place.start)).collect();
        assert_eq!(at, [(0, 0), (2, 2), (2, 11)]);
        assert_eq!(first_from(&hits, 0, 0), Some(0));
        assert_eq!(first_from(&hits, 1, 0), Some(1));
        // A match half above the top of the screen still counts as here.
        assert_eq!(first_from(&hits, 2, 4), Some(1));
        assert_eq!(first_from(&hits, 2, 9), Some(2));
        assert_eq!(first_from(&hits, 2, 16), Some(0));
        assert_eq!(first_from(&[], 0, 0), None);
    }

    #[test]
    fn nothing_to_look_for_and_books_without_words() {
        let book = Finder::new(["a tree 木"]);
        assert_eq!(book.find(" "), None);
        assert_eq!(book.find("a").unwrap().len(), 1);
        assert_eq!(book.find("木").unwrap().len(), 1);
        assert_eq!(book.find("zebra").unwrap(), []);
        assert_eq!(Finder::new(["", " \n"]).blank(), 2);
        assert_eq!(book.blank(), 0);
    }

    #[test]
    fn a_drawn_page_gives_back_its_words() {
        let html =
            "<div class=\"pdf-sheet\" style=\"x\"><span>A&amp;B</span><span>&lt;c </span></div>";
        assert_eq!(drawn_text(html), "A&B<c ");
    }
}
