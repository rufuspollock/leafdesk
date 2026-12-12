# PDF readers/annotators and read-later/highlight services (checked 2026-12-12)

Coverage note: research was capped at about 25 tool calls. Verified entries are below; tools in the "Not covered" lists in each Gaps section are unverified and have no facts here. All prices are as shown on the cited page on 2026-12-12 unless stated; non-USD prices are flagged.

## Where do PDF tools keep annotations (open/portable vs locked in)?

### Takeaway
Highlights writes standard PDF annotations into the file (portable). Skim keeps notes in macOS extended attributes by default (fragile, lost on email/archive/some importers) with explicit export routes to embedded PDF annotations or a `.skim` sidecar. Sioyek's storage was not verifiable from its README.

### Cited Findings
- Highlights (iPhone/iPad/Mac): "standard PDF annotations embedded in the file", so PDFs stay usable in other apps; free to use, but Highlights Pro (14-day trial in app) is required to export notes; export formats include Markdown, TextBundle, HTML, WebArchive, PDF; closed-source status not stated on the page — [highlightsapp.net](https://highlightsapp.net)
- Highlights screenshot paths on the home page (relative, prefix with https://highlightsapp.net): `/img/highlights-mac-cutoff-750.png` — [highlightsapp.net](https://highlightsapp.net)
- Skim: PDF reader/note-taker for macOS aimed at scientific papers; page shows version 1.7.20 (requires macOS 10.13+), no release date shown; license not stated on the page — [skim-app.sourceforge.io](https://skim-app.sourceforge.io/)
- Skim stores notes and highlights in the file's extended attributes, outside the PDF data; these can be lost when archiving or emailing — [Skim manual: emailing loses notes](https://skim-app.sourceforge.io/manual/SkimHelp_37.html)
- Skim escape hatches: export notes to a separate `.skim` file (re-load with Read Notes; matching filenames auto-offer), PDF bundle, or "PDF With Embedded Notes" so Preview/Acrobat show them (embedded copy is no longer editable as Skim notes); `skimnotes` CLI reads/writes the attributes — [Skim manual: separate file](https://skim-app.sourceforge.io/manual/SkimHelp_39.html), [Skim wiki FAQ](https://sourceforge.net/p/skim-app/wiki/FAQ), [SkimNotes tool](https://sourceforge.net/p/skim-app/wiki/SkimNotes_Tool)
- Skim notes and Zotero: Zotero's import was reported to strip Mac extended attributes and erase Skim notes; ZotFile extracts Skim highlighted text but not notes — [Zotero forum](https://forums.zotero.org/discussion/comment/208168), [Zotero forum](https://forums.zotero.org/discussion/comment/413026)
- Sioyek: "a PDF viewer with a focus on textbooks and research papers"; GPL-3.0; Windows/macOS/Linux; highlight styles and search among highlights; README does not say where highlight data is saved — [github.com/ahrm/sioyek](https://github.com/ahrm/sioyek)
- PDF Expert: Yearly EUR 84.99 (iPhone/iPad/Mac), Lifetime EUR 149.99 (Mac only), 30-day money-back; prices shown in EUR not USD; annotation storage not stated — [pdfexpert.com/pricing](https://pdfexpert.com/pricing)
- MarginNote (v5): iPhone/iPad (iOS 17+), Mac (macOS 14+, App Store or DMG), read-only browser viewer for `.marginpkg` learning sets; syncs via iCloud; USD price not on the page — [marginnote.com](https://www.marginnote.com/)
- Apple Books does not create real PDF-spec highlights on PDFs, so they cannot be imported to Readwise — [Readwise help](https://help.readwise.io/article/119-what-do-i-do-if-my-apple-books-highlights-arent-syncing-on-desktop)

### Inferences
- Only Highlights (and Skim via explicit export) give portable standard PDF annotations; for Leafdesk, reading standard PDF annotation dictionaries plus importing `.skim`/Skim extended attributes would cover the Mac-researcher base.
- Extended-attribute storage is a known data-loss trap that a files-first library should warn about.

### Gaps
- Not covered / unverified: Apple Preview, LiquidText, GoodNotes/Notability, PDF.js viewers, Zathura, Okular, Xodo, Drawboard, Acrobat Reader, Flexcil, open-source newcomers; LiquidText pricing page returned 404. Latest release dates for Skim, Sioyek, Highlights not retrievable from the pages fetched.
- Highlights' open/closed source and Markdown export quality (templates, per-highlight page links) not verified beyond the home page; Zotero and Obsidian-plugin extraction not researched.

## Readwise and Readwise Reader: pricing, review, Apple Books, export

### Takeaway
Readwise charges $9.99/mo (annual) for the full bundle with a 30-day trial; prices rose for new subscribers in Feb 2024 (first change since 2018) with older subscribers kept. No hard evidence found on how many users abandon Daily Review; scattered user reviews say some use it daily.

### Cited Findings
- Current plans (annual billing, USD): Full Readwise $9.99/mo (Reader + Highlights + Books Plus); Highlights only $7.99/mo; Reader only $7.99/mo; Highlights Lite $5.59/mo (no tags, notes or exports); monthly-billing prices not on the page; 50% student discount; 30-day free trial — [readwise.io/pricing](https://readwise.io/pricing) (checked 2026-12-12)
- Monthly billing reported as $12.99 for Full (secondary source) — [activepieces guide](https://www.activepieces.com/blog/readwise-pricing-plans-and-costs-2026-guide.md)
- Price history: new prices from 2024-02-18 ($9.99 annual / $12.99 monthly for new subscribers), first change since Readwise started charging in 2018; existing subscribers kept old prices (per search summary of Readwise's announcement; primary page not opened) — [Readwise FAQ (search listing)](https://docs.readwise.io/readwise/docs/faqs/account-and-pricing)
- Apple Books import on Mac: download the Readwise Mac tool (Big Sur+), it syncs Books highlights and notes; on iPhone/iPad, email highlights from Books; PDF highlights in Apple Books do not import — [Readwise docs](https://docs.readwise.io/readwise/docs/importing-highlights/apple-books), [help](https://help.readwise.io/article/119-what-do-i-do-if-my-apple-books-highlights-arent-syncing-on-desktop)
- Readwise rebuilt its mobile apps in Aug 2026, including a "smoother Daily Review" — [Readwise update Aug 2026](https://readwise.io/reader/update-aug2026)
- User sentiment on Daily Review: one App Store reviewer says they force themselves through it; another uses the app daily; one reviewer says they use it less than they should — [App Store](https://apps.apple.com/dk/app/readwise/id1476885528), [Toolfinder](https://toolfinder.co/tools/readwise/reviews)

### Inferences
- $9.99/mo (about $120/yr) is the benchmark price to beat for a local-first alternative; a "highlights-only, export-capable" tier at $7.99 shows even Readwise unbundles.

### Gaps
- No Reddit/HN threads on price complaints or Daily Review abandonment were retrieved; export formats (Markdown/Obsidian/Notion/CSV), full price history before 2024, and DIY/AI alternatives were not researched.

## Omnivore and Pocket shutdowns, and lessons

### Takeaway
Omnivore closed on a very short timeline after the team joined ElevenLabs (Nov 2024); Pocket closed 2025-07-08 with export open until 2025-11-12, after which data was queued for deletion. Both show hosted read-later data can vanish; open-source/self-host options (wallabag, Karakeep) are the stated destinations.

### Cited Findings
- Omnivore: closure date given as November 11 (author post) because it was acquired by ElevenLabs; another source says the hosted service shut on November 15, 2024 — conflict between sources — [Seth Larson](https://buttondown.com/sethmlarson/archive/omnivore-is-shutting-down-soon-migrate-data-and), [DEV summary](https://dev.to/fisher_shenfisher_1c32/omnivore-alternative-2026-what-to-use-after-omnivore-shut-down-2n06)
- Omnivore users pointed to wallabag (imports Omnivore and Pocket), Readwise Reader, Matter, Instapaper — [wallabag migrate guide](https://wallabag.org/migrate-from-omnivore/), [macrumors thread](https://forums.macrumors.com/threads/omnivore-shutting-down.2441423), [Obsidian forum thread](https://forum.obsidian.md/t/how-are-you-guys-dealing-with-the-death-of-omnivore/90959)
- Pocket: unavailable from 2025-07-08, export page kept to 2025-11-12 (earlier stated 2025-10-08), API disabled and data queued for deletion on 2025-11-12; export included list, archive, favourites, notes and highlights as CSV without article text — [Mozilla support](https://support.mozilla.org/en-US/kb/future-of-pocket), [export guide](https://support.mozilla.org/sk/kb/exporting-your-pocket-list)
- Karakeep (formerly Hoarder): self-hostable bookmark/note/image/PDF saver with highlights and AI tagging, AGPL-3.0, 31.2k GitHub stars; hosted option available — [github.com/karakeep-app/karakeep](https://github.com/karakeep-app/karakeep); screenshot: https://github.com/karakeep-app/karakeep/raw/main/screenshots/homepage.png
- wallabag: free open-source self-hostable; hosted wallabag.it with 14-day trial (price not on page); latest listed 2.6.19 (2.7.0-alpha.2 in test) — [wallabag.org](https://wallabag.org/)

### Inferences
- The lesson users act on (supported by the migration paths above, not by an explicit quote I could verify) is to prefer exportable, self-hostable storage; the Obsidian forum thread has more replies that I could not read.

### Gaps
- Specific HN/Reddit threads on lessons about data ownership not retrieved; Omnivore's own shutdown notice not fetched; Pocket's stated reason not fetched (Mozilla page failed on first fetch).

## Other read-later pricing and highlights services

### Cited Findings
- Instapaper Premium: $5.99/mo or $59.99/yr; full-text search, PDF reader, unlimited notes, Kindle integration; export not mentioned — [instapaper.com/premium](https://www.instapaper.com/premium)
- Matter: sources conflict; App Store lists Premium $79.99/yr and $7.99/mo with a $59.99 annual Pro tier; another review says $60/yr — [App Store](https://apps.apple.com/US/app/id1501592184), [readless](https://www.readless.app/blog/matter-app-pricing-2026); iPhone-focused, Obsidian export on Premium (secondary source) — [toolchase](https://toolchase.com/tool/matter-app/)
- Raindrop: Free plan has unlimited highlights plus import/export; Pro adds annotations; Pro price not shown on the page — [raindrop.io/pro/buy](https://raindrop.io/pro/buy)

### Gaps
- Hypothesis (web.hypothes.is redirect not fetched), Glasp, Snipd, Anki/Mochi/RemNote, and Zotero highlight extraction not researched.

## Pricing table (checked 2026-12-12)

| Tool | Price | Source |
|---|---|---|
| Readwise Full | $9.99/mo annual ($12.99 monthly per secondary source) | readwise.io/pricing |
| Readwise Highlights / Reader only | $7.99/mo annual each | readwise.io/pricing |
| Readwise Lite | $5.59/mo annual | readwise.io/pricing |
| Instapaper Premium | $5.99/mo or $59.99/yr | instapaper.com/premium |
| Matter Premium | $79.99/yr or $7.99/mo (App Store; conflicting reports) | apps.apple.com |
| PDF Expert | EUR 84.99/yr; EUR 149.99 lifetime (Mac) | pdfexpert.com/pricing |
| Highlights | Free; Pro required to export (price unverified) | highlightsapp.net |
| Skim, Sioyek, Karakeep, wallabag (self-host) | Free / open source (Skim licence unverified) | project pages above |
| MarginNote, Raindrop Pro, wallabag.it, Hypothesis, Glasp, others | Unverified |  |
