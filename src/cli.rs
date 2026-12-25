use crate::{book, library, store};
use anyhow::{Context, Result, bail, ensure};
use std::{
    ffi::OsString,
    io::Write,
    path::{Path, PathBuf},
};

mod attachments;

pub enum Launch {
    Library,
    Path(PathBuf),
    Folder(PathBuf),
    Book(PathBuf),
}

const HELP: &str = "Leafdesk — a desktop reader for books and papers

  leafdesk [PATH]           Browse the library, open a file, or add a collection
  leafdesk book FOLDER      Read a folder of Markdown chapters as one book
  leafdesk library [FOLDER] Browse your library, optionally adding a collection
  leafdesk vault [FOLDER]    Show or choose your managed library folder
  leafdesk capture SOURCE   Save a book path, URL, ISBN or DOI to the vault
  leafdesk covers on|off     Enable or disable Open Library cover lookup
  leafdesk lookup on|off     Enable or disable looking up a new book's title and authors
  leafdesk attachments push REMOTE:PATH [--dry-run]
  leafdesk attachments pull REMOTE:PATH [--dry-run]
                            Copy vault attachments with rclone (Drive, R2 or other remote)
  leafdesk zotero-import [ZOTERO] [--to FOLDER] [--also-in FOLDER] [--dry-run]
                            Import a Zotero data folder (default ~/Zotero) or a BibTeX/CSL JSON export
  leafdesk apple-books-import [--from FOLDER] [--to FOLDER]
                            Bring Apple Books highlights and notes across (Apple Books is not changed)
  leafdesk storage [set --rclone NAME:FOLDER | set --r2-account ID --bucket NAME | login]
                            Choose your own bucket for the library's files
  leafdesk files status|push|fetch|evict [RECORD… | --all]
                            Store files in the bucket, fetch them back, or free this disk
  leafdesk index PATH       Add or refresh a file or folder in the search index
  leafdesk forget FOLDER    Drop a folder from the search index, e.g. after moving it
  leafdesk find WORDS       Search the indexed titles, authors and full text
  leafdesk cite PATH        Print a short citation for a book
  leafdesk markdown PATH    Write a reading copy to standard output
  leafdesk notes PATH       Write quoted passages and notes as Markdown
  leafdesk anki PATH        Export written notes as two-column Anki TSV
  leafdesk share PATH [--note TAG] [--html]
                            Print a book's notes, or one note, with its source, ready to share
  leafdesk share PATH --link [--note TAG] [--site NAME] [--dry-run]
                            Publish them as a page on your Flowershow shares site and print the link
  leafdesk unshare PAGE [--site NAME]
                            Take a shared page down (PAGE as leafdesk shares lists it)
  leafdesk shares           List what you have shared
  leafdesk sync [on | off | resume]
                            Send and fetch the library's notes and records through its Git
                            remote now; the app also does this on its own
  leafdesk notes-convert PATH
                            Write Markdown notes from older JSON-LD files (kept untouched)

  --data-dir DIR            Choose the index and preferences directory
  --help                    Show this help
";

pub fn run(mut args: Vec<OsString>) -> Result<Option<Launch>> {
    if args.first().is_some_and(|s| s == "--data-dir") {
        ensure!(args.len() >= 2, "--data-dir needs a directory");
        let dir = PathBuf::from(args.remove(1));
        args.remove(0);
        std::fs::create_dir_all(&dir)?;
        crate::DATA_DIR
            .set(dir)
            .map_err(|_| anyhow::anyhow!("Data directory already selected"))?;
    }
    let Some(command) = args.first() else {
        return Ok(Some(Launch::Library));
    };
    let path = || -> Result<PathBuf> {
        ensure!(args.len() == 2, "Expected one path. See leafdesk --help.");
        Ok(PathBuf::from(&args[1]))
    };
    let mut output = std::io::stdout().lock();
    match command.to_str() {
        Some("--help" | "-h") => write!(output, "{HELP}")?,
        Some("--version" | "-V") => writeln!(output, "Leafdesk {}", env!("CARGO_PKG_VERSION"))?,
        Some("library") if args.len() == 1 => return Ok(Some(Launch::Library)),
        Some("library") => return Ok(Some(Launch::Folder(path()?))),
        Some("book") => return Ok(Some(Launch::Book(path()?))),
        Some("vault") => {
            if args.len() > 1 {
                library::capture::set_vault_root(&path()?)?;
            }
            writeln!(output, "{}", library::capture::vault_root()?.display())?;
        }
        Some("capture") => {
            ensure!(
                args.len() == 2,
                "Supply one book path, web URL, ISBN or DOI."
            );
            let root = library::capture::vault_root()?;
            let path = Path::new(&args[1]);
            let result = if path.exists() {
                library::capture::capture_file(&root, path)?
            } else if let Some(url) = args[1].to_str().and_then(library::identifiers::source_url) {
                library::capture::capture_url(&root, &url)?
            } else {
                bail!(
                    "Unrecognized source. Supply an existing book path, web URL, valid ISBN or DOI."
                );
            };
            writeln!(output, "{}", result.record.display())?;
            if let Some(warning) = &result.warning {
                eprintln!("{warning}");
            }
            output.flush()?;
            let _ = library::details::fill(&result.record);
            let _ = library::covers::cache_capture(&result);
            for error in library::index_path(&crate::library::capture::folder(
                &root,
                crate::library::capture::SOURCES,
            ))? {
                eprintln!("{error}");
            }
        }
        Some("zotero-import") => crate::zotero::run(&args[1..], &mut output)?,
        Some("apple-books-import") => crate::apple_books::run(&args[1..], &mut output)?,
        Some(name @ ("storage" | "files")) => crate::storage::run(name, &args[1..], &mut output)?,
        Some("covers") => {
            ensure!(args.len() == 2, "Use leafdesk covers on|off.");
            let enabled = match args[1].to_str() {
                Some("on") => true,
                Some("off") => false,
                _ => bail!("Use leafdesk covers on|off."),
            };
            library::covers::set_enabled(enabled)?;
        }
        Some("lookup") => {
            ensure!(args.len() == 2, "Use leafdesk lookup on|off.");
            let enabled = match args[1].to_str() {
                Some("on") => true,
                Some("off") => false,
                _ => bail!("Use leafdesk lookup on|off."),
            };
            library::details::set_enabled(enabled)?;
        }
        Some("attachments") => {
            ensure!(
                args.len() == 3 || (args.len() == 4 && args[3] == "--dry-run"),
                "Use leafdesk attachments push|pull REMOTE:PATH [--dry-run]."
            );
            attachments::copy(
                &library::capture::vault_root()?,
                args[1].to_str().unwrap_or_default(),
                args[2].to_str().unwrap_or_default(),
                args.len() == 4,
            )?;
        }
        Some("index") => {
            let errors = library::index_path(&path()?)?;
            for error in &errors {
                eprintln!("{error}");
            }
            ensure!(
                errors.is_empty(),
                "{} items could not be indexed",
                errors.len()
            );
        }
        Some("forget") => {
            let folder = args
                .get(1)
                .context("Name the folder to drop from the index")?;
            let folder = PathBuf::from(folder);
            // The folder may be gone, so take the path as written, made absolute.
            let folder = std::path::absolute(&folder)?;
            match library::forget_path(&folder)? {
                true => writeln!(output, "Dropped {} from the index.", folder.display())?,
                false => bail!("{} is not in the index.", folder.display()),
            }
        }
        Some("find") => {
            ensure!(args.len() > 1, "Enter a search term");
            let query = args[1..]
                .iter()
                .map(|s| s.to_string_lossy())
                .collect::<Vec<_>>()
                .join(" ");
            for hit in library::search(&query)? {
                writeln!(
                    output,
                    "{}\t{}\n  {}",
                    hit.title,
                    hit.path.display(),
                    hit.snippet.trim()
                )?;
            }
        }
        Some("sync") => {
            let root = library::capture::vault_root()?;
            match args.get(1).and_then(|a| a.to_str()) {
                Some("off") => {
                    crate::sync::set_enabled(false)?;
                    writeln!(
                        output,
                        "Leafdesk will not sync the library on this machine."
                    )?;
                }
                Some("on") => {
                    crate::sync::set_enabled(true)?;
                    writeln!(output, "Leafdesk will sync the library on this machine.")?;
                }
                Some("resume") => {
                    crate::sync::resume(&root)?;
                    writeln!(
                        output,
                        "Syncing can start again. Run leafdesk sync to sync now."
                    )?;
                }
                Some(other) => bail!("Unknown sync option {other}. Use on, off or resume."),
                None => {
                    ensure!(
                        root.join(".git").exists(),
                        "{} is not a Git repository, so there is nothing to sync.",
                        root.display()
                    );
                    let report = crate::sync::sync(&root)?;
                    let mut said = Vec::new();
                    if report.committed {
                        said.push("committed changes".to_owned());
                    }
                    if !report.changed.is_empty() {
                        said.push(format!("brought in {} changed files", report.changed.len()));
                    }
                    if report.pushed {
                        said.push("sent them".to_owned());
                    }
                    if !report.remote {
                        said.push("(no remote, so nothing was sent)".to_owned());
                    }
                    if said.is_empty() {
                        writeln!(output, "The library is already in sync.")?;
                    } else {
                        writeln!(output, "Synced: {}.", said.join(", "))?;
                    }
                    if !crate::sync::enabled() {
                        writeln!(
                            output,
                            "The app does not sync on its own here (leafdesk sync on)."
                        )?;
                    }
                }
            }
        }
        Some("notes-convert") => crate::notes::cli(&args[1..], &mut output)?,
        Some("shares") => {
            let library = library::capture::vault_root()?;
            let events = crate::share::site::events(&library)?;
            for (page, s) in crate::share::site::current(&events) {
                writeln!(output, "{page}\t{}\t{} notes", s.url, s.count)?;
            }
        }
        Some("unshare") => {
            let usage = "Use leafdesk unshare PAGE [--site NAME].";
            let page = args.get(1).context(usage)?.to_string_lossy().into_owned();
            let site = match (args.get(2).and_then(|a| a.to_str()), args.get(3)) {
                (Some("--site"), Some(name)) => name.to_string_lossy().into_owned(),
                (None, None) => crate::share::site::site_name(),
                _ => bail!("{usage}"),
            };
            let library = library::capture::vault_root()?;
            let events = crate::share::site::events(&library)?;
            ensure!(
                crate::share::site::current(&events).contains_key(&page),
                "{page} is not shared. See leafdesk shares."
            );
            let done = crate::share::site::unshare(&library, &site, &page)?;
            writeln!(
                output,
                "Took down {} in {:.1}s.",
                done.url,
                done.took.as_secs_f32()
            )?;
        }
        Some("share") => {
            let usage =
                "Use leafdesk share PATH [--note TAG] [--html | --link [--site NAME] [--dry-run]].";
            let (mut path, mut tag, mut html) = (None, None, false);
            let (mut link, mut dry, mut site) = (false, false, crate::share::site::site_name());
            let mut rest = args[1..].iter();
            while let Some(arg) = rest.next() {
                match arg.to_str() {
                    Some("--html") => html = true,
                    Some("--link") => link = true,
                    Some("--dry-run") => dry = true,
                    Some("--site") => {
                        site = rest.next().context(usage)?.to_string_lossy().into_owned()
                    }
                    Some("--note") => tag = Some(rest.next().context(usage)?.to_string_lossy()),
                    Some(flag) if flag.starts_with("--") => bail!("Unknown flag {flag}. {usage}"),
                    _ if path.is_none() => path = Some(PathBuf::from(arg)),
                    _ => bail!("{usage}"),
                }
            }
            let path = path.context(usage)?;
            let path = library::capture::reading_path(&path).unwrap_or(path);
            let book = book::load(&path)?;
            let quotes = crate::share::quotes(&book)?;
            let source = crate::share::Source::of(&book);
            let (shared, note_id) = match tag {
                Some(tag) => {
                    let quote = crate::share::find(&quotes, &tag)
                        .with_context(|| format!("No note {tag} in {}.", book.title))?;
                    (crate::share::note(&source, quote), Some(quote.id.clone()))
                }
                None => {
                    ensure!(!quotes.is_empty(), "{} has no notes yet.", book.title);
                    (crate::share::notes(&source, &quotes), None)
                }
            };
            if !link {
                write!(
                    output,
                    "{}",
                    if html { shared.html } else { shared.markdown }
                )?;
            } else {
                use crate::share::site;
                let library = library::capture::vault_root()?;
                if dry {
                    let (folder, entry, pages) = site::prepare(
                        &library,
                        &site,
                        &site::Book::of(&book),
                        &shared,
                        note_id.as_deref(),
                    )?;
                    writeln!(
                        output,
                        "Would send {} to the site {site}:",
                        folder.display()
                    )?;
                    for page in pages {
                        let mark = if page == entry.page {
                            "  (this share)"
                        } else {
                            ""
                        };
                        writeln!(output, "  {page}{mark}")?;
                    }
                    writeln!(output, "  robots.txt, config.json, custom.css, index.md")?;
                } else {
                    let done = site::share(
                        &library,
                        &site,
                        &site::Book::of(&book),
                        &shared,
                        note_id.as_deref(),
                    )?;
                    writeln!(output, "{}", done.url)?;
                    eprintln!(
                        "{} in {:.1}s{}",
                        match done.count {
                            1 => "1 note".to_owned(),
                            n => format!("{n} notes"),
                        },
                        done.took.as_secs_f32(),
                        if done.up {
                            ""
                        } else {
                            " (not up yet: try the link in a minute)"
                        }
                    );
                }
            }
        }
        Some("cite" | "markdown" | "notes" | "anki") => {
            let book = book::load(&path()?)?;
            match command.to_str().unwrap() {
                "cite" => {
                    if !book.author.is_empty() {
                        write!(output, "{}. ", book.author.trim_end_matches('.'))?;
                    }
                    writeln!(output, "{}.", book.title.trim_end_matches('.'))?;
                }
                "markdown" => write!(output, "{}", book::to_markdown(&book))?,
                mode => {
                    let state = store::State::load(&book)?;
                    if mode == "notes" {
                        writeln!(output, "# {} — reading notes\n", book.title)?;
                    } else {
                        writeln!(output, "#separator:Tab\n#html:false")?;
                    }
                    for note in state.notes {
                        let chapter = book
                            .chapters
                            .iter()
                            .find(|c| c.id == note.chapter)
                            .map_or(note.chapter.as_str(), |c| c.title.as_str());
                        if mode == "notes" {
                            writeln!(output, "## {chapter}\n")?;
                            for line in note.exact.lines() {
                                writeln!(output, "> {line}")?;
                            }
                            writeln!(output, "\n{}\n", note.body)?;
                        } else if !note.body.trim().is_empty() {
                            let clean =
                                |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
                            writeln!(
                                output,
                                "{}\t{} — {}, {}",
                                clean(&note.body),
                                clean(&note.exact),
                                clean(&book.title),
                                clean(chapter)
                            )?;
                        }
                    }
                }
            }
        }
        Some(arg) if arg.starts_with('-') => bail!("Unknown flag {arg}. See leafdesk --help."),
        _ if args.len() == 1 => return Ok(Some(Launch::Path(PathBuf::from(command)))),
        _ => bail!("Expected a file, folder or command. See leafdesk --help."),
    }
    Ok(None)
}
