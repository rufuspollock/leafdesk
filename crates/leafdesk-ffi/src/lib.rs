//! The phone app's door into the engine. Swift calls these through bindings UniFFI writes
//! (see scripts/build-ios-core.sh); everything they do is in leafdesk-core, so the phone
//! reads the library and its notes with the same code as the desktop.
use leafdesk_core::RealPath as _;
use leafdesk_core::library::{capture, index, titles};
use leafdesk_core::notes;
use std::path::{Path, PathBuf};
use std::sync::Arc;

uniffi::setup_scaffolding!();

/// Something went wrong, said in words for a person.
#[derive(Debug, uniffi::Error)]
pub enum LeafError {
    Failed { message: String },
}

impl std::fmt::Display for LeafError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LeafError::Failed { message } => f.write_str(message),
        }
    }
}

impl From<anyhow::Error> for LeafError {
    fn from(error: anyhow::Error) -> Self {
        LeafError::Failed {
            message: format!("{error:#}"),
        }
    }
}

type Result<T> = std::result::Result<T, LeafError>;

/// A work as the library lists it.
#[derive(uniffi::Record)]
pub struct Work {
    pub title: String,
    pub author: String,
    /// The work's Markdown record, or the book itself when it has no record.
    pub record: String,
    /// The file to open to read it. For a work whose file is in storage and not on this
    /// device it is where the file will be once fetched.
    pub reading_path: String,
    pub format: String,
    /// How many highlights and notes it has.
    pub notes: u32,
    /// How far through, from 0 to 1, once started.
    pub progress: Option<f32>,
}

impl From<index::SearchHit> for Work {
    fn from(hit: index::SearchHit) -> Self {
        Work {
            title: hit.title,
            author: hit.author,
            record: hit.path.to_string_lossy().into_owned(),
            reading_path: hit.reading_path.to_string_lossy().into_owned(),
            format: hit.format,
            notes: hit.notes as u32,
            progress: hit.progress,
        }
    }
}

/// One highlight, with the comment written under it.
#[derive(uniffi::Record)]
pub struct Highlight {
    pub id: String,
    pub chapter: String,
    pub quote: String,
    pub comment: String,
}

/// The library at one folder: a copy of the library repository on this device.
#[derive(uniffi::Object)]
pub struct Library {
    root: PathBuf,
}

#[uniffi::export]
impl Library {
    /// Opens the library at `root`, keeping the index and caches in `data_dir` (the app's
    /// own container on the phone).
    #[uniffi::constructor]
    pub fn open(root: String, data_dir: String) -> Result<Arc<Self>> {
        let _ = leafdesk_core::DATA_DIR.set(PathBuf::from(&data_dir));
        std::fs::create_dir_all(&data_dir).map_err(anyhow::Error::from)?;
        // The index works on real paths; a temporary or container folder is often reached
        // through a link (/var is /private/var), and the two must agree.
        let root = PathBuf::from(root);
        let root = root.real_path().unwrap_or(root);
        capture::set_vault_root(&root)?;
        Ok(Arc::new(Library { root }))
    }

    /// Reads the library's records into the search index. Quick when little has changed.
    /// Returns how many records could not be read.
    pub fn index(&self) -> Result<u32> {
        let sources = capture::folder(&self.root, capture::SOURCES);
        // A phone holds one library, but iOS may move the app's folder (on reinstalling, for
        // one), and the index would keep the books under the old path as well.
        let sources = sources.real_path().unwrap_or(sources);
        for (root, _) in index::roots(&index::connect()?)? {
            if root != sources {
                index::forget_path(&root)?;
            }
        }
        let unread = index::index_path(&sources)?.len() as u32;
        // Note counts and how far through each book is, for the list.
        index::refresh_marks(&index::connect()?)?;
        Ok(unread)
    }

    /// The books last opened, newest first.
    pub fn recent(&self, limit: u32) -> Result<Vec<Work>> {
        let conn = index::connect()?;
        Ok(index::recent(&conn, limit as usize)?
            .into_iter()
            .map(Work::from)
            .collect())
    }

    /// What is being read, for a device that has opened nothing yet: books started and not
    /// finished, or, while their files are away and how far through can't be told, the books
    /// with highlights.
    pub fn reading(&self, limit: u32) -> Result<Vec<Work>> {
        let conn = index::connect()?;
        let mut works = index::shelf(&conn, &index::Shelf::Reading, limit as usize)?;
        if works.is_empty() {
            works = index::shelf(&conn, &index::Shelf::WithNotes, limit as usize)?;
        }
        Ok(works.into_iter().map(Work::from).collect())
    }

    /// Every work, as the full list shows them.
    pub fn all(&self, limit: u32) -> Result<Vec<Work>> {
        let conn = index::connect()?;
        Ok(index::shelf(&conn, &index::Shelf::All, limit as usize)?
            .into_iter()
            .map(Work::from)
            .collect())
    }

    /// Works whose title and authors answer `query`, best first, as Home on the Mac finds them.
    pub fn search(&self, query: String) -> Result<Vec<Work>> {
        let (hits, _) = titles::find(&index::connect()?, &query, 100)?;
        Ok(hits.into_iter().map(Work::from).collect())
    }

    /// A work's highlights and comments, from the same notes files the desktop writes.
    pub fn highlights(&self, record: String) -> Result<Vec<Highlight>> {
        let page = index::notes_file(Path::new(&record));
        let Some(doc) = notes::load(&page)? else {
            return Ok(Vec::new());
        };
        Ok(doc
            .notes
            .into_iter()
            .map(|n| Highlight {
                quote: n.words(),
                id: n.id,
                chapter: n.chapter,
                comment: n.body,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_library_lists_its_works_and_their_highlights() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("library");
        let sources = root.join("sources");
        std::fs::create_dir_all(&sources).unwrap();
        std::fs::create_dir_all(root.join("files")).unwrap();
        let fixture =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/garden.epub");
        std::fs::copy(fixture, root.join("files/garden.epub")).unwrap();
        std::fs::write(
            sources.join("garden.md"),
            "---\ntype: leafdesk-source\nid: garden\ntitle: The Garden\nsource: capture\nauthors:\n- Ada Gardener\nattachment: ../files/garden.epub\n---\n\n# The Garden\n",
        )
        .unwrap();
        std::fs::write(
            sources.join("garden.notes.md"),
            "# Notes on The Garden\n\n> a slow argument ^aaaa1111\n\nWith the weather.\n",
        )
        .unwrap();
        std::fs::write(
            sources.join("garden.notes.jsonl"),
            "{\"leafdesk\":\"locators/1\",\"source\":\"garden.md\",\"edition\":\"x\"}\n{\"position\":{\"chapter\":0,\"offset\":0.0}}\n{\"tag\":\"aaaa1111\",\"id\":\"urn:uuid:1\",\"chapter\":\"c1\",\"start\":0,\"end\":15,\"exact\":\"a slow argument\",\"prefix\":\"\",\"suffix\":\"\"}\n",
        )
        .unwrap();
        let library = Library::open(
            root.to_string_lossy().into(),
            tmp.path().join("data").to_string_lossy().into(),
        )
        .unwrap();
        assert_eq!(library.index().unwrap(), 0);
        let all = library.all(50).unwrap();
        let garden = all
            .iter()
            .find(|w| w.title == "The Garden")
            .expect("listed");
        assert_eq!(garden.notes, 1);
        assert_eq!(library.reading(6).unwrap().len(), 1);
        // Search looks at titles and authors, not inside the books.
        assert_eq!(library.search("gardener garden".into()).unwrap().len(), 1);
        assert_eq!(index::search("moths").unwrap().len(), 1);
        assert!(library.search("moths".into()).unwrap().is_empty());

        let highlights = library.highlights(garden.record.clone()).unwrap();
        assert_eq!(highlights.len(), 1);
        assert_eq!(highlights[0].quote, "a slow argument");
        assert_eq!(highlights[0].comment, "With the weather.");

        // iOS moves the app's folder: the library is now elsewhere, the index the same.
        let moved = tmp.path().join("moved");
        std::fs::rename(&root, &moved).unwrap();
        let library = Library::open(
            moved.to_string_lossy().into(),
            tmp.path().join("data").to_string_lossy().into(),
        )
        .unwrap();
        library.index().unwrap();
        assert_eq!(library.all(50).unwrap().len(), 1);
    }
}
