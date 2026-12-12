# Files-first and local-first neighbours of Leafdesk (checked 2026-12-12)

Method note: stars, push dates and releases come from the GitHub API on 2026-12-12 (URL pattern `https://api.github.com/repos/OWNER/REPO`). Obsidian download counts come from [community-plugin-stats.json](https://raw.githubusercontent.com/obsidianmd/obsidian-releases/master/community-plugin-stats.json). Web-search summaries were only partly verified against primary pages; anything marked (unverified) was not confirmed on a primary page. Research budget was about 15 tool calls, so coverage of sections 2 and 4 is thinner than of section 1.

## 1. Obsidian and its reading/reference plugins

### Takeaway
Obsidian's reading stack is a pile of plugins that sit on top of Zotero's database. PDF++ is the strongest "notes beside the file" design, but it covers PDF only, stores no annotations in a library record, and has had no release since August 2025. Nothing in the Obsidian world indexes books in place and treats a Markdown record as the library.

### Cited Findings
- Zotero Integration (mgmeyers): original repo now redirects to `community-archive/obsidian-zotero-integration` (1,797 stars, last push 2026-03-06). The latest release under mgmeyers was 3.2.1 on 2024-08-11. The community-archive README says docs are "currently incomplete" and asks for help; no archived banner and no stated reason for the move. — [GitHub API](https://api.github.com/repos/community-archive/obsidian-zotero-integration), [releases](https://api.github.com/repos/mgmeyers/obsidian-zotero-integration/releases/latest), [repo](https://github.com/community-archive/obsidian-zotero-integration). Download count not found under the id I tried (unverified). The related "Zotero Desktop Connector" plugin shows 652,985 downloads in the stats file.
- Zotero Integration breakage: a forum thread from early 2026 reports it failing on references added after 2026-01-23, around the Zotero 8 release; resolution not stated in the summary I saw. — [forum thread](https://forum.obsidian.md/t/zotero-integration-and-citations/113012) (secondary summary via search; unverified in detail).
- Citations plugin: 247,508 downloads. The 2022 comparison thread lists its limits: no area (image) highlights, highlight links do not point back to Zotero, nothing imported when the Better CSL JSON export is used. BibNotes does not update annotations edited in Zotero (you must delete and re-import). Zotero Integration also lacks area highlights (as of Oct 2022). — [Obsidian forum comparison](https://forum.obsidian.md/t/obsidian-zotero-integration-plugin-comparison/44274/2), [stats](https://raw.githubusercontent.com/obsidianmd/obsidian-releases/master/community-plugin-stats.json). I did not find the Citations repo's current activity (the repo path I tried returned 404).
- ZotLit (aidenlx): 1,116 stars, 93,618 downloads, last push 2026-12-06, release 2.2.4 on 2026-11-15; actively maintained. Gives a live-updating annotation side panel and reads Zotero's database. Needs Zotero running. — [GitHub API](https://api.github.com/repos/aidenlx/zotlit), [release](https://api.github.com/repos/PKM-er/obsidian-zotlit/releases/latest).
- Zotero-side tools: Better Notes 8,526 stars (pushed 2026-12-09) and Better BibTeX 7,364 stars (pushed 2026-12-11) are both active. Better Notes syncs Zotero notes to Markdown files. — [Better Notes](https://api.github.com/repos/windingwind/zotero-better-notes), [Better BibTeX](https://api.github.com/repos/retorquere/zotero-better-bibtex), [Better Notes forum post](https://forums.zotero.org/discussion/96945/better-notes-for-zotero-a-knowledge-based-note-manager-in-zotero).
- Newer Zotero-to-Markdown bridges (2025-26, small): Local Zotero Mirror (Obsidian plugin plus Zotero plugin, syncs collections, metadata and native notes to Markdown), ZotPush MD (exports selected items to Markdown with YAML), Mktero (reflows PDFs into Markdown, open source), Zotero Annotations (sidebar showing PDF annotations for the paper under the cursor; needs desktop Zotero running, so mobile only sees copies saved in notes). — [Local Zotero Mirror](https://community.obsidian.md/plugins/local-zotero-mirror), [ZotPush MD](https://forums.zotero.org/discussion/133867/zotpush-md-export-selected-zotero-items-to-markdown), [Mktero](https://mktero.com/), [Zotero Annotations](https://community.obsidian.md/plugins/zotero-annotations).
- PDF++ (RyotaUshio): 2,568 stars, 924,030 downloads, last push and last release (0.40.31) on 2025-08-30, so no release in about 15 months. The author warns it relies on private Obsidian APIs and may break on Obsidian updates. — [GitHub API](https://api.github.com/repos/RyotaUshio/obsidian-pdf-plus), [releases](https://api.github.com/repos/RyotaUshio/obsidian-pdf-plus/releases/latest), [docs](https://ryotaushio.github.io/obsidian-pdf-plus/backlink-highlighting-basics.html), [community listing](https://community.obsidian.md/plugins/pdf-plus).
- How PDF++ stores highlights: it does not store them in a database or necessarily in the PDF. A highlight is a wikilink in a note using Obsidian's native deep link, e.g. `[[Lorem Ipsum.pdf#page=1&selection=4,0,4,11|Lorem Ipsum, page 1]]` (page plus text-selection indices). PDF++ draws highlights in the viewer by finding backlinks to the PDF. Native links are one-directional; PDF++ adds the reverse view and hover. Native deep linking dates from Obsidian 1.3.6. Whether the PDF file is modified is not stated on that page (the plugin can also write annotations into the PDF, unverified). — [PDF++ docs](https://ryotaushio.github.io/obsidian-pdf-plus/backlink-highlighting-basics.html).
- Obsidian built-in PDF viewer: view and deep link only; users have asked for core annotation for years. — [forum request thread](https://forum.obsidian.md/t/highlighting-annotation-of-pdfs-as-a-core-feature-of-obsidian-annotate/31015/95).
- Annotator (elias-sundqvist): 1,788 stars, pushed 2026-12-07; annotates PDF/EPUB/web via Hypothesis-style annotations stored in Markdown. — [GitHub API](https://api.github.com/repos/elias-sundqvist/obsidian-annotator) (storage detail unverified).
- EPUB reader plugins are a crowded long tail of small plugins (EPUB Reader and Highlighter keeps highlights in one `.json` per book and exports Markdown; omni book reader exports Markdown per book with CFI links; book note keeps highlights in sidecar files). — [EPUB Reader and Highlighter](https://www.obsidianstats.com/plugins/epub-reader-highlighter), [omni book reader](https://community.obsidian.md/plugins/omni-book-reader), [book note](https://community.obsidian.md/plugins/book-note). Install counts not collected (unverified).
- Importer plugins for reading devices: KOReader Highlights plugin warns that sync deletes and recreates the note, so Obsidian-side edits are lost; KOHi imports one Markdown note per book; Readest has three community plugins (Readest Highlights, Readest Web Highlights which needs a Readest account with cloud sync, Readest Template Sync, which exists because Readest's built-in Obsidian push uses a fixed format). — [KOReader plugin](https://community.obsidian.md/plugins/obsidian-koreader-plugin), [KOHi](https://community.obsidian.md/plugins/kohi), [Readest Template Sync](https://community.obsidian.md/plugins/readest-template-sync), [Readest Web Highlights](https://community.obsidian.md/plugins/readest-highlights-web).
- BookFusion plugin: 7,111 downloads (BookFusion is a paid cloud service; pricing not checked, unverified). Readwise Official plugin: 257,704 downloads, repo 361 stars, pushed 2026-09-18; needs a paid Readwise account (price not checked). — [stats](https://raw.githubusercontent.com/obsidianmd/obsidian-releases/master/community-plugin-stats.json), [GitHub API](https://api.github.com/repos/readwiseio/obsidian-readwise).
- Dataview (the usual library-catalogue query layer): 5,489,529 downloads, 9,485 stars, last push 2025-11-17. Bases (core, 2025) is the newer in-app option (not researched; unverified). — [GitHub API](https://api.github.com/repos/blacksmithgu/obsidian-dataview).
- Recurring user complaints seen in threads: drag-and-drop annotations from Zotero arrive as plain "(author, page x)" text with no link back; page-label problems on drag; snapshot annotations not shown; annotations not refreshed after Zotero edits; plugin comparison confusion (five overlapping plugins). — [Zotero forum: drag and drop](https://forums.zotero.org/discussion/comment/518916/), [Zotero forum: snapshots](https://forums.zotero.org/discussion/comment/462280/), [Obsidian comparison thread](https://forum.obsidian.md/t/obsidian-zotero-integration-plugin-comparison/44274/2).

### Inferences
- The complaint pattern is structural: annotations live in Zotero's SQLite and every bridge is a one-way export that needs Zotero running, so mobile and "edit then re-import" both hurt.
- PDF++ proves the link-as-annotation model works and is popular, but depends on private APIs and an unreleased-for-a-year maintainer, which is a gap Leafdesk could occupy (own the viewer, so no private API risk).

### Gaps
- Exact install counts for the EPUB plugins, Annotator and the current Zotero Integration id; Bases adoption; mobile-specific complaints (not found in sources fetched).

## 2. Other plain-text note tools as reading environments

### Takeaway
None of them is a reader plus library. They either bolt a PDF viewer onto notes (Logseq, org-roam) or lean on Zotero/BibTeX for the library (Zettlr, Foam, citar).

### Cited Findings
- Logseq: 45,865 stars, pushed 2026-12-12. Splitting into Logseq OG (files) and Logseq DB (database). Search results say the DB version is beta (tag 2.0.1), with data loss possible per the readme, and a changelog in April-May 2026 mentions the first round-trip between DB graphs and on-disk Markdown. Release date conflicts between sources (July 2026 versus a May 2026 forum post); not resolved. — [GitHub API](https://api.github.com/repos/logseq/logseq), [Logseq DB update May 2026](https://discuss.logseq.com/t/whats-new-with-logseq-db-may-16th-2026/35020), [OG discussion](https://discuss.logseq.com/t/is-anyone-planning-to-use-og-version-indefinitely/35091?page=2). Built-in PDF highlighting and Zotero integration details not verified this session.
- Zettlr: 14,023 stars, pushed 2026-12-11; Markdown editor with citeproc/BibTeX/Zotero citations. — [GitHub API](https://api.github.com/repos/Zettlr/Zettlr).
- Foam (VS Code notes): 17,529 stars, pushed 2026-12-11. — [GitHub API](https://api.github.com/repos/foambubble/foam).
- Dendron: 7,473 stars, last push 2025-11-13 (no activity for a year; repo not archived; I did not find an official maintenance statement, so "effectively dormant" is my inference). — [GitHub API](https://api.github.com/repos/dendronhq/dendron).
- Emacs: org-roam 6,058 stars (pushed 2026-04-27), org-ref 1,436 (2026-10-20), citar 648 (2026-11-30). org-noter and pdf-tools not checked. — [org-roam](https://api.github.com/repos/org-roam/org-roam), [org-ref](https://api.github.com/repos/jkitchin/org-ref), [citar](https://api.github.com/repos/emacs-citar/citar).
- DEVONthink, Tana, Heptabase, Anytype, Neovim equivalents: not researched (no sourced data).

### Inferences
- The active Emacs/Markdown tools show the audience for BibTeX-keyed notes is alive; but all of them delegate the library and the reading UI.

### Gaps
- Logseq PDF and Zotero plugin state, DEVONthink pricing, non-files contrasts, Neovim.

## 3. Open-source and local-first libraries and readers

### Takeaway
Plenty of readers and plenty of reference managers, but I found no tool that indexes books in place and keeps one Markdown record per work with highlights as Markdown beside the file. The closest by intent is note.md (closed, Mac-only) and Papis (files plus YAML, CLI).

### Cited Findings
- Papis: 1,813 stars, release v0.16.1 on 2026-09-13, pushed 2026-12-11. Command-line library where each document is a folder with a YAML info file plus the PDF; editor- and git-friendly. — [GitHub API](https://api.github.com/repos/papis/papis), [release](https://api.github.com/repos/papis/papis/releases/latest). Folder-per-document and YAML are from my knowledge of its docs (unverified this session).
- Paperlib: 2,348 stars, last release 3.1.12 on 2025-09-28, last push 2026-04-01 (slowing). Electron app, local library. — [GitHub API](https://api.github.com/repos/Future-Scholars/paperlib), [release](https://api.github.com/repos/Future-Scholars/paperlib/releases/latest).
- JabRef: 4,957 stars, pushed 2026-12-11; BibTeX/BibLaTeX file is the database. — [GitHub API](https://api.github.com/repos/JabRef/jabref).
- Sioyek: 10,078 stars, pushed 2026-12-10; research-oriented PDF reader, keeps its own database of marks. — [GitHub API](https://api.github.com/repos/ahrm/sioyek).
- Readest: 27,260 stars, release v0.12.26 on 2026-11-26, pushed 2026-12-12; cross-platform ebook reader with highlights and Obsidian/Markdown export (fixed template, per the Template Sync plugin). Very active; the strongest open reader. — [GitHub API](https://api.github.com/repos/readest/readest), [release](https://api.github.com/repos/readest/readest/releases/latest).
- KOReader: 31,767 stars, pushed 2026-12-12; highlights stored in per-book sidecar Lua files (`metadata.epub.lua`). — [GitHub API](https://api.github.com/repos/koreader/koreader), [Zotero forum on the sidecar](https://forums.zotero.org/discussion/comment/507965).
- Foliate: 8,933 stars, last push 2026-04-08 (GTK/Linux; JSON annotations - unverified). — [GitHub API](https://api.github.com/repos/johnfactotum/foliate).
- Calibre-Web-Automated: 6,753 stars, pushed 2026-12-11; auto-ingest layer over Calibre libraries (self-hosted). — [GitHub API](https://api.github.com/repos/crocodilestick/Calibre-Web-Automated).
- Karakeep (formerly Hoarder, renamed after a trademark dispute; AGPL-3.0): 31,198 stars, v0.36.0 on 2026-12-06. Self-hosted bookmark/note/image hoarder with AI tagging and archiving; web-centric, uses a database. — [GitHub API](https://api.github.com/repos/karakeep-app/karakeep), [rename coverage](https://korben.info/en/karakeep-save-and-find-everything.html).
- note.md: macOS app marketed as "Replace Zotero and Obsidian with one Mac app" (PDF reader, reference manager, Markdown editor, writing). Citations are Markdown links to a `notemd://` reference that only resolve inside the app. Closed product; price and date not verified. — [note.md site](https://www.notemd.org/), [Product Hunt](https://www.producthunt.com/posts/note-md-2). Direct closest competitor in positioning.
- liber: described as a free, open-source, local-first reference manager with CLI and web interface (stars and activity not checked). — [LinuxLinks](https://www.linuxlinks.com/liber-local-first-reference-manager-academic-research/). Lit: local-first writing app for scholars with built-in bibliography (unverified detail). — [Product Hunt](https://www.producthunt.com/p/lit-5/lit-5).
- Graphite is a local-first exploration layer that keeps Zotero as source of truth; other 2026 Zotero forum add-ons (Ibis, Filiation, BibGenie) are also Zotero-dependent. — [Graphite](https://forums.zotero.org/discussion/134878/introducing-graphite-a-local-first-research-exploration-app-built-on-zotero).
- Hacker News: I found no 2026 Show HN for a Zotero alternative via search. Older Show HN "Annotate PDFs in Markdown" (Keypoints, about 2022) stores each highlight as a Markdown note. — [HN item](https://news.ycombinator.com/item?id=30424873). r/selfhosted not searched directly.
- Generic Tauri/Rust Markdown note apps (doc-md, Quartzite, Herrius/writer with a rebuildable SQLite index over Markdown) exist but have no PDF/EPUB/citation features. — [doc-md](https://github.com/paperhurts/doc-md), [writer](https://github.com/Herrius/writer).

### Inferences
- "Index in place, Markdown beside the file, no database of record": Papis comes nearest on files-as-truth but copies/moves files into its own folders and is CLI-only; Readest/KOReader own reading but keep annotations in app stores or Lua sidecars; PDF++ does Markdown-beside-the-file but only inside Obsidian and for PDF. The combination plus EPUB plus Git record plus own-bucket storage appears unoccupied (based on limited search; not proven).

### Gaps
- Star/activity for liber, note.md; Zotero-alternative newcomers on GitHub 2024-26 beyond those listed; r/selfhosted and HN comment sentiment.

## 4. Open annotation and book formats

### Takeaway
Standards exist for locators (EPUB CFI, Readium, W3C Web Annotation) but no common sidecar convention; each reader invents its own, so portable highlights need a translation layer.

### Cited Findings
- W3C EPUB Annotations 1.0 is a working draft (versions dated April-May 2026) that profiles the Web Annotation Data Model and reuses Fragment Selector. — [W3C draft](https://www.w3.org/TR/2026/WD-epub-anno-10-20260521/).
- EPUB CFI is the W3C/IDPF fragment scheme; Readium's HTML locator extension stores the "right-hand" partial CFI (no spine reference). — [EPUB CFI spec](https://w3c.github.io/epub-specs/epub33/epubcfi/index.html), [Readium HTML locator](https://readium.org/architecture/models/locators/extensions/html.html).
- Readium Locator is a JSON model (`href`, `locations`, `text` with before/highlight/after). — [Readium locators](https://readium.org/architecture/models/locators).
- KOReader sidecar metadata is a Lua file; converting KOReader CFIs to Calibre/Zotero ones is reported hard and possibly corrupting; no authoritative schema doc found. — [Zotero forum FR](https://forums.zotero.org/discussion/128415/fr-unified-annotation-cfi-for-koreader-calibre-zotero-edit).
- PDF++ link format (above) is a de facto Obsidian PDF locator.
- Not researched: Hypothesis (hypothesis/h 3,194 stars, pushed 2026-12-01; [API](https://api.github.com/repos/hypothesis/h)), mdBook, Quarto, Pandoc, Standard Ebooks, in-file PDF annotation.

### Inferences
- A JSON locator holding a Readium-style text quote (before/highlight/after) plus CFI or page is the most portable choice, since text quotes survive reflow and file edits.

### Gaps
- Markdown-book conventions; Hypothesis anchoring details; Zotero 8 annotation storage.

## 5. Malleable software and AI-reshaped apps

### Takeaway
Ink and Switch's 2025 essay frames the idea; 2026 products let users prompt apps into existence locally. For Leafdesk, files-first storage is the part that makes user-generated UI safe.

### Cited Findings
- Ink and Switch "Malleable software" essay (June 2025; Litt, Horowitz, van Hardenberg, Matthews): software should ship with tools to edit itself; AI-assisted coding alone does not guarantee malleability but helps in a malleable environment. Prototypes: Patchwork (version control for data and code, with an AI chat for making small tools that gain capabilities by living inside it) and Ambsheets. — [essay](https://www.inkandswitch.com/essay/malleable-software/), [Simon Willison note](https://simonwillison.net/2025/Jun/11/malleable-software).
- 2026 research: "Gradually Generating User Interfaces" (layers the AI loads progressively) and a Columbia study of conversational customisation. — [arXiv 2601.17975](https://arxiv.org/abs/2601.17975), [arXiv 2605.11149](https://arxiv.org/abs/2605.11149) (titles from search summary; unverified in detail).
- Products: Moldable (personal software built by conversation, stored locally), Glaze (Mac app turning prompts into custom Mac apps; Fast Company coverage), Wandesk (AI desktop; generation goes to the user's API provider), AppLoop, Mirdel (open-source local AI workspace). — [Moldable](https://www.producthunt.com/products/moldable), [Glaze](https://fastcompany.com/91546499/glaze-turns-ai-prompts-into-custom-mac-apps-in-minutes), [Wandesk](https://www.producthunt.com/products/wandesk-ai). Pricing not checked (unverified).
- "Get BB app": could not identify. A search found only an unrelated BBnotes (lecture notes) app. — [App Store](https://apps.apple.com/ca/app/bbnotes/id6758214249). Do not treat as a match.
- "Herder": could not identify. Plausible mishearing of Hoarder, now Karakeep (above); "Herder" returned nothing relevant. This is my guess only (unverified).

### Inferences
- Because Leafdesk stores plain Markdown and JSON, an AI-written view or template cannot corrupt the library, which is the main safety argument for plugin-by-prompt here.

### Gaps
- Concrete user-editable theme/layout examples in Zed, Obsidian CSS snippets and similar; how Moldable and Glaze work internally.

## Wish-list signals (what the communities ask for)
- Core PDF annotation in Obsidian, long requested. — [forum](https://forum.obsidian.md/t/highlighting-annotation-of-pdfs-as-a-core-feature-of-obsidian-annotate/31015/95)
- A unified annotation locator across KOReader, Calibre and Zotero. — [Zotero FR](https://forums.zotero.org/discussion/128415/fr-unified-annotation-cfi-for-koreader-calibre-zotero-edit)
- Customisable Markdown templates for reader exports (reason Readest Template Sync exists). — [plugin](https://community.obsidian.md/plugins/readest-template-sync)
- Two-way sync rather than delete-and-recreate (KOReader plugin warning). — [plugin](https://community.obsidian.md/plugins/obsidian-koreader-plugin)
- Not found: a single thread stating a wish for "plain-text Zotero" in so many words (unverified).
