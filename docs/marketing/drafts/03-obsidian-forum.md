# Obsidian forum thread

Where: forum.obsidian.md, Share & showcase ▸ Workflows & Templates. One thread, and later updates go in the same thread (their rule).

Their rule for apps: "For free third-party apps, this post MUST explicitly explain how they integrate with Obsidian and not just be a call to an external website." So the post is a worked example, with the link last.

Before posting: read the category's pinned post for the current disclaimer wording and copy its form exactly. Needs two screenshots: a highlight and margin note in LeafDesk, and the same notes page open in Obsidian. Rufus must be able to answer replies that day.

---

**Title:** LeafDesk: read EPUB and PDF on a Mac, with margin notes saved as Markdown in your vault

**Disclaimer:** I made this. Free and open source (Apache 2.0). No account, nothing hosted. [How it is made, in Rufus's words.] Mac only (Apple silicon). Books without DRM only: a book bought in Apple's store brings its highlights across but won't open. No iPhone app. Early.

[Why, in Rufus's two sentences.] So I built a reader where there is nothing to export.

**How it works with Obsidian**

1. Keep your books in a folder inside your vault. (Or point LeafDesk at any folder; it reads books where they are.)
2. Open a book in LeafDesk, select a passage, and write in the margin.
3. Next to `walden.epub` there is now `walden.epub.notes.md`: a plain Markdown page with each quotation and your note under it. Each quotation ends with a block id, so you can link or embed a single highlight from another note.
4. Open the vault in Obsidian and the page is there. Edit it if you like; LeafDesk reads your changes.

Beside it sits a small `walden.epub.notes.jsonl`, which records where each passage is in the book. That is the only other file.

[screenshot: LeafDesk reading page with a highlight and margin note]

[screenshot: the same notes page open in Obsidian]

**If you read in Apple Books**

File ▸ Bring Apple Books Highlights Across copies your highlights and notes into the same Markdown pages. On my library that was 1,069 highlights in 45 books. Apple Books is only read, never changed, and you can run it again: it brings only what is new. So you can keep reading in Apple Books on your phone and bring the highlights across on the Mac. Books from Apple's store are protected, so they won't open in LeafDesk, but their highlights still come across.

**What it doesn't do**

- No iPhone app.
- No Windows or Linux for now.
- Few settings, on purpose. If you want every option, Readest is very good, and I wrote about it [here](https://leafdesk-rufuspollock.flowershow.me/whats-out-there).

Download and source: https://leafdesk-rufuspollock.flowershow.me. Problems and requests: [where to write].

What I'd most like to hear: what should the notes page look like to fit how you use your vault? The format is [described here](https://github.com/rufuspollock/leafdesk/blob/main/docs/notes-format.md), and it is not fixed.
