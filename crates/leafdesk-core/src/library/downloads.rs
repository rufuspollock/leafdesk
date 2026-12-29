//! Books waiting in Downloads. LeafDesk never adds them by itself: it finds the EPUBs and PDFs
//! that arrived lately, leaves out what the library already has and what Rufus said no to,
//! and offers the rest. What it learnt about each file is kept, so a file is read only once.
use super::capture::{self, FILES};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// How far back a download still counts as new.
pub const RECENT: Duration = Duration::from_secs(30 * 24 * 60 * 60);
/// A PDF shorter than this is a receipt, a ticket or a form, not something to read.
pub const SHORTEST_PDF: usize = 8;
/// The largest file capture accepts.
const LIMIT: u64 = 64 * 1024 * 1024;
const STATE: &str = "downloads.json";
const WAY: u8 = 1;

/// A file in Downloads that could be added.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub path: PathBuf,
    pub title: String,
    pub author: String,
    /// "epub" or "pdf".
    pub format: String,
    pub pages: usize,
    pub size: u64,
    /// When it arrived, in seconds since 1970.
    pub arrived: u64,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Seen {
    /// How it was read: files read by an earlier way are read again.
    #[serde(default)]
    way: u8,
    size: u64,
    modified: u64,
    hash: String,
    title: String,
    author: String,
    format: String,
    pages: usize,
}

#[derive(Default, Serialize, Deserialize)]
struct State {
    /// What each file was found to be, by path, while its size and time stay the same.
    #[serde(default)]
    seen: BTreeMap<PathBuf, Seen>,
    /// Files not to offer again, by the SHA-256 of their bytes, so a renamed copy stays out.
    #[serde(default)]
    declined: BTreeSet<String>,
}

fn state_path(data: &Path) -> PathBuf {
    data.join(STATE)
}
fn load(data: &Path) -> State {
    fs::read(state_path(data))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}
fn save(data: &Path, state: &State) -> Result<()> {
    fs::create_dir_all(data)?;
    let tmp = tempfile::NamedTempFile::new_in(data)?;
    serde_json::to_writer(&tmp, state)?;
    tmp.persist(state_path(data))?;
    Ok(())
}

fn secs(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn format_of(path: &Path) -> Option<&'static str> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "epub" => Some("epub"),
        "pdf" => Some("pdf"),
        _ => None,
    }
}

fn sha256(path: &Path) -> Result<String> {
    let mut file = fs::File::open(path)?;
    let mut digest = Sha256::new();
    let mut buffer = [0; 65536];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        digest.update(&buffer[..n]);
    }
    Ok(format!("{:x}", digest.finalize()))
}

fn inspect(path: &Path, format: &str, size: u64, modified: u64) -> Result<Seen> {
    let hash = sha256(path)?;
    let (title, author, pages) = match crate::book::load_for_search(path) {
        Ok(book) => {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let own = super::details::local(&book, &name);
            let author = if book.author.trim().is_empty() {
                own.authors.join(", ")
            } else {
                book.author
            };
            (own.title, author, book.chapters.len())
        }
        // Unreadable: remembered, so it is not read again, and never offered.
        Err(_) => (String::new(), String::new(), 0),
    };
    Ok(Seen {
        way: WAY,
        size,
        modified,
        hash,
        title: title.trim().to_owned(),
        author: author.trim().to_owned(),
        format: format.into(),
        pages,
    })
}

/// The SHA-256 of every book file the library already holds, however it came in: dropped
/// (named after the hash) or imported (hash kept in `attachment_sha256`).
fn held(root: &Path) -> HashSet<String> {
    capture::held_files(root).into_keys().collect()
}

/// The books in `downloads` worth offering, newest first. `data` is where LeafDesk keeps what
/// it learnt; `root` is the library.
pub fn scan(root: &Path, data: &Path, downloads: &Path, now: SystemTime) -> Result<Vec<Offer>> {
    let mut state = load(data);
    let held = held(root);
    let library_files = capture::folder(root, FILES);
    let mut offers = Vec::new();
    let mut kept = BTreeMap::new();
    let mut changed = false;
    let Ok(entries) = fs::read_dir(downloads) else {
        return Ok(offers);
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(format) = format_of(&path) else {
            continue;
        };
        if entry.file_name().to_string_lossy().starts_with('.') || path.starts_with(&library_files)
        {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        if !meta.is_file() || meta.len() == 0 || meta.len() > LIMIT {
            continue;
        }
        let modified = meta.modified().map(secs).unwrap_or(0);
        let arrived = meta.created().map(secs).unwrap_or(modified).max(modified);
        if secs(now).saturating_sub(arrived) > RECENT.as_secs() {
            continue;
        }
        let seen = match state.seen.get(&path) {
            Some(s) if s.way == WAY && s.size == meta.len() && s.modified == modified => s.clone(),
            _ => match inspect(&path, format, meta.len(), modified) {
                Ok(s) => {
                    changed = true;
                    s
                }
                Err(_) => continue,
            },
        };
        let keep = !seen.title.is_empty()
            && !(seen.format == "pdf" && seen.pages < SHORTEST_PDF)
            && !state.declined.contains(&seen.hash)
            && !held.contains(&seen.hash);
        if keep {
            offers.push(Offer {
                path: path.clone(),
                title: seen.title.clone(),
                author: seen.author.clone(),
                format: seen.format.clone(),
                pages: seen.pages,
                size: meta.len(),
                arrived,
            });
        }
        kept.insert(path, seen);
    }
    // Files gone from Downloads, or too old to offer, are forgotten.
    if changed || kept.len() != state.seen.len() {
        state.seen = kept;
        save(data, &state)?;
    }
    offers.sort_by(|a, b| b.arrived.cmp(&a.arrived).then(a.title.cmp(&b.title)));
    Ok(offers)
}

/// Not this one: it is not offered again, even under another name.
pub fn decline(data: &Path, path: &Path) -> Result<()> {
    let mut state = load(data);
    let hash = match state.seen.get(path) {
        Some(s) => s.hash.clone(),
        None => sha256(path)?,
    };
    state.declined.insert(hash);
    save(data, &state)
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn leafdesk_trash(path: *const std::os::raw::c_char) -> bool;
}

/// Move a file to the Trash, from where it can still be put back.
#[cfg(target_os = "macos")]
pub fn trash(path: &Path) -> Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes())?;
    anyhow::ensure!(
        unsafe { leafdesk_trash(c.as_ptr()) },
        "The Trash refused {}",
        path.display()
    );
    Ok(())
}
/// GLib's own command, which knows where each desktop and each disk keeps its trash.
#[cfg(not(any(target_os = "macos", windows)))]
pub fn trash(path: &Path) -> Result<()> {
    let out = crate::quiet("gio")
        .arg("trash")
        .arg("--")
        .arg(path)
        .output()?;
    anyhow::ensure!(
        out.status.success(),
        "The Trash refused {}: {}",
        path.display(),
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(())
}
/// Move a file to the Recycle Bin.
#[cfg(windows)]
pub fn trash(path: &Path) -> Result<()> {
    use std::{ffi::c_void, os::windows::ffi::OsStrExt, ptr};
    #[repr(C)]
    struct FileOperation {
        window: *mut c_void,
        action: u32,
        from: *const u16,
        to: *const u16,
        flags: u16,
        aborted: i32,
        names: *mut c_void,
        title: *const u16,
    }
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHFileOperationW(operation: *mut FileOperation) -> i32;
    }
    const DELETE: u32 = 3;
    // Keep it recoverable, ask nothing and show nothing; but do ask before the shell would
    // delete for good, as it does for a file too big for the Recycle Bin.
    const FLAGS: u16 = 0x0040 | 0x0010 | 0x0004 | 0x0400 | 0x4000;
    anyhow::ensure!(path.is_absolute(), "{} is not a full path", path.display());
    // The list of names ends with an empty one.
    let from: Vec<u16> = path.as_os_str().encode_wide().chain([0, 0]).collect();
    let mut operation = FileOperation {
        window: ptr::null_mut(),
        action: DELETE,
        from: from.as_ptr(),
        to: ptr::null(),
        flags: FLAGS,
        aborted: 0,
        names: ptr::null_mut(),
        title: ptr::null(),
    };
    // SAFETY: the structure and the names it points to outlive the call.
    let code = unsafe { SHFileOperationW(&mut operation) };
    anyhow::ensure!(
        code == 0 && operation.aborted == 0 && !path.exists(),
        "The Recycle Bin refused {} (code {code})",
        path.display()
    );
    Ok(())
}

/// Where downloads land.
pub fn folder() -> Option<PathBuf> {
    dirs::download_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-chapter EPUB with a title and an author.
    fn epub(dir: &Path, name: &str, title: &str) -> PathBuf {
        use std::io::Write;
        let path = dir.join(name);
        let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
        let plain = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, text) in [
            ("mimetype", "application/epub+zip".to_owned()),
            (
                "META-INF/container.xml",
                r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#.to_owned(),
            ),
            (
                "content.opf",
                format!(r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:test:{title}</dc:identifier><dc:title>{title}</dc:title><dc:creator>Ann Author</dc:creator><dc:language>en</dc:language></metadata><manifest><item id="ch" href="ch.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="ch"/></spine></package>"#),
            ),
            (
                "ch.xhtml",
                format!(r#"<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>{title}</title></head><body><h1>{title}</h1><p>Some words.</p></body></html>"#),
            ),
        ] {
            zip.start_file(name, plain).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        path
    }

    #[test]
    fn offers_new_books_once_and_leaves_out_what_is_held_or_declined() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("library");
        let data = tmp.path().join("data");
        let downloads = tmp.path().join("Downloads");
        fs::create_dir_all(&downloads).unwrap();
        let a = epub(&downloads, "a.epub", "Alpha Book");
        let b = epub(&downloads, "b.epub", "Beta Book");
        fs::write(downloads.join("notes.txt"), "not a book").unwrap();
        let now = SystemTime::now();

        let offers = scan(&root, &data, &downloads, now).unwrap();
        let titles: Vec<_> = offers.iter().map(|o| o.title.as_str()).collect();
        assert_eq!(offers.len(), 2, "{titles:?}");
        assert!(titles.contains(&"Alpha Book") && titles.contains(&"Beta Book"));
        assert_eq!(offers[0].author, "Ann Author");
        assert_eq!(offers[0].format, "epub");

        // Added to the library: no longer offered.
        capture::capture_file(&root, &a).unwrap();
        let offers = scan(&root, &data, &downloads, now).unwrap();
        assert_eq!(offers.len(), 1);
        assert_eq!(offers[0].title, "Beta Book");

        // Said no to, then renamed: still not offered.
        decline(&data, &b).unwrap();
        let renamed = downloads.join("b copy.epub");
        fs::rename(&b, &renamed).unwrap();
        assert!(scan(&root, &data, &downloads, now).unwrap().is_empty());

        // Held by an imported record, named by its own id with the hash in its front matter:
        // not offered either.
        let g = epub(&downloads, "g.epub", "Garden Book");
        let sha = sha256(&g).unwrap();
        fs::write(
            capture::folder(&root, capture::SOURCES).join("garden-zotero-1.md"),
            format!("---\ntype: leafdesk-source\nid: zotero-1\ntitle: Garden Book\nsource: zotero\nattachment: ../files/garden-zotero-1.epub\nattachment_sha256: {sha}\n---\n"),
        )
        .unwrap();
        assert!(scan(&root, &data, &downloads, now).unwrap().is_empty());
        fs::remove_file(&g).unwrap();

        // A month and more later, nothing there counts as new.
        fs::remove_file(&renamed).unwrap();
        epub(&downloads, "c.epub", "Gamma Book");
        let later = now + RECENT + Duration::from_secs(3600);
        assert!(scan(&root, &data, &downloads, later).unwrap().is_empty());
    }
}
