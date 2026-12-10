# The library on disk

Use **Library Home** to browse the books you already own. Indexing an existing folder leaves the works in place. Use **Capture** to keep a managed copy of a book or save a source URL for later. The same operations are available in the terminal.

```sh
leafdesk vault
leafdesk vault "$HOME/Documents/Reading"
leafdesk capture ~/Downloads/paper.pdf
leafdesk capture https://www.gutenberg.org/cache/epub/23/pg23-images-3.epub
leafdesk capture https://www.gutenberg.org/ebooks/23
```

The first command prints the vault location. The second selects a folder. You can open that folder directly as an Obsidian vault. Each captured source has a readable Markdown record and an attachment link when a document is available.

```text
Reading/
  Sources/    Markdown source records and annotations for managed books
  Files/      Managed EPUB, PDF and Markdown attachments
  .gitignore
```

The SQLite catalog and device preferences live in the app’s local data directory. The catalog can be rebuilt with `leafdesk index /path/to/Reading/Sources`. Books read in place continue to use annotation sidecars beside their original files. Use `leafdesk notes /path/to/book.epub` when you want ordinary Markdown excerpts for a vault note.

## Git for records, ordinary files for attachments

A Git repository in the vault can track the small Markdown and JSON-LD files under `Sources/`. Capturing into a new vault supplies a Git ignore rule for the attachment directory. The choice of private remote is yours. Configure it once and use ordinary Git commits, pulls and pushes. If two devices change the same annotation file independently, review any Git conflict before opening the merged copy.

For the attachments, the simplest single-Mac setup is to keep `Files/` on disk with your normal backup. For a second desktop, choose a dedicated folder in a configured Google Drive or Cloudflare R2 remote. Leafdesk delegates explicit transfers to rclone. The examples below assume you have already configured a remote named `drive` and selected the intended vault.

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

For R2 use the name of your S3-compatible rclone remote and a bucket/prefix, such as `r2:my-private-bucket/Reading/Files`. Each command copies one direction, retains destination-only files and asks rclone to reject modifications to existing files. It can be retried after an interruption. This is manual desktop transfer. Background sync and iPhone conflict resolution are future features. Git LFS is an alternative if you want to maintain large-file hosting and change your vault’s ignore rules.

## Books for testing

The private Life Itself collection supplied 27 real EPUBs for compatibility testing. Two separate Project Gutenberg EPUB3 examples provide a short memoir and a long chaptered novel for repeatable public-format testing. The application repository contains its own small test EPUB. [Frederick Douglass](https://www.gutenberg.org/ebooks/23) · [Moby Dick](https://www.gutenberg.org/ebooks/2701)
