# User pains, wishes and table stakes across reading-library software (as of 2026-12-12)

Method and honesty note: about 28 tool calls (searches plus page fetches). Reddit and Hacker News item pages were mostly unreachable (Reddit blocked, one HN item 403, Apple Support pages redirected or 502), so several themes rest on forum threads, blogs and search-snippet paraphrase rather than a deep sample. Quotes below were read on the fetched page unless marked "(snippet)", meaning they came from a search-result excerpt and were not verified on the page. Thread counts are threads I actually found, not a census. Anything marked WEAK has fewer than two independent threads.

## 1. Apple Books: copy notice, export, hidden library

### Takeaway
Strongly supported: users find extracting text and highlights from Apple Books hard, and an ecosystem of scripts and plugins exists purely to get the data out. The overlap/nesting, offloading and opaque-container claims were not confirmed in threads I could read.

### Cited Findings
- Threads found: 7 (Apple Support x3, TidBITS, MacPowerUsers, Obsidian forum, Obsidian plugin listings).
- Copying text pastes a citation plus a copyright line. One user reports pasted text "appeared with a citation and a copyright protection note", reading "This material may be protected by copyright" — [TidBITS, aforkosh, Oct 2025](https://talk.tidbits.com/t/copying-from-apple-books/32111)
- Users in the same thread resort to screenshot-OCR (Quick Note, TextSniper, Text Lens) to get clean text — [TidBITS](https://talk.tidbits.com/t/copying-from-apple-books/32111)
- Apple Support bug thread: export of highlights by email stopped working as before on iOS 16; users complain of the "Excerpt From" boilerplate and a Bookstore link on each section (snippet paraphrase, page not fetched) — [Apple Support thread](https://discussions.apple.com/thread/254205334)
- Related Apple Support threads on bulk export (titles only, not read): ["How to export all notes and highlights from Apple Books in one time?"](https://discussions.apple.com/thread/254333444), ["Impossible to export notes and highlights from Apple Books?"](https://discussions.apple.com/thread/255117680)
- 2020: "There is no way to export a longer piece of text from Apple Books." — [MacPowerUsers, andreasl](https://talk.macpowerusers.com/t/exporting-text-from-apple-books/15337); another user suggested Readwise because "they now integrate with books" (PC1, same thread).
- Obsidian users recommend KLib: "KLib app is straight forward for getting annotations out." — [Obsidian forum, kaffedrikker, 2021](https://forum.obsidian.md/t/workflow-from-apple-books-to-obsidian-for-highlighted-passages/8557); a plugin user reports it "doesn't seem to be doing anything" (Dodobirddork, 2023, same thread), so the plugin route is fragile.
- Apple Books annotations live in SQLite files under the iBooksX container (annotation DB plus separate library DB); people write scripts against them — [GitHub gist](https://gist.github.com/eristoddle/5a8e7dd0597d09d00aa5de066788c303)
- At least five Obsidian plugins import Apple Books highlights (ibook, Apple Books Import Highlights, Apple Books Highlights, Apple Books Notes Sync with an "absync" CLI, Multiplatform Highlights Import) — [ibook](https://community.obsidian.md/plugins/ibook), [Import Highlights](https://community.obsidian.md/plugins/apple-books-import-highlights), [Notes Sync](https://community.obsidian.md/plugins/apple-books-notes-sync)
- PDF highlights in Apple Books are hard to find: an author wrote a plugin update because "Apple Books hides your PDF highlights" — [DEV post](https://dev.to/eristoddle/apple-books-hides-your-pdf-highlights-my-obsidian-plugin-now-digs-them-out-lio); a Readest launch commenter left Apple Books because "I can't view all my highlights in a pdf book" (snippet) — [r/macapps](https://reddit.birdcat.cafe/r/macapps/comments/1iyv958/introducing_readest_a_free_and_modern_ebook/)

### Inferences
- Highlight export as plain Markdown, per book, with no boilerplate, is a headline feature for anyone leaving Apple Books.
- Plugins break when Apple changes the database, so a reader that stores annotations in documented, open files is itself the fix.

### Gaps
- No thread found on overlapping/nested highlights, iCloud offloading or re-download, or the container-folder opacity (WEAK/unsupported here). Klib, Highlights Export and Shortcuts: only Klib confirmed in a thread.

## 2. Zotero

### Takeaway
Pain is concentrated on storage price, annotations-in-database and dated feel, but threads also show why people stay: free software, WebDAV and linked files as escape hatches, and a plugin ecosystem. Loyalty evidence is thin.

### Cited Findings
- Threads found: 6.
- Storage price: a user in Aug 2026 calls the official $60/year tier "prohibitively expensive" and says a 6 GB tier at about $20-30 would let students subscribe — [Zotero forum, Hj490759830](https://forums.zotero.org/discussion/133462/revise-zotero-s-storage-upgrade-pricing-or-introduce-student-discount-plans)
- Replies: "You can set up a WebDAV server" and "there is no obligation at all to use Zotero storage for files" (adamsmith, aborel, same thread). The pattern is: bring your own storage is accepted and expected.
- Tiers run from 300 MB free to $20/year for 2 GB up to $120/year unlimited (snippet) — [Zotero storage](https://www.zotero.org/storage)
- Zotero warns that putting the data directory in a cloud-synced folder is "extremely likely" to corrupt the database (snippet paraphrase); linked files are the sanctioned workaround — [Zotero sync docs](https://www.zotero.org/support/sync)
- Annotations: "annotations made with Zotero's built-in PDF editor are not saved in the PDF" — [Zotero forum, Gabriel_p, 2022](https://forums.zotero.org/discussion/comment/401950/). Zotero's explanation: database storage keeps sync fast and avoids file conflicts; a "Store Annotations in File" option was removed over data loss — [Zotero KB](https://www.zotero.org/support/kb/annotations_in_database)
- A ZotFile user lost annotations because ZotFile "doesn't know anything about Zotero annotations" (snippet) — [Zotero forum](https://forums.zotero.org/discussion/comment/358186/)
- Obsidian setup friction is shown by a long-running integration thread and a stream of third-party plugins — [Zotero forum](https://forums.zotero.org/discussion/83675/obsidian-and-zotero-possible-future-integration), [plugin thread](https://forums.zotero.org/discussion/132320/plugin-beta-obsidian-notepad-for-zotero-open-your-obsidian-lit-note-in-the-item-pane)
- Dated interface: one forum poster concedes using only Zotero "is not fancy nor charming because of the basic interface" but saves maintenance time (snippet) — [Zotero forum](https://forums.zotero.org/discussion/comment/493778)

### Inferences
- Researchers tolerate Zotero's looks because citations, browser capture and Word plugins have no substitute; a replacement must import Zotero data and keep citation export.

### Gaps
- Memory/heaviness, sync conflicts and hashed folders: no thread read; WEAK. Loyalty drivers are inferred, not quoted.

## 3. calibre

### Takeaway
One rich Hacker News thread (Jan 2024) captures it: powerful, indispensable, hard to use, and rigid about files.

### Cited Findings
- Threads found: 2 (HN, MobileRead search hits not opened).
- "Calibre is a very powerful and capable app, hindered by its unintuitive and clunky UI." — [HN, Cockbrand](https://news.ycombinator.com/item?id=38989604) (found via [Show HN thread](https://news.ycombinator.com/item?id=38988019))
- "Sometimes I feel that if Calibre just looked better people would realize how amazing it is." — [HN, asimpletune](https://news.ycombinator.com/item?id=38988420)
- Folder rigidity: "i can't store my files in my own organizational structure" — [HN, yoyopa](https://news.ycombinator.com/item?id=38995282); "the docs are quite clear that there is ONE way to store books" — [HN, phildenhoff](https://news.ycombinator.com/item?id=38991111)
- Scale and stability: "Calibre absolutely craters after 20,000+ ebooks." — [HN, smivan](https://news.ycombinator.com/item?id=38988512); "incredibly slow and unstable" — [para_parolu](https://news.ycombinator.com/item?id=38991365)
- Wishes: "If there was a solid competitor that was more open, more modern," — [HN, retrochameleon](https://news.ycombinator.com/item?id=39007527); share the library with other devices — [pokeymcsnatch](https://news.ycombinator.com/item?id=38992647); multiple libraries — [pathartl](https://news.ycombinator.com/item?id=38988391)

### Inferences
- A calibre-library importer (read, not own) is an obvious on-ramp; a files-first layout directly answers the folder complaint.

### Gaps
- MobileRead threads on folder structure surfaced in search but were not read.

## 4. Readwise

### Takeaway
WEAK on user voice: I found price figures and reviews, but no thread with real cancel stories or DIY replacement discussions.

### Cited Findings
- Threads/reviews found: 4 (all review blogs, no forum threads).
- Prices reported vary by source: full plan $9.99/month annual or $12.99 monthly, Lite $5.59 annual — [MakerStack review](https://makerstack.co/reviews/readwise-reader-review/) (snippet); another guide says $7.99 and $4.49 annual — [Activepieces](https://www.activepieces.com/blog/readwise-pricing-plans-and-costs-2026-guide). Sources conflict; verify on readwise.io.
- An App Store reviewer: at "$11 / month, the price is a bit steep" (snippet) — [App Store listing](https://apps.apple.com/app/id1476885528)
- Review habit: one guide says what you cannot export is the review habit itself — [DEV: Readwise alternatives](https://dev.to/fisher_shenfisher_1c32/best-readwise-reader-alternative-2026-6-apps-that-cost-less-and-do-more-30an)
- Cancellation: account settings, or email — [How to cancel](https://www.joinchargeback.com/cancels/how-to-cancel-readwise)

### Gaps
- No first-person cancel stories or "I stopped reviewing" threads found; Reddit inaccessible.

## 5. Sync

### Takeaway
Bring-your-own storage is widely accepted (WebDAV for Zotero, KOReader sync in Readest), and progress sync is expected. Deep failure stories not found.

### Cited Findings
- Threads found: 4.
- Zotero users are pointed to WebDAV instead of paying — [Zotero forum](https://forums.zotero.org/discussion/133462/revise-zotero-s-storage-upgrade-pricing-or-introduce-student-discount-plans)
- Readest reviewers want file sync as well as progress: "If a future update could enable syncing files as well as progress..." (snippet) — [App Store](https://apps.apple.com/us/app/id6738622779); Readest also offers KOReader progress sync (same listing).
- calibre users want to share the library across devices — [HN](https://news.ycombinator.com/item?id=38992647)
- Zotero cloud-folder corruption warning — [Zotero docs](https://www.zotero.org/support/sync)

### Gaps
- Appetite for S3, Syncthing, Git not evidenced in threads I read.

## 6. Ownership and lock-in

### Takeaway
Supported by news and shutdown notices; user-reaction quotes are thin.

### Cited Findings
- Threads/articles found: 5.
- Omnivore: shut down 15 Nov 2024 after joining ElevenLabs, two weeks to migrate — [MacRumors thread (not readable)](https://forums.macrumors.com/threads/omnivore-shutting-down.2441423), [heise](https://heise.de/-9998733), [DEV guide](https://dev.to/fisher_shenfisher_1c32/omnivore-alternative-2026-what-to-use-after-omnivore-shut-down-2n06); Wallabag is pitched as "insurance policy for future shutdowns" (same DEV guide).
- Pocket: shut down 8 July 2025, export-only until autumn, data deleted 12 Nov 2025 (page versions differ on dates) — [Mozilla](https://support.mozilla.org/en-US/kb/future-of-pocket)
- Kindle: USB "Download & Transfer" removed 26 Feb 2025; Good e-Reader calls it "a severe blow to users who wanted local backups" — [Good e-Reader](https://goodereader.com/blog/forum/topic/the-amazon-kindle-download-and-transfer-via-usb-is-discontinued); Gizmodo notes buyers hold a licence, not the book — [Gizmodo](https://gizmodo.com/you-should-download-your-kindle-e-books-now-before-its-too-late-2000568009); milder view: limited impact for Kindle-only users — [Cloudwards](https://www.cloudwards.net/news/amazon-removes-usb-download-transfer-kindle-books)
- Readest buyers cite open source as "a huge plus" (snippet) — [r/macapps](https://reddit.birdcat.cafe/r/macapps/comments/1iyv958/introducing_readest_a_free_and_modern_ebook/)

### Gaps
- Mendeley Desktop and Goodreads: not researched. No quoted user reactions to Omnivore or Pocket.

## 7. Design

### Takeaway
WEAK: little direct evidence on what people call beautiful.

### Cited Findings
- Threads found: 3.
- calibre: better looks would reveal how good it is — [HN](https://news.ycombinator.com/item?id=38988420)
- Readest praised for themes and fonts: "9 themes you can choose your own and add any fonts you like" (snippet); one reviewer misses Apple Books' soft "Quiet" night background — [App Store](https://apps.apple.com/us/app/id6738622779)
- Zotero's basic interface tolerated for function — [Zotero forum](https://forums.zotero.org/discussion/comment/493778)

### Gaps
- iA Writer, Things, Yomu, Readwise Reader design praise: no threads found.

## 8. One app versus many; customisation

### Takeaway
WEAK. Behaviour suggests many people stitch tools together (Zotero + Obsidian, Apple Books + Obsidian plugins), implying demand for open files between tools.

### Cited Findings
- Threads found: 3.
- Zotero and Obsidian paired through plugins — [Zotero forum](https://forums.zotero.org/discussion/83675/obsidian-and-zotero-possible-future-integration)
- Apple Books to Obsidian via plugins — [Obsidian forum](https://forum.obsidian.md/t/workflow-from-apple-books-to-obsidian-for-highlighted-passages/8557)
- calibre wished-for pluggability: the maintainer was "quite enthusiastically opposed to changing the DB layer or making it pluggable" — [HN, smivan](https://news.ycombinator.com/item?id=38988512)

### Gaps
- Library-first vs reader-first and AI customisation: no evidence found.

## 9. Table stakes (ranked by frequency in what I found; low confidence)

1. Highlight/annotation export in open formats (Apple Books x5, Zotero x3, Readwise x1)
2. Sync of progress and files across devices (Readest, calibre, Zotero)
3. Annotations visible in standard PDF files (Zotero, Readest commenter)
4. Typography/theme control (Readest)
5. Library scales and does not crash at tens of thousands of books (calibre)
6. Importers from incumbent tools (Omnivore to Wallabag; implied)

Not evidenced as day-one abandon reasons in my sample: dark mode, search, browser capture, citation export, metadata fetch.

## 10. Willingness to pay

### Cited Findings
- Threads found: 3.
- $60/year Zotero storage rejected by a student; $20-30 for 6 GB proposed — [Zotero forum](https://forums.zotero.org/discussion/133462/revise-zotero-s-storage-upgrade-pricing-or-introduce-student-discount-plans)
- Readwise about $11/month called "a bit steep" (snippet) — [App Store](https://apps.apple.com/app/id1476885528)
- Readest is free; a reviewer would give a sixth star for file sync (snippet) — [App Store](https://apps.apple.com/us/app/id6738622779)

### Gaps
- No one-time-purchase vs subscription preference evidence.

## Ten most useful threads
1. [HN: calibre Show HN](https://news.ycombinator.com/item?id=38988019) — richest critique of a powerful but clunky library, folder rigidity, scale.
2. [Zotero forum: annotations only visible in Zotero](https://forums.zotero.org/discussion/comment/401950/) — the annotations-in-database tension.
3. [Zotero KB: why annotations are in the database](https://www.zotero.org/support/kb/annotations_in_database) — the design trade-off to answer.
4. [Zotero forum: storage pricing](https://forums.zotero.org/discussion/133462/revise-zotero-s-storage-upgrade-pricing-or-introduce-student-discount-plans) — price rejection plus WebDAV escape.
5. [TidBITS: copying from Apple Books](https://talk.tidbits.com/t/copying-from-apple-books/32111) — the copyright-notice pain, current (Oct 2025).
6. [Obsidian forum: Apple Books workflows](https://forum.obsidian.md/t/workflow-from-apple-books-to-obsidian-for-highlighted-passages/8557) — export workarounds and their fragility.
7. [Apple Support: export broke on iOS 16](https://discussions.apple.com/thread/254205334) — long bug thread (not fully read).
8. [Zotero-Obsidian integration thread](https://forums.zotero.org/discussion/83675/obsidian-and-zotero-possible-future-integration) — one-app-vs-many evidence.
9. [Good e-Reader: Kindle USB removal](https://goodereader.com/blog/forum/topic/the-amazon-kindle-download-and-transfer-via-usb-is-discontinued) — local-backup lock-in reaction.
10. [r/macapps Readest launch](https://reddit.birdcat.cafe/r/macapps/comments/1iyv958/introducing_readest_a_free_and_modern_ebook/) — what Apple Books leavers want (snippet only; fetch blocked).
