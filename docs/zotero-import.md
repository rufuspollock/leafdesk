# Importing from Zotero

`leafdesk zotero-import` brings a Zotero library into a Leafdesk library folder in one go. It reads a copy of Zotero's database and never writes to the Zotero folder, so Zotero can be open while it runs. It is safe to run again: what is already there is left alone, including your edits. A later run adds only what is new in Zotero (a file that has since downloaded, a new note or highlight, appended below your own text) and does not bring back a margin note you deleted. It knows what it has already brought in from `zotero-import.json` in the library folder; keep that file.

```bash
leafdesk zotero-import --dry-run
```

```bash
leafdesk zotero-import --also-in ~/Books
```

With no folder named it reads `~/Zotero` and writes to your library folder (`leafdesk vault` shows it). `--to FOLDER` writes somewhere else. `--dry-run` only counts.

## Files Zotero has not downloaded

Zotero often keeps files on its server and downloads one only when you open it. The import copies what is on this machine and, with `--fetch-missing`, fetches the rest straight from Zotero's servers, so you never have to make Zotero download them. `--dry-run` says how many that is.

Fetching needs a Zotero API key, which only you can create: at <https://www.zotero.org/settings/keys> make a new key with read-only access to your library and to all groups, and save it as `ZOTERO_API_KEY` in your secrets. The key is sent to Zotero and nowhere else. Each file is checked against the hash Zotero holds for it.

## Without filling the disk

If the library has its own storage set up ([how](library-and-sync.md)), add `--offload`: each file is sent to your bucket as soon as it is imported and the local copy is removed, so a large library never needs to fit on this Mac. A book comes back when you open it.

```bash
dotenvx run --quiet --strict -f ~/src/rufuspollock/secrets/.env -- leafdesk zotero-import --fetch-missing --offload
```

## What ends up where

- **One Markdown record per work** in `Sources/`, with title, authors, year, publication, DOI, ISBN, link, tags and collections in the front matter, every other Zotero field under `zotero:`, and the abstract and Zotero notes in the body.
- **Files** in `Files/`. A file that already exists in a folder named with `--also-in`, or that Zotero only linked to, is linked in place instead of copied. Files held in Zotero's own storage are always copied, so nothing depends on Zotero afterwards.
- **A work with two book files** (say an EPUB and a PDF) gets a second record for the second file, so each has its own margin notes.
- **Highlights and comments** become margin notes you can edit, wherever the highlighted passage can be found in the file. Those that cannot be placed are quoted under "Highlights from Zotero" in the record.
- **Collections** become pages in `Collections/` that link to their works, and each record lists the collections it is in.
- **Margin notes for a linked file** are saved beside the original file, like any book read in place; for a copied file they sit beside its record in `Sources/`.
- **Skipped**: images pasted into Zotero notes, saved web-page snapshots (the link is kept), the trash, tags Zotero added automatically (`--auto-tags` keeps them), and empty notes.

The command ends with a table of Zotero's counts beside Leafdesk's and fails if items, files, collections or annotations differ.

## Other options

- `--library NAME` imports only that Zotero library; repeat it for several. The default is all of them, personal and group.
- `--attachment-base FOLDER` is Zotero's "linked attachment base directory", if you use one.
- A BibTeX export (with "Export Files" ticked) or a CSL JSON export can be given in place of the Zotero folder. An export has no collections or reader annotations, so use the Zotero folder when you can.
