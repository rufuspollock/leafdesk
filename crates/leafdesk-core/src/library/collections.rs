//! Collections made by hand: a Markdown page per collection in the library's `collections`
//! folder, listing its works as wiki links under `## Works`, the same shape the Zotero import
//! writes. Filing a work adds its link and takes the work out of Unfiled.
use super::capture::{self, COLLECTIONS, SOURCES};
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

const WORKS: &str = "\n## Works\n";

fn slug(name: &str) -> String {
    let slug = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .chars()
        .take(40)
        .collect::<String>()
        .to_lowercase();
    if slug.is_empty() {
        "collection".into()
    } else {
        slug
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn yaml_text(text: &str) -> String {
    serde_yaml_ng::to_string(&one_line(text))
        .map(|s| s.trim_end().to_owned())
        .unwrap_or_else(|_| format!("'{}'", text.replace('\'', "''")))
}

/// A new, empty collection page, named as the reader typed it. Returns its path.
pub fn create(root: &Path, name: &str) -> Result<PathBuf> {
    let name = one_line(name);
    anyhow::ensure!(!name.is_empty(), "A collection needs a name");
    let dir = capture::folder(root, COLLECTIONS);
    fs::create_dir_all(&dir)?;
    let mut hash = Sha256::new();
    hash.update(b"leafdesk-collection\0");
    hash.update(name.as_bytes());
    let stem = format!("{}-{}", slug(&name), &format!("{:x}", hash.finalize())[..8]);
    let path = dir.join(format!("{stem}.md"));
    if !path.exists() {
        let title = yaml_text(&name);
        fs::write(
            &path,
            format!(
                "---\ntype: leafdesk-collection\ntitle: {title}\npath: {title}\n---\n\n# {name}\n"
            ),
        )?;
    }
    Ok(path)
}

fn link_for(record: &Path) -> Result<String> {
    Ok(record
        .file_stem()
        .context("Not a library record")?
        .to_string_lossy()
        .into_owned())
}

/// Whether a collection page lists a record.
pub fn contains(page: &Path, record: &Path) -> bool {
    let (Ok(text), Ok(stem)) = (fs::read_to_string(page), link_for(record)) else {
        return false;
    };
    text.contains(&format!("[[{stem}|")) || text.contains(&format!("[[{stem}]]"))
}

/// File a record in a collection: its link is added to the page, once, and it leaves Unfiled.
pub fn add(page: &Path, record: &Path, title: &str) -> Result<()> {
    anyhow::ensure!(
        capture::is_folder(record.parent().and_then(Path::file_name), SOURCES),
        "Only a book kept in the LeafDesk library can go in a collection"
    );
    if !contains(page, record) {
        let text = fs::read_to_string(page)?;
        let line = format!("- [[{}|{}]]\n", link_for(record)?, one_line(title));
        let text = match text.find(WORKS) {
            Some(at) => {
                let start = at + WORKS.len();
                // The list ends where the next heading starts, or at the end of the page.
                let end = text[start..]
                    .find("\n## ")
                    .map_or(text.len(), |n| start + n + 1);
                let mut list = text[start..end].trim_end().to_owned();
                if list.is_empty() {
                    list.push('\n');
                }
                list.push('\n');
                list.push_str(&line);
                let rest = &text[end..];
                format!(
                    "{}{WORKS}{list}{}{rest}",
                    &text[..at],
                    if rest.is_empty() { "" } else { "\n" }
                )
            }
            None => format!("{}\n{WORKS}\n{line}", text.trim_end()),
        };
        fs::write(page, text)?;
    }
    capture::mark_filed(record)
}

/// Take a record out of a collection. Nothing else on the page changes.
pub fn remove(page: &Path, record: &Path) -> Result<()> {
    let stem = link_for(record)?;
    let text = fs::read_to_string(page)?;
    let kept: String = text
        .split_inclusive('\n')
        .filter(|l| {
            let l = l.trim_start();
            !(l.starts_with(&format!("- [[{stem}|")) || l.starts_with(&format!("- [[{stem}]]")))
        })
        .collect();
    if kept != text {
        fs::write(page, kept)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filing_adds_once_leaves_unfiled_and_can_be_undone() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("vault");
        let file = tmp.path().join("arrival.md");
        fs::write(&file, "# New arrival\n\nJust downloaded.").unwrap();
        let saved = capture::capture_file(&root, &file).unwrap();
        let other = capture::capture_markdown(&root, "# Second\n\nText.\n").unwrap();
        assert!(capture::is_unfiled(&saved.record));

        let page = create(&root, "Read next: winter").unwrap();
        assert_eq!(create(&root, "Read next: winter").unwrap(), page);
        add(&page, &saved.record, "New arrival").unwrap();
        add(&page, &saved.record, "New arrival").unwrap();
        add(&page, &other.record, "Second").unwrap();
        assert!(contains(&page, &saved.record) && contains(&page, &other.record));
        assert!(!capture::is_unfiled(&saved.record));
        let text = fs::read_to_string(&page).unwrap();
        assert_eq!(text.matches("|New arrival]]").count(), 1);
        assert!(text.starts_with("---\ntype: leafdesk-collection\ntitle: 'Read next: winter'"));

        remove(&page, &saved.record).unwrap();
        assert!(!contains(&page, &saved.record) && contains(&page, &other.record));
    }

    #[test]
    fn adds_inside_the_works_list_of_an_imported_page() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("vault");
        let saved = capture::capture_markdown(&root, "# Third\n\nText.\n").unwrap();
        let dir = capture::folder(&root, COLLECTIONS);
        fs::create_dir_all(&dir).unwrap();
        let page = dir.join("imported-00000000.md");
        fs::write(
            &page,
            "---\ntype: leafdesk-collection\ntitle: Old\n---\n\n# Old\n\n## Works\n\n- [[a|A]]\n\n## Notes\n\nKeep me.\n",
        )
        .unwrap();
        add(&page, &saved.record, "Third").unwrap();
        let text = fs::read_to_string(&page).unwrap();
        assert!(text.contains("- [[a|A]]\n- [[third-"), "{text}");
        assert!(text.ends_with("\n## Notes\n\nKeep me.\n"), "{text}");
    }
}
