# The library on disk

Use **Library Home** to browse the books you already own. Indexing an existing folder leaves the works in place. Paste or drop directly on Home to keep a managed copy of a book or save a source URL for later. A copied file, file path, document link, ISBN or DOI is enough. Ordinary words pasted into search are looked for among titles and authors when you press Return. The same operations are available in the terminal.

```sh
leafdesk vault
leafdesk vault "$HOME/Documents/Reading"
leafdesk capture ~/Downloads/paper.pdf
leafdesk capture https://www.gutenberg.org/cache/epub/23/pg23-images-3.epub
leafdesk capture https://www.gutenberg.org/ebooks/23
```

By default, the managed vault is `~/.leafdesk/library`: a Git repository of records, with the books in its `files/` folder, which Git ignores and which is only a cache when storage is set up. `leafdesk vault FOLDER` chooses another place. Older libraries named the folders `Sources/`, `Files/` and `Collections/`; Leafdesk still reads those. When available, the library shows an embedded EPUB cover, or looks for a cover by exact ISBN on Open Library when you capture a source. Covers are cached on this device. Use `leafdesk covers off` to disable online cover lookup and `leafdesk covers on` to enable it again. [Open Library Covers API](https://openlibrary.org/dev/docs/api/covers)

When you add a book or paper, its title, authors, year and publisher are filled in. The file and its name come first, so "McAdam - Freedom Summer (1988).pdf" gives an author, a title and a year. Then an ISBN printed in it is looked up at Open Library, or a DOI at Crossref. Only the ISBN or DOI is sent, never the file's name or its text, and the answer is used only when its title matches the file's name or opening pages. The record's `details` field says where each value came from. To correct one, edit the record's front matter; it is not looked up again. A lookup that could not reach the catalogue is tried again the next time Leafdesk opens. Records brought from Zotero or Apple Books are left as they are. `leafdesk lookup off` turns this off, and so does `leafdesk covers off`.

The first command prints the vault location. The second selects a folder. You can open that folder directly as an Obsidian vault. Each captured source has a readable Markdown record and an attachment link when a document is available.

```text
Reading/
  sources/    Markdown source records and annotations for managed books
  files/      Managed EPUB, PDF and Markdown attachments
  .gitignore
```

The SQLite catalog and device preferences live in the app’s local data directory. The catalog can be rebuilt with `leafdesk index /path/to/Reading/Sources`. Books read in place continue to use annotation sidecars beside their original files. Use `leafdesk notes /path/to/book.epub` when you want ordinary Markdown excerpts for a vault note.

## Git for records, ordinary files for attachments

A Git repository in the vault can track the small Markdown records and notes files under `sources/`. Capturing into a new vault supplies a Git ignore rule for the attachment directory. The choice of private remote is yours. Leafdesk adds a few lines to the repository's `.gitattributes` the first time it saves notes there (`*.notes.md merge=union` and the like), so notes added on two devices merge without a conflict. There is nothing to set up. If both devices edited the same comment, both wordings are kept for you to tidy.

### Leafdesk keeps the repository in step on its own

Since 18 December 2026 the app syncs the library repository itself, so notes written on one Mac reach another without anyone running Git. It syncs when it starts, when you come back to its window (at most once a minute), when you leave it, and ten seconds after you save or remove a note. Each round commits what changed, fetches, merges and pushes.

- **Only what Leafdesk keeps is committed:** `sources/`, `collections/`, `.gitattributes` and `storage.json`. Anything else in the repository, and anything you staged by hand, is left for you. Commits are titled "Notes and records from" and the machine's name.
- **It uses Git's own sign-in.** The app runs `git`, so the remote's sign-in is whatever Git on the Mac already uses (the keychain for GitHub over HTTPS, an SSH key). Git is never allowed to stop and ask for a password; if it cannot sign in, the app says so.
- **It never forces.** When something needs you, it stops, says what and where in the library's status line, and loses nothing: changes on both sides that clash (it aborts the merge and keeps your commit), a merge or rebase you left half done, or a history on the remote that was rewritten. In the last case it puts this Mac's work on a branch named `leafdesk-rescue-…` and stops syncing until you run `leafdesk sync resume`. A lock left by a Git that was killed is cleared after ten minutes.
- **An open book shows notes that arrive** from another device, and keeps your place on this Mac. Records that arrive are indexed again.
- **Without a remote** it still commits, so the history is kept on this Mac.

```sh
leafdesk sync          # sync now and say what happened
leafdesk sync off      # stop the app syncing on this machine (on to start again)
leafdesk sync resume   # start again after it stopped on a rewritten history
```

Running Git by hand still works alongside it.

For the attachments, the simplest single-Mac setup is to keep `files/` on disk with your normal backup. For a second desktop, choose a dedicated folder in a configured Google Drive or Cloudflare R2 remote. Leafdesk delegates explicit transfers to rclone. The examples below assume you have already configured a remote named `drive` and selected the intended vault.

```sh
leafdesk attachments push drive:Reading/Files --dry-run
leafdesk attachments push drive:Reading/Files
```

On the second computer, clone the metadata repository, select that clone with `leafdesk vault /path/to/clone`, then recover the attachments and index the records.

```sh
leafdesk attachments pull drive:Reading/Files --dry-run
leafdesk attachments pull drive:Reading/Files
leafdesk index /path/to/clone/Sources
```

For R2 use the name of your S3-compatible rclone remote and a bucket/prefix, such as `r2:my-private-bucket/Reading/Files`. Each command copies one direction, retains destination-only files and asks rclone to reject modifications to existing files. It can be retried after an interruption. This is manual desktop transfer; the records and notes sync on their own (above), the book files do not yet. Git LFS is an alternative if you want to maintain large-file hosting and change your vault’s ignore rules.

## Your own bucket, with this Mac as a cache

The step beyond manual copying: storage you own holds every file of the library, and `files/` on each machine is only a cache of it. There is no Leafdesk account. Two kinds of storage work:

- **Google Drive, or anywhere else [rclone](https://rclone.org) reaches.** If rclone is already signed in to your Drive, this is one command and no keys: `leafdesk storage set --rclone NAME:Leafdesk/Files`, where NAME is one of `rclone listremotes`. The storage must be able to report a file's SHA-256, which Google Drive does. Each file takes a few seconds of overhead, so a first upload of a large library is slow.
- **A bucket** (Cloudflare R2 or any S3-compatible store), spoken to directly with no extra program. Set up as below.

Set it up once per library. The settings are a small `storage.json` in the library folder, in Git with the records, so a second machine picks them up from a clone.

```sh
leafdesk storage set --r2-account YOUR_ACCOUNT_ID --bucket leafdesk
leafdesk storage login
```

The two keys for the bucket are secrets, so they are not in that file. Leafdesk reads them from `LEAFDESK_STORAGE_ACCESS_KEY_ID` and `LEAFDESK_STORAGE_SECRET_ACCESS_KEY`. `leafdesk storage login`, run once with those set, saves them in the macOS keychain so the app can fetch files when started from the Dock.

```sh
leafdesk files status          # what is here, what is only in the bucket, what is not stored yet
leafdesk files push            # store every file that is not in the bucket yet
leafdesk files evict --all     # free this disk: remove local copies the bucket has
leafdesk files fetch --all     # bring everything back, e.g. before a flight
```

`fetch` and `evict` also take records, to bring back or free particular works.

- **Opening a work whose file is not here fetches it first.** The record, its notes and its place in the library are always on this machine; only the big file comes and goes.
- **Nothing is removed unless the bucket has the same file.** A file is checked against the hash and size written in its record when it was stored, and against the bucket, before the local copy goes. A download is checked the same way.
- **The records say what is stored.** A stored file's record gains `attachment_sha256` and `attachment_size`. There is no other list to keep in step.
- **A work's other files go too.** A MOBI, a DjVu scan or a Word file that the record links to in `files/` is stored, freed and fetched like the main file. Its hash is not written into the record; storage is asked what it holds, and a local copy is only removed when that matches.
- **Six files move at once**, so a large library is not held up by the round trip to the storage for each file.
- **Books you read in place are left alone.** A file that lives in a folder of yours is never uploaded or removed.

Not there yet: storing a file automatically the moment it is added, pinning works to keep offline, and removing the least-used files on its own when the disk is short.

## Books for testing

The private Life Itself collection supplied 27 real EPUBs for compatibility testing. Two separate Project Gutenberg EPUB3 examples provide a short memoir and a long chaptered novel for repeatable public-format testing. The application repository contains its own small test EPUB. [Frederick Douglass](https://www.gutenberg.org/ebooks/23) · [Moby Dick](https://www.gutenberg.org/ebooks/2701)
