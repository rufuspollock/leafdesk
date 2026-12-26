# Sharing your notes on a book

Status: agreed with Rufus on 24 December 2026 (brief and direction); first version under way.

Done when:

- From the reading page, one note becomes a link in one or two clicks, and the person who opens it sees the quote, the comment, the book, author and page, and a way to get the book. No account is needed to read it.
- A whole book's notes become a link in the same way, and either kind of link can be taken down from the app.
- A note copies nicely: pasted into Substack, email or chat it arrives as a formatted quote with its source, and a quote can be saved as a designed card with a small, removable LeafDesk mark.

Tracked with read-along (`leaf-6n7`), not in this epic: friends read a book along with your notes in it, on a site only invited people can open.

Planning: brief (signed off 2026-12-24) > options (Rufus chose 2026-12-24: host from the start, on Flowershow first, leafdesk.app later) > critique applied > tasks filed (Beads epic `leaf-eef`) > done 2026-12-24 (planning; the build is under way)

## Situation, complication, question

**Situation.** LeafDesk saves every highlight and margin note as a clean Markdown page beside the book (`book.epub.notes.md`, with a locator file; [notes-format.md](../notes-format.md)), in a private Git library. Rufus reads a lot, writes notes as he goes, publishes notes on some books by hand on his own sites, and quotes books in Substack posts.

**Complication.** Getting notes to another person today means finding the notes file, copying it, cleaning it up and adding title, author, page and a link by hand. The app has no share action at all. Each receiver wants something different: a line in a chat, a page to read, a quote in a post, or the book itself with your notes in it.

**Question.** What is the simplest way for a reader to turn one note, or all their notes on a book, into something another person can open straight away without LeafDesk, while nothing goes out unless the reader chose it?

**Criteria.** One or two clicks from the reading page; a link at once; no account for the receiver; nothing published without an explicit action; enough context with every quote; no new settings up front; reuses the notes files as they are.

## What Rufus decided (24 December 2026)

In his words, condensed:

- **Host from the beginning.** "Publish one note and I immediately get a URL that I can share", and the same for a book.
- **Flowershow first.** "It'd be cool to actually integrate it with Flowershow ... would solve us having to do too much hosting to begin with."
- **leafdesk.app later.** Hosted on leafdesk, something like `/@username`, "because it makes leafdesk a bit social and therefore creates people discovering leafdesk".
- **Privacy by kind.** A single note shared by link raises no concern: unlisted is enough. A whole book's text read along with your notes "should be private to just your friends".
- **No copyright caps.** "It's up to users. We're just enabling users to do it." This is a proof of concept.
- **Copy nicely.** Copying a note "in a really nice way would be super cool. I would use that for Substack, often."
- **Quote cards.** A designed card of a quote, or a quote with his comment, with "a little bit of LeafDesk branding", which can be turned off.
- **Build in chunks,** starting now. The research write-up could become a blog post on its own.

## What others do

Researched 24 December 2026 from vendor pages and forums; nothing tested hands-on. Full notes with sources: `sharing-notes-research.md` in the session notes folder, to be folded into the blog post (task 8).

| Tool | One quote | A whole book's notes | Receiver needs | Where it falls short |
| --- | --- | --- | --- | --- |
| Kindle | Image card, about 3 taps | Notebook emailed as PDF; Kindle notes on Goodreads, private until marked visible | Nothing for a card; Goodreads for notes | Publisher export limits (often 10–20%) cut highlights; Kindle books only |
| Apple Books | Text through the Share menu, US only, 200 words | No export | Nothing | Copy adds a copyright notice; no whole-book export |
| Readwise Reader | Image card | Public link with highlights and notes, off by default, revocable | Nothing | Not for uploaded EPUBs or PDFs, so not for your own books |
| Glasp | Public page per web source | Kindle imports private by default | Not checked | Web articles first; books are second-class |
| Hypothesis | Link per annotation, public by default | Group layers | Nothing for public; account for groups | Clunky for local files; no ebook app |
| Readest (closest) | Quote card with QR link to the passage; "copy with citation" off by default | Book share link that expires in 1–7 days; Markdown export | Web reader | No lasting page of one reader's notes |

The gap LeafDesk can fill: a lasting, account-free page of one reader's notes on a book they own as a file, made in a click and taken down in a click. Single quotes are well served elsewhere, so LeafDesk's quote card has to be beautiful to be worth having.

**Copyright, briefly.** Kindle and Apple cap exports by product rule, not by law. US fair use has no fixed percentage; UK law (CDPA s.30(1ZA)) allows quotation that is fair, no longer than needed, and acknowledged. Readwise and Glasp publish no per-book cap and rely on takedown. Rufus's call: no caps; the user decides. Two cheap habits keep us on the right side anyway: every shared quote carries its source, and the whole-book read-along is invite-only.

## How it works

One idea runs through every piece: **a share is a note, or a book's notes, rendered once with its source, and sent to one of several places.** The source line is the same everywhere: *Title*, Author, page or chapter, and a link to get the book (the DOI or publisher link if the record has one, otherwise Open Library by ISBN, otherwise a search on the title).

### From the reading page

- **One note.** The note's menu (and the selection menu on a highlight) gains **Copy with source** and **Share link**. Share link publishes and puts the link on the clipboard, with a small "Link copied · Open · Unshare" message. Two clicks.
- **A book's notes.** The Notes panel gains a **Share** button with the same two choices for the whole book, plus **Save card…** for a single note.
- **Unshare** sits where the share was made: the note's menu, or the Notes panel's Share button, shows "Shared · Unshare" once shared. Unshare removes the page; it cannot take back copies people already saw.
- **A share is a snapshot.** Editing a note after sharing it does not change the page. Clicking Share link again updates it. So nothing ever goes out without a click.
- Nothing is published until one of these is clicked. No setting needs to be set first: the first Share link sets up the site, as below.

### Copy with source

The clipboard gets two forms at once: rich HTML (a block quote, the comment as a paragraph, the source line in small type with its link), so Substack, Gmail and Google Docs show a formatted quote, and plain Markdown for chat, Obsidian and code editors. Book-wide copy gives the book's notes: a title line, the source once at the top, each quote with its page and comment, and no block ids or LeafDesk tags.

**What a book share contains.** The tagged notes and their comments only, in book order, never the free prose or headings you wrote between them on the notes page, which may be private. The message after sharing says how many notes went out.

### Quote cards

A PNG of the quote, or the quote and the comment, set in the reading page's own type, with title and author and a small LeafDesk mark in the corner. One look, chosen in design, not a gallery of layouts. Save card and Copy card; the mark is on by default and can be turned off. Cards are 1200×630 so the same image can later be the preview of a shared note's page, so a pasted link shows the quote in Messages, Slack, Bluesky and Substack. Until then, Flowershow's own preview (title, and the quote as description) does the job, so cards and links do not wait on each other.

### Hosting, first version: the reader's own Flowershow site

- **The site.** One shares site per reader, made on the first Share link: `leafdesk-<user>.flowershow.me` to start (the name is an open decision). First version: signed-in Flowershow only, on Rufus's premium account. Anonymous seven-day sites are parked, since a link that quietly expires is not what "share a link" promises.
- **Pages.** A note is `n/<id>.md` and a book is `b/<slug>.md`, where `<id>` is a short random string. Pages are Markdown with Flowershow's theme plus a small LeafDesk stylesheet, the source line, and a "Read with LeafDesk" footer link (part of the removable mark). Frontmatter `title` and `description` (the quote) give the link preview.
- **Unlisted, honestly.** A public Flowershow site serves a sitemap, and can serve RSS and `llms.txt`, which would list every page. So the site gets a `robots.txt` with `Disallow: /`, RSS and `llms.txt` off, and chunk 3 checks by hand whether the sitemap can be emptied. If it cannot, the app says "anyone with the link, or who looks hard, can find it", not "unguessable".
- **One list of what is shared, in the library.** `shares.jsonl` in the library folder, which Git already carries between Macs. One line per event, `{"shared":{"tag":…,"url":…,"at":…}}` or `{"unshared":{…}}`, newest wins, like the `removed` lines in [notes-format.md](../notes-format.md), so union merges cannot bring an unshared page back. The locator files are not touched.
- **Publishing.** The app rebuilds a local folder (`~/.leafdesk/shares/`) from that list and syncs it with `fl` (or Flowershow's API if simpler from Rust). Because `fl` makes the site match the folder and deletes anything else, the app refuses to sync if the folder would hold fewer pages than the list says without an Unshare. It calls `fl` by absolute path (a Mac app does not see the shell's `PATH`), checks `fl whoami` first and offers sign-in if needed, shows a spinner while it publishes, and copies the link only once the page is up, so a pasted link never 404s. Time it: if it is slow, say so.
- **Unshare.** An `unshared` line, then the page is removed and the site synced.

### Spike findings, 25 December 2026 (chunk 3)

Checked before any publish, then confirmed by a test publish (with Rufus's yes) of the repo's made-up test book to a throwaway site `leafdesk-share-test`, deleted afterwards.

- **Calling `fl` from the app.** A Mac app started from the Dock has a short `PATH`, so the app looks for `fl` on `PATH` and then in `/usr/local/bin`, `/opt/homebrew/bin`, `~/.local/bin` and `~/go/bin`, and runs it by that absolute path. On Rufus's Mac it is `/usr/local/bin/fl`, version 2.9.0. `fl --json` prints the site's `url` and implies `--yes`, so the app needs no prompts.
- **Sign-in check.** `fl whoami` prints `Logged in as: <user>` and exits 0, or exits 1 when signed out. The app checks it before every publish and says "run fl login in Terminal" if not signed in; there is no in-app sign-in yet.
- **Site name.** `leafdesk` is already the name of leafdesk.app, so the shares site cannot be `leafdesk-<user>`. The code uses `leafdesk-notes`, giving `leafdesk-notes-rufuspollock.flowershow.me`. On a first publish `fl` refuses a name that already exists, so the app can never overwrite another site.
- **Unlisted.** A `robots.txt` at the folder root replaces Flowershow's default, so the site serves `Disallow: /`. RSS and `llms.txt` are off unless turned on; the site's `config.json` sets both to false anyway. Flowershow always serves `sitemap.xml` and has no setting to empty it, so page addresses are listed there. The honest wording is "anyone with the link, or who looks hard, can find it". A password-protected site would hide the sitemap but then needs a password to read, which is not what a share link is for.
- **Link previews.** Front matter `title` and `description` set the preview; the page uses the quote as the description.
- **No publishing API.** Flowershow documents only `fl` (and its MCP connector), so the app uses `fl`.
- **The list and the folder.** `shares.jsonl` lines carry the page text as published, so the site folder (`~/.leafdesk/shares/<site>/`) is rebuilt from the list alone on any Mac. The folder remembers which pages it last sent; a rebuild that would drop one without an `unshared` line is refused.
- **Timing.** From the click to a live page: one note 11.9s, the book's notes 11.6–14.4s (that includes LeafDesk's own wait until the page answers). Unshare took 5.7–10s; the page then returns 404. So the app shows "Publishing…" for about 12 seconds, then copies the link.
- **No path from one page to the others.** Flowershow's sidebar listed every shared page by default, so anyone with one link could browse the rest. The site's `config.json` now turns off the sidebar, search, breadcrumbs and contents, and hides `/n` and `/b`; the live test page then linked only to itself, the book and leafdesk.app. The sitemap still lists all pages (above).
- **In the app, 26 December.** On a second throwaway site, `leafdesk-share-test2`, deleted afterwards: Share link in a note's menu showed "Publishing…", then "Link copied · Open · Unshare", with the link on the clipboard and the page live. The menu then offered Copy link and Unshare, and Unshare took the page down. The Notes panel did the same for the book's notes ("Link to 2 notes copied"). Share and Unshare also have offline tests that use a stand-in `fl` (fresh library, update, Unshare, failed publish, signed out, a second Mac).
- **Link previews.** Confirmed: the page's title and quote become `og:title` and `og:description`, and Flowershow makes a preview image. Free sites show a small "Built with Flowershow" badge; a premium site hides it.

### Read along, privately

The whole book's text with your notes in place, for friends: the book converted to Markdown (an export LeafDesk already has for EPUB), one page per chapter, your notes as side notes, on a separate Flowershow site that only invited friends can open (Flowershow's private sites, where invited people sign in and anyone can be removed; a shared password is the fallback). Flowershow's annotations let friends with the link comment back, which the app can later pull in as their notes beside yours. This is the first concrete step for read-along, `leaf-6n7`, and is planned there.

### Later: leafdesk.app

Shares move to, or are mirrored at, `leafdesk.app/@user/n/<id>`, with a reader's public profile of what they chose to share. That needs accounts and hosting of our own, so it waits until the Flowershow version has shown what people share. The page format is kept the same so the move is a change of address.

## Options considered

| Option | For | Against | Decision |
| --- | --- | --- | --- |
| Copy only, no hosting | Cheapest, private by construction | No link to send | Kept as a feature, not the whole answer |
| Secret GitHub gist | Free, has an API, deletable | Ugly page, needs a GitHub account, no preview card | Dropped |
| Page in the library repo (GitHub Pages) | Uses what exists | The library repo is private; Pages needs a public repo or a paid plan; slow to appear | Dropped |
| Flowershow site per reader | Rufus controls it; link at once; themes, password, annotations, anonymous publish | Each reader needs Flowershow, or gets a seven-day anonymous site | **First version** |
| leafdesk.app hosting | Social, helps people find LeafDesk | Accounts, servers, moderation | **Later** |
| Notes into a friend's LeafDesk | Richest read-along | Friend needs LeafDesk | In `leaf-6n7`, after the invite-only site |

## The iPhone app

The iPhone plan ([docs/research/iphone-app.md](../research/iphone-app.md)) reuses the desktop's reading page and Rust engine, so copy, cards and links come with it; the phone hands off to the iOS share sheet and calls Flowershow's API instead of `fl`.

## The first version, in chunks

Each chunk is a Beads task under the sharing epic `leaf-eef`, in this order. Chunks 1, 5 and 8 can start at once; 2 and 3 need 1; 4 needs 3.

1. **Render a share** (`leaf-eef.1`). A note, or a book's notes, as Markdown and HTML with the source line and the get-the-book link. Engine only, with tests; a CLI command `leafdesk share <book> [--note <tag>]` prints it.
2. **Copy with source** (`leaf-eef.2`). Note menu and Notes panel actions that put rich HTML and Markdown on the clipboard. Check by pasting into Substack, Gmail and Obsidian.
3. **Share a note as a link, on Flowershow** (`leaf-eef.3`). `shares.jsonl` in the library, site set-up on first use (signed in), page per note, robots and sitemap check, link copied once the page is up, Unshare. Test with a public-domain book only, on a test site, and ask Rufus before the first publish of his own notes.
4. **Share a book's notes as a link** (`leaf-eef.4`). The same for the whole book, from the Notes panel.
5. **Quote cards** (`leaf-eef.5`). Design the card at 1200×630 (mockups to Rufus first), then render it to PNG from the reading page: Save card and Copy card. LeafDesk mark on by default, can be turned off. Using it as the preview image of shared pages comes after chunk 3.
6. **Read along on an invite-only site** (`leaf-6n7.1`). Under `leaf-6n7`: the book as chapters with notes beside them, on an invite-only Flowershow site; friends' annotations later.
7. **leafdesk.app hosting and profiles** (`leaf-eef.6`). Later; waits on 3 and 4 being used.
8. **Blog post: how reading apps let you share notes** (`leaf-eef.7`). From the research above, as a draft in `docs/marketing/drafts/`. Publishing it needs Rufus's yes.

## Open decisions

- **The shares site's name and address.** Decided 26 December 2026: keep `leafdesk-notes`, so links read `leafdesk-notes-<user>.flowershow.me`. An own domain can come later.
- **Readers without Flowershow.** The first version needs a Flowershow sign-in. Later: a seven-day anonymous site, or leafdesk.app hosting. Proposed: wait for leafdesk.app.
- **What a book share includes.** Every tagged note, or only those with comments. Proposed: every tagged note, in book order, without the free prose of the notes page.
- **Private notes.** Whether a note can be marked never to share. Proposed: not yet; a share is always a deliberate click on that note or book.
- **When to start leafdesk.app.** After the Flowershow version has been used for a while.

## Ideas offered (parked)

- A QR code on the card linking to the shared page (Readest does this).
- Share to Bluesky or Substack Notes directly.
- A public profile page of everything a reader has shared.
- Syncing friends' Flowershow annotations back as notes beside yours.
