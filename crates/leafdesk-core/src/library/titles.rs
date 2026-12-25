//! Finding a work by its title and authors, as the box on Home does. A library's titles are
//! few enough to look at every one, so what counts as a match, and
//! which comes first, is decided here rather than by a full-text index.
use super::index::{COLS, FOLDED, LOOSE, SearchHit, hit};
use crate::book::find::fold;
use anyhow::Result;
use rusqlite::Connection;

/// Words that say little about which work is meant, so a slip in one hides nothing.
const SMALL: [&str; 14] = [
    "the", "a", "an", "of", "and", "in", "on", "to", "for", "by", "with", "or", "from", "at",
];

/// The words of a title, a list of authors or a query, folded. Initials also count together,
/// so "jrr" finds J. R. R. Tolkien.
fn words(text: &str) -> Vec<String> {
    let folded = fold(text).replace('\'', "");
    let mut words: Vec<String> = Vec::new();
    let mut initials = String::new();
    for word in folded.split(|c: char| !c.is_alphanumeric()) {
        if word.is_empty() {
            continue;
        }
        if word.chars().count() == 1 {
            initials.push_str(word);
        } else {
            if initials.chars().count() > 1 {
                words.push(std::mem::take(&mut initials));
            }
            initials.clear();
        }
        words.push(word.to_owned());
    }
    if initials.chars().count() > 1 {
        words.push(initials);
    }
    words
}

/// Whether `typed` is `word`, or its beginning, but for a slip or two of the fingers: a letter
/// wrong, missing, extra, or two swapped.
fn slipped(typed: &[char], word: &str) -> bool {
    let allowed = match typed.len() {
        0..=3 => return false,
        4..=7 => 1,
        _ => 2,
    };
    let word: Vec<char> = word.chars().take(typed.len() + allowed).collect();
    if word.len() + allowed < typed.len() {
        return false;
    }
    let mut before: Vec<usize> = Vec::new();
    let mut last: Vec<usize> = (0..=word.len()).collect();
    for (i, &a) in typed.iter().enumerate() {
        let mut row = vec![i + 1];
        for (j, &b) in word.iter().enumerate() {
            let mut cost = (last[j] + usize::from(a != b))
                .min(last[j + 1] + 1)
                .min(row[j] + 1);
            if i > 0 && j > 0 && a == word[j - 1] && typed[i - 1] == b {
                cost = cost.min(before[j - 1] + 1);
            }
            row.push(cost);
        }
        before = std::mem::replace(&mut last, row);
    }
    // The rest of the word may not have been typed yet.
    last.into_iter().min().is_some_and(|cost| cost <= allowed)
}

/// The words that tell one work from another; all of them when there are only small ones.
fn telling(words: &[String]) -> Vec<&str> {
    let all = || words.iter().map(String::as_str);
    let some: Vec<&str> = all().filter(|w| !SMALL.contains(w)).collect();
    if some.is_empty() {
        all().collect()
    } else {
        some
    }
}

struct Query {
    all: Vec<String>,
    telling: Vec<String>,
    phrase: String,
}
impl Query {
    fn new(text: &str) -> Option<Self> {
        let all: Vec<String> = fold(text)
            .replace('\'', "")
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
            .collect();
        (!all.is_empty()).then(|| Self {
            phrase: all.join(" "),
            telling: telling(&all).into_iter().map(str::to_owned).collect(),
            all,
        })
    }
    /// How well a work answers, or None when one of the words is in neither its title nor
    /// its authors. `slips` lets misspelt words through.
    fn score(&self, title: &str, author: &str, slips: bool) -> Option<f32> {
        let (title_words, author_words) = (words(title), words(author));
        let mut score = 0.;
        for typed in &self.telling {
            let letters: Vec<char> = typed.chars().collect();
            let best = title_words
                .iter()
                .chain(&author_words)
                .map(|word| {
                    if word == typed {
                        10.
                    } else if word.starts_with(typed.as_str()) {
                        8.
                    } else if (letters.len() > 2 || !typed.is_ascii()) && word.contains(typed) {
                        4.
                    } else if slips && slipped(&letters, word) {
                        2.
                    } else {
                        0.
                    }
                })
                .fold(0., f32::max);
            if best == 0. {
                return None;
            }
            score += best;
        }
        score /= self.telling.len() as f32;
        // The words in the order typed, and above all at the start of the title.
        let title_run = title_words.join(" ");
        let main = words(title.split([':', '(']).next().unwrap_or_default());
        let asked = telling(&self.all).join(" ");
        let full = telling(&title_words).join(" ");
        if full == asked || telling(&main).join(" ") == asked {
            score += 20.;
        } else if full.starts_with(&asked) {
            score += 10.;
        } else if self.all.len() > 1
            && [title_run, author_words.join(" ")]
                .iter()
                .any(|run| format!(" {run}").contains(&format!(" {}", self.phrase)))
        {
            score += 6.;
        }
        // A short title says more about each of its words than a long one.
        Some(score + 3. / title_words.len().max(1) as f32)
    }
}

/// The works whose title and authors answer `query`, best first, and how many there are in
/// all. Every word has to be found; misspelt words are allowed for only when nothing matches
/// as typed.
pub fn find(conn: &Connection, query: &str, limit: usize) -> Result<(Vec<SearchHit>, usize)> {
    let Some(query) = Query::new(query) else {
        return Ok((Vec::new(), 0));
    };
    let works = conn
        .prepare_cached(&format!(
            "SELECT works.id,catalog.title,catalog.author,coalesce(works.opened,0),{LOOSE} FROM catalog JOIN works ON works.id=catalog.rowid WHERE NOT {FOLDED}"
        ))?
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, bool>(4)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let look = |slips: bool| {
        let mut found: Vec<_> = works
            .iter()
            .filter_map(|(id, title, author, opened, loose)| {
                let score = query.score(title, author, slips)?
                    // A file known only by its name comes after the works with details.
                    - if *loose { 5. } else { 0. }
                    + if *opened > 0 { 2. } else { 0. };
                Some((score, *opened, title, *id))
            })
            .collect();
        found.sort_by(|a, b| {
            b.0.total_cmp(&a.0)
                .then(b.1.cmp(&a.1))
                .then_with(|| a.2.cmp(b.2))
                .then(a.3.cmp(&b.3))
        });
        found
    };
    let mut found = look(false);
    if found.is_empty() {
        found = look(true);
    }
    let mut one = conn.prepare_cached(&format!("{COLS} WHERE works.id=?1"))?;
    let hits = found
        .iter()
        .take(limit)
        .map(|(.., id)| Ok(one.query_row([id], hit)?.1))
        .collect::<Result<Vec<_>>>()?;
    Ok((hits, found.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIBRARY: [(&str, &str); 14] = [
        ("Sex, Ecology, Spirituality", "Ken Wilber"),
        (
            "Integral Spirituality: A Startling New Role for Religion",
            "Ken Wilber",
        ),
        ("Governing the Commons", "Ostrom, Elinor"),
        (
            "Free, fair, and alive: the insurgent power of the commons",
            "David Bollier, Silke Helfrich",
        ),
        (
            "The Goal: A Process of Ongoing Improvement",
            "Eliyahu M. Goldratt",
        ),
        ("The goalkeeper’s goal and other goals", "A. Writer"),
        ("The Lotus Sutra", "Kumārajīva, Tsugunari Kubo"),
        ("The Fellowship of the Ring", "J. R. R. Tolkien"),
        ("Albion's Seed", "David Hackett Fischer"),
        ("Why Nations Fail", "Daron Acemoglu, James A. Robinson"),
        ("China", "Edward Rutherfurd"),
        ("Follow-up of the report on China and the commons", ""),
        ("FirstPrinciplesFirstValues.pdf", ""),
        ("木を見る", "山田"),
    ];
    fn found(query: &str) -> Vec<&'static str> {
        let Some(query) = Query::new(query) else {
            return Vec::new();
        };
        let look = |slips| {
            let mut hits: Vec<_> = LIBRARY
                .iter()
                .filter_map(|(t, a)| Some((query.score(t, a, slips)?, *t)))
                .collect();
            hits.sort_by(|a, b| b.0.total_cmp(&a.0));
            hits.into_iter().map(|(_, t)| t).collect::<Vec<_>>()
        };
        let hits = look(false);
        if hits.is_empty() { look(true) } else { hits }
    }

    #[test]
    fn words_in_any_order_from_title_and_author_together() {
        assert_eq!(found("wilber ecology"), ["Sex, Ecology, Spirituality"]);
        assert_eq!(found("commons ostrom"), ["Governing the Commons"]);
        assert_eq!(found("elinor ostrom"), ["Governing the Commons"]);
        assert_eq!(found("wilber").len(), 2);
        // Every word counts: no work has both.
        assert!(found("wilber commons").is_empty());
    }

    #[test]
    fn unfinished_words_accents_apostrophes_and_initials() {
        assert_eq!(found("acem nat"), ["Why Nations Fail"]);
        assert_eq!(found("kumarajiva"), ["The Lotus Sutra"]);
        assert_eq!(found("albions seed"), ["Albion's Seed"]);
        assert_eq!(found("albion’s"), ["Albion's Seed"]);
        assert_eq!(found("jrr tolkien"), ["The Fellowship of the Ring"]);
        assert_eq!(found("j.r.r. tolk"), ["The Fellowship of the Ring"]);
        assert_eq!(found("values"), ["FirstPrinciplesFirstValues.pdf"]);
        assert_eq!(found("木"), ["木を見る"]);
    }

    #[test]
    fn the_title_meant_comes_first() {
        assert_eq!(
            found("the goal")[0],
            "The Goal: A Process of Ongoing Improvement"
        );
        assert_eq!(
            found("goal")[0],
            "The Goal: A Process of Ongoing Improvement"
        );
        assert_eq!(found("china")[0], "China");
        assert_eq!(found("commons")[0], "Governing the Commons");
        assert_eq!(found("spirituality")[0], "Sex, Ecology, Spirituality");
    }

    #[test]
    fn slips_are_forgiven_only_when_nothing_matches_as_typed() {
        assert_eq!(found("ostrum"), ["Governing the Commons"]);
        assert_eq!(found("wlibre").len(), 0);
        assert_eq!(found("wilbur").len(), 2);
        assert_eq!(found("sprituality ecology"), ["Sex, Ecology, Spirituality"]);
        assert_eq!(found("acemgolu"), ["Why Nations Fail"]);
        assert!(found("zebra").is_empty());
        assert!(found("cat").is_empty());
        assert!(found("  - ").is_empty());
    }
}
