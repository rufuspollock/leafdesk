# Draft posts

Drafts for the [marketing strategy](../strategy.md). **None of these has been posted unless its row says so, and none may be without Rufus's yes.** Each is written in his voice for him to change: if a line does not sound like him, it should go.

Links use the site's address, `https://leafdesk.app`. Words in [square brackets] are for Rufus to fill in or confirm.

| # | Draft | For | When | Status |
|---|---|---|---|---|
| 1 | [Note to readers](01-note-to-readers.md) | Eight to ten people Rufus knows | Stage 1 | Draft |
| 2 | [Replies and essay posts](02-replies-and-essay-posts.md) | Three existing threads; Rufus's own accounts | Stage 1 | Notes and draft |
| 3 | [Obsidian forum thread](03-obsidian-forum.md) | Obsidian forum, Workflows & Templates | Stage 2 | Draft |
| 4 | [Show HN outline](04-show-hn.md) | Hacker News (optional) | Stage 2, a week after the forum | Outline only: Hacker News asks for the maker's own words |
| 5 | [MobileRead and Reddit](05-mobileread-and-reddit.md) | MobileRead; r/macapps and r/ObsidianMD threads (optional) | Stage 2 | Draft; Reddit rules unchecked |
| 6 | [Listings](06-listings.md) | awesome-gpui, the two Mac lists, Local-First News | Stages 1 and 2 | Draft |
| 7 | [Note to an editor](07-notes-to-editors.md) | This Week in Obsidian | Stage 2 | Draft |
| 8 | [Sharing notes: what reading apps do](../../../site/blog/sharing-notes.md) | Blog post on leafdesk.app (not Substack) | 24 December 2026 | Published on the site at Rufus's request |

## Two things only Rufus can write

Both go in every post, so they are worth an hour before anything else.

**Why it exists**, in two sentences, the same everywhere. The facts to draw on: he wanted to leave Zotero (heavy, his notes in its database,  a year for storage), and he reads books in Apple Books and could never get his highlights out. He wanted notes that are files next to the book.

**How it is made.** People will ask whether it is "vibe-coded", and it decides whether they download. The facts: it is written in Rust, with AI coding agents doing most of the typing; he directs every decision and uses it every day; it has a test suite; and the notes are plain files that do not need the app. Say it before anyone asks.

## The limits, in the same words every time

> Mac only (Apple silicon). Books without DRM only: a book bought in Apple's store brings its highlights across but won't open. No iPhone app. Early.

## Answers to keep to hand

- **Why not Readest?** Readest is good and does far more. I wanted far fewer choices on the screen, and notes that are files beside the book from the start. I wrote up what I found when I tried it: https://leafdesk.app/blog/whats-out-there
- **I read on my phone.** Then keep reading in Apple Books on the phone. On the Mac, LeafDesk brings those highlights across into Markdown, and you can run it again whenever you like: it only brings what is new. There is no iPhone app yet.
- **My books are from Apple's store.** They are protected, so LeafDesk can't open them. Their highlights still come across as a Markdown page.
- **Why not one of the Apple Books plugins for Obsidian?** If one works for you, keep it. They copy highlights after the fact; here the notes are written as files while you read, in the margin, and you can edit them.
- **Windows or Linux?** Not for now. The code is portable, but only the Mac is tested.
- **Where do I send problems?** [GitHub issues, and an address Rufus chooses.]
