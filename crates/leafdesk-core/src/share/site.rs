//! Shares as links, on the reader's own Flowershow site. One list of what is shared lives in
//! the library as `shares.jsonl`, which Git carries between Macs: one line per event,
//! `{"shared":{…}}` or `{"unshared":{…}}`, newest wins, so a union merge cannot bring back a
//! page that was taken down. Each shared line holds the page as it was published (a share is a
//! snapshot), so the site's folder can be rebuilt from the list alone and synced with `fl`.
//! See docs/plans/2026-12-24-sharing-notes.md, "Hosting, first version".
use super::Rendered;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// The list of shares, in the library folder.
pub const LIST: &str = "shares.jsonl";
/// The reader's shares site. Its address is `https://<SITE>-<flowershow user>.flowershow.me`.
/// Not `leafdesk`: that is the name of leafdesk.app itself.
pub const SITE: &str = "leafdesk-notes";
/// The shares site to use: `SITE`, or for tests the site named in `LEAFDESK_SHARES_SITE`, so a
/// test never touches the reader's real site.
pub fn site_name() -> String {
    std::env::var("LEAFDESK_SHARES_SITE")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| SITE.to_owned())
}
/// Where the "Read with LeafDesk" line on each page points.
const HOME: &str = "https://leafdesk.app";
/// The pages the app writes, and the files it alone owns in the site's folder.
const PAGE_FOLDERS: [&str; 2] = ["n", "b"];
/// The pages last sent to the site, so a sync that would drop one without an Unshare is refused.
const SENT: &str = ".leafdesk-sent.json";

/// A page put on the site.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shared {
    /// The page's path in the site's folder: `n/k3v9q2xa.md` or `b/the-garden.md`.
    pub page: String,
    /// The link, once the page was up.
    pub url: String,
    /// Milliseconds since 1970.
    pub at: u64,
    /// The book's edition, as `Book::id`.
    pub book: String,
    /// The note shared, for a note's page; none for a book's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// How many notes the page holds.
    #[serde(default)]
    pub count: usize,
    /// The page as published.
    pub text: String,
}

/// A page taken down.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unshared {
    pub page: String,
    pub at: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Event {
    Shared(Shared),
    Unshared(Unshared),
}

impl Event {
    fn page(&self) -> &str {
        match self {
            Event::Shared(s) => &s.page,
            Event::Unshared(u) => &u.page,
        }
    }
    fn at(&self) -> u64 {
        match self {
            Event::Shared(s) => s.at,
            Event::Unshared(u) => u.at,
        }
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// Every event in the list, in file order. Lines this Leafdesk does not know are skipped.
pub fn events(library: &Path) -> Result<Vec<Event>> {
    let text = match std::fs::read_to_string(library.join(LIST)) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    Ok(text
        .lines()
        .filter_map(|line| serde_json::from_str(line.trim()).ok())
        .collect())
}

/// Adds an event to the end of the list.
pub fn record(library: &Path, event: &Event) -> Result<()> {
    std::fs::create_dir_all(library)?;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(library.join(LIST))?;
    writeln!(file, "{}", serde_json::to_string(event)?)?;
    Ok(())
}

/// What is on the site now, by page: for each page its newest event, kept if it is a share.
/// Of two events at the same moment the later line wins.
pub fn current(events: &[Event]) -> BTreeMap<String, Shared> {
    let mut newest: BTreeMap<&str, &Event> = BTreeMap::new();
    for event in events {
        match newest.get(event.page()) {
            Some(old) if old.at() > event.at() => {}
            _ => {
                newest.insert(event.page(), event);
            }
        }
    }
    newest
        .into_iter()
        .filter_map(|(page, e)| match e {
            Event::Shared(s) => Some((page.to_owned(), s.clone())),
            Event::Unshared(_) => None,
        })
        .collect()
}

/// The page sharing this note of this book, or the book's own page when `note` is none.
pub fn page_for<'a>(
    shared: &'a BTreeMap<String, Shared>,
    book: &str,
    note: Option<&str>,
) -> Option<&'a Shared> {
    shared
        .values()
        .find(|s| s.book == book && s.note.as_deref() == note)
}

/// Pages ever taken down, so a page missing from the site for that reason is expected.
fn unshared_pages(events: &[Event]) -> BTreeSet<String> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::Unshared(u) => Some(u.page.clone()),
            _ => None,
        })
        .collect()
}

/// A new page name for a note: eight random letters and digits.
pub fn note_page(shared: &BTreeMap<String, Shared>) -> String {
    loop {
        let id: String = uuid::Uuid::new_v4()
            .simple()
            .to_string()
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .take(8)
            .collect();
        let page = format!("n/{id}.md");
        if !shared.contains_key(&page) {
            return page;
        }
    }
}

/// A page name for a book: its title in lower case with hyphens, made unique.
pub fn book_page(shared: &BTreeMap<String, Shared>, title: &str, book: &str) -> String {
    use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
    let slug: String = title
        .nfkd()
        .filter(|c| !is_combining_mark(*c))
        .collect::<String>()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|w| !w.is_empty())
        .take(8)
        .collect::<Vec<_>>()
        .join("-");
    let slug = if slug.is_empty() {
        "notes".into()
    } else {
        slug
    };
    let mut n = 1;
    loop {
        let page = if n == 1 {
            format!("b/{slug}.md")
        } else {
            format!("b/{slug}-{n}.md")
        };
        match shared.get(&page) {
            Some(s) if s.book != book => n += 1,
            _ => return page,
        }
    }
}

/// The page as published: front matter for the link preview, the share, and a line saying
/// where it came from.
pub fn page_text(rendered: &Rendered, book_page: bool) -> String {
    let body = if book_page {
        // The front matter's title is the page's heading.
        rendered
            .markdown
            .split_once('\n')
            .filter(|(first, _)| first.starts_with("# "))
            .map_or(rendered.markdown.as_str(), |(_, rest)| rest.trim_start())
    } else {
        rendered.markdown.as_str()
    };
    format!(
        "---\ntitle: {}\ndescription: {}\n---\n\n{}\n\n<p class=\"leafdesk-mark\">Shared with <a href=\"{HOME}\">LeafDesk</a>, a reader for books and the notes you make in them.</p>\n",
        serde_json::to_string(&rendered.title).unwrap_or_default(),
        serde_json::to_string(&rendered.description).unwrap_or_default(),
        body.trim_end()
    )
}

const ROBOTS: &str = "User-agent: *\nDisallow: /\n";
const STYLE: &str = ".leafdesk-mark {\n  margin-top: 3rem;\n  font-size: 0.85em;\n  opacity: 0.7;\n}\nblockquote small {\n  opacity: 0.75;\n}\n";
const INDEX: &str = "---\ntitle: Shared notes\n---\n\nNotes on books, shared one link at a time with [LeafDesk](https://leafdesk.app).\n";

/// Writes the site's folder to hold exactly the shared pages, plus robots.txt (keep search
/// engines out), config.json (no RSS or llms.txt), a small stylesheet and a front page. Other
/// pages the app owns are deleted; `.flowershow`, which links the folder to its site, is kept.
/// Refuses when a page sent last time would go without an Unshare, which happens when the list
/// lost lines, so `fl` (which deletes what the folder lacks) never takes down a page by mistake.
pub fn build(folder: &Path, events: &[Event], extra: Option<&Shared>) -> Result<Vec<String>> {
    let mut shared = current(events);
    if let Some(page) = extra {
        shared.insert(page.page.clone(), page.clone());
    }
    let sent: Vec<String> = std::fs::read(folder.join(SENT))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let unshared = unshared_pages(events);
    let lost: Vec<&String> = sent
        .iter()
        .filter(|p| !shared.contains_key(*p) && !unshared.contains(*p))
        .collect();
    ensure!(
        lost.is_empty(),
        "The list of shared pages ({LIST}) has lost {} that the site still shows ({}), so the \
         site was not updated. Sync the library, or restore the list from Git, then try again.",
        lost.len(),
        lost.iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    std::fs::create_dir_all(folder)?;
    for dir in PAGE_FOLDERS {
        let dir = folder.join(dir);
        if dir.is_dir() {
            for entry in std::fs::read_dir(&dir)? {
                let path = entry?.path();
                if path.extension().is_some_and(|e| e == "md") {
                    std::fs::remove_file(path)?;
                }
            }
        }
    }
    for (page, share) in &shared {
        ensure!(
            PAGE_FOLDERS
                .iter()
                .any(|d| page.starts_with(&format!("{d}/")))
                && !page.contains(".."),
            "Unexpected page {page} in {LIST}"
        );
        let path = folder.join(page);
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(path, &share.text)?;
    }
    std::fs::write(folder.join("robots.txt"), ROBOTS)?;
    std::fs::write(folder.join("custom.css"), STYLE)?;
    std::fs::write(folder.join("index.md"), INDEX)?;
    std::fs::write(
        folder.join("config.json"),
        "{\n  \"siteName\": \"Shared notes\",\n  \"description\": \"Notes on books, shared with LeafDesk\",\n  \"enableRss\": false,\n  \"enableLlmsTxt\": false\n}\n",
    )?;
    Ok(shared.into_keys().collect())
}

/// Notes what the site holds after a sync went through.
fn remember_sent(folder: &Path, pages: &[String]) -> Result<()> {
    std::fs::write(folder.join(SENT), serde_json::to_vec(pages)?)?;
    Ok(())
}

/// The `fl` program. An app started from the Dock has a short PATH, so the usual places are
/// looked in too.
pub fn fl() -> Result<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let home = dirs::home_dir().unwrap_or_default();
    std::env::split_paths(&path)
        .chain([
            PathBuf::from("/usr/local/bin"),
            PathBuf::from("/opt/homebrew/bin"),
            home.join(".local/bin"),
            home.join("go/bin"),
        ])
        .map(|dir| dir.join("fl"))
        .find(|p| p.is_file())
        .context(
            "Sharing links needs the Flowershow program, fl, which is not installed. See \
             https://flowershow.app/docs/cli",
        )
}

/// The Flowershow user `fl` is signed in as, or none.
pub fn signed_in(fl: &Path) -> Result<Option<String>> {
    let out = Command::new(fl).arg("whoami").output()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let user = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("Logged in as:"))
        .map(|u| u.trim().to_owned());
    Ok(user.filter(|u| out.status.success() && !u.is_empty()))
}

/// Syncs the folder to its site with `fl` and gives the site's address. The first sync makes
/// the site, named `site`; later ones find it from the folder's `.flowershow`.
pub fn publish(fl: &Path, folder: &Path, site: &str) -> Result<String> {
    let mut command = Command::new(fl);
    command.arg("--json");
    if !folder.join(".flowershow").exists() {
        command.args(["--name", site]);
    }
    let out = command.arg(folder).output()?;
    let said = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        let why = why
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("");
        bail!("Flowershow did not take the page: {}", why.trim());
    }
    let json: serde_json::Value = said
        .lines()
        .rev()
        .find_map(|l| serde_json::from_str(l).ok())
        .or_else(|| serde_json::from_str(&said).ok())
        .context("Flowershow did not say where the site is")?;
    let url = json["url"]
        .as_str()
        .context("Flowershow did not say where the site is")?;
    Ok(url.trim_end_matches('/').to_owned())
}

/// A page's address on the site at `base`.
pub fn page_url(base: &str, page: &str) -> String {
    format!("{base}/{}", page.trim_end_matches(".md"))
}

/// Waits until the address answers (a new page takes a few seconds), or gives up.
pub fn wait_until_up(url: &str, limit: Duration) -> bool {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .http_status_as_error(false)
        .build()
        .new_agent();
    let started = Instant::now();
    while started.elapsed() < limit {
        if agent
            .get(url)
            .call()
            .is_ok_and(|r| r.status().as_u16() == 200)
        {
            return true;
        }
        std::thread::sleep(Duration::from_millis(1500));
    }
    false
}

/// Where a site's folder is kept: `shares/<site>` beside the library folder.
pub fn folder(library: &Path, site: &str) -> PathBuf {
    library
        .parent()
        .unwrap_or(library)
        .join("shares")
        .join(site)
}

/// Which book a share is of: its edition and the title its page is named by.
#[derive(Clone, Debug)]
pub struct Book {
    pub id: String,
    pub title: String,
}

impl Book {
    pub fn of(book: &crate::book::Book) -> Self {
        Self {
            id: book.id.clone(),
            title: super::Source::of(book).title,
        }
    }
}

/// What a share or an unshare did.
#[derive(Clone, Debug)]
pub struct Done {
    pub url: String,
    pub page: String,
    pub count: usize,
    /// How long it took, start to page up.
    pub took: Duration,
    /// The page answered at its link before giving up waiting.
    pub up: bool,
}

/// Writes the site's folder as it would be with this share in it, without sending anything:
/// the folder, the share's entry (with no link yet) and every page the folder holds.
pub fn prepare(
    library: &Path,
    site: &str,
    book: &Book,
    rendered: &Rendered,
    note: Option<&str>,
) -> Result<(PathBuf, Shared, Vec<String>)> {
    let events = events(library)?;
    let shared = current(&events);
    let page = match page_for(&shared, &book.id, note) {
        Some(old) => old.page.clone(),
        None if note.is_some() => note_page(&shared),
        None => book_page(&shared, &book.title, &book.id),
    };
    let entry = Shared {
        page,
        url: String::new(),
        at: now_ms(),
        book: book.id.clone(),
        note: note.map(str::to_owned),
        count: rendered.count,
        text: page_text(rendered, note.is_none()),
    };
    let folder = folder(library, site);
    let pages = build(&folder, &events, Some(&entry))?;
    Ok((folder, entry, pages))
}

/// Publishes a note's page (with `note`) or a book's page, or updates it if it was shared
/// before, and gives its link once the page answers. The list records the share only after the
/// site took it.
pub fn share(
    library: &Path,
    site: &str,
    book: &Book,
    rendered: &Rendered,
    note: Option<&str>,
) -> Result<Done> {
    let started = Instant::now();
    let fl = fl()?;
    ensure!(
        signed_in(&fl)?.is_some(),
        "Sign in to Flowershow first: run fl login in Terminal, then try again."
    );
    let (folder, mut entry, pages) = prepare(library, site, book, rendered, note)?;
    let page = entry.page.clone();
    let base = publish(&fl, &folder, site)?;
    remember_sent(&folder, &pages)?;
    entry.url = page_url(&base, &page);
    // The site has it now, so the list must say so whether or not it is up yet.
    record(library, &Event::Shared(entry.clone()))?;
    let up = wait_until_up(&entry.url, Duration::from_secs(90));
    Ok(Done {
        url: entry.url,
        page,
        count: entry.count,
        took: started.elapsed(),
        up,
    })
}

/// Takes down a page: records it, rebuilds the folder without it and syncs the site.
pub fn unshare(library: &Path, site: &str, page: &str) -> Result<Done> {
    let started = Instant::now();
    let fl = fl()?;
    ensure!(
        signed_in(&fl)?.is_some(),
        "Sign in to Flowershow first: run fl login in Terminal, then try again."
    );
    record(
        library,
        &Event::Unshared(Unshared {
            page: page.to_owned(),
            at: now_ms(),
        }),
    )?;
    let events = events(library)?;
    let folder = folder(library, site);
    let pages = build(&folder, &events, None)?;
    let base = publish(&fl, &folder, site)?;
    remember_sent(&folder, &pages)?;
    Ok(Done {
        url: page_url(&base, page),
        page: page.to_owned(),
        count: 0,
        took: started.elapsed(),
        up: false,
    })
}
