# Name and brand

Status: draft for Rufus. The name is not changed anywhere yet; "Leafdesk" stays as the working name until he picks. This is the brief for the phase 2 redesign, which owns the visual identity.

## Name

**Recommended: keep Leafdesk for now, and rename only if a name turns up that Rufus actually likes.** He finds Leafdesk "kind of lame" and also says he does not care about the name. This is a tool for one person, so the name does little work, and a rename costs something real: the repository, the command-line tool, the app bundle, the Beads prefix and the site. No candidate checked is clean enough to be worth that on its own. If phase 2 produces an identity that wants a different name, change it then.

**If renaming: Carrel is the best of a weak field.** A carrel is the small private desk in a library where you sit with books from the stacks and work. It is short, warm and bookish. Against it: it names a desk when the library is the centre of the product; it sounds like "Carol", which is awkward to say aloud as a command; every plain domain is taken; and GitHub already has small projects of the same name in the same territory (a browser e-book reader, a "read research papers better" tool, an AI agent project with several hundred stars, and the Distant Reader's "study carrel").

**Tagline:** Your library, where it already lives.

Alternates for the tagline: "Read it where it lives." · "A light library for the books you own."

| Name | Sense | Clashes found | Domains | View |
| --- | --- | --- | --- | --- |
| Carrel | Private study desk in a library | Small GitHub projects in the same territory (see above). No App Store check done. | .app, .com, .org, .dev taken. readcarrel.com and getcarrel.com looked free. | Best alternative, with real weaknesses. |
| Postil | An old word for a marginal note | None found | .app, .com, .org taken | Fits annotation, not the library. Obscure. |
| Manicule | The pointing hand ☞ drawn in margins | A small academic facsimile viewer on GitHub | .app taken, others unconfirmed | Comes with a ready-made mark. Hard to spell. |
| Leafdesk | A leaf of a book on a desk | None found | .app, .dev, .io free; .com and .org taken | Recommended for now. Available and harmless. Rufus: "kind of lame". Sounds like help-desk software. |
| Cloister | An enclosed walk for study | None found | Mostly taken | Dark horse; a little monastic. |

Ruled out: Octavo (Octavo Reader is an Obsidian EPUB and PDF reader, a direct clash), Marginalia (Marginalia Search and several reader apps; keep it as the name of the notes panel), Gloss (Gloss: Annotated Reader), Folium (well-known Python library), Lectern (an Android EPUB reader), Scholia (a Wikidata tool), Stacks and Corpus (too generic).

**How far to trust this.** Checks were run on 10 December 2026 by web search and RDAP lookups, plus a GitHub search for Carrel only. No App Store or trademark search was done, and .io results are unreliable. Before any rename, check the chosen name by hand in the App Store, on GitHub and at a registrar. Because this is not being promoted to a market, a subdomain of a site Rufus already owns is a fine home, and the domain should not decide the name.

On 11 December 2026 Rufus asked for a capital D: **LeafDesk**. The website uses it now; the app, its file names and these documents still say Leafdesk until the brand is reworked. He also said the positioning is about reading and annotating with your library, not about being a library, and that it is built to replace Zotero and Apple Books; the brand work will take that up.

## Character

In Rufus's words: fast, simple, but also powerful. More important than any of those, it integrates with what you already have and does not force everything into another tool. It soaks up: you point it at a folder and it finds what is there. The redesign should make that feeling visible.

## Voice

Write as one reader talking to another.

- Plain and concrete. Say what happens to a file: "leaves it where it was", "saves a text file beside the book".
- First person is welcome. This is one person's tool, shared.
- Honest about state. Say what works today and what does not.
- Respectful of what it replaces. Zotero is loved; the complaint is weight and containment.
- No product-marketing language: no "seamless", "powerful", "supercharge", no feature grids of ticks.
- Bookish words where they are the right words (margin, leaf, shelf, footnote), never as decoration.

## Feel (brief for phase 2)

This was the brief. The design that answered it, and the design system, are in [docs/design](design/README.md).

- The finish of a good iPhone app: considered type, calm motion, nothing ugly on screen.
- The page comes first; the interface recedes while reading.
- Its own identity. The DataDeck look (Iosevka, burnt orange) was borrowed and is not carried forward by default.
- Light in every sense: fast to open, little chrome, few words.
- Rufus's own references: "iPhone quality" for finish, and Eagle for gathering a scattered collection without moving it.
- Proposed references, for Rufus to accept or strike: iA Writer (one idea, typographic confidence), Things (calm and finished), Obsidian (files you own, said plainly), Standard Ebooks (book typography on screen).
- Define against Zotero's weight and clunkiness, and against readers that work well and look ugly.

## Look and feel, round 2 (24–25 December 2026)

The work that took the phase 2 design further: better themes, a refined default, and the start of a site with more personality. Tracked in Beads under feature leaf-fvd.44.

### The feel now

**A Mac app made by a bookbinder.** Apple's finish around the page, a printer's care on it. Calm and exact; warm the way paper and a good serif are warm, never brown. The test for any choice: would a bookbinder who works at Apple make it? Chosen by Rufus on 25 December ("yes go for that"). The first feel, "a clear desk in front of full shelves", still describes how the app behaves. Details: [design README, The feel](design/README.md#the-feel).

### What Rufus said, in order

- 24 Dec: really good themes; a better default; the site is a bit bland.
- 25 Dec, on round 1 of the mood board: "yes on tufte", develop Mono; "we need more variety / exemplars"; Robin Sloan is an anti-reference; "apple books is actually a reference (anything by apple is probably done really well)".
- On round 2: chose the feel "A Mac app made by a bookbinder".
- On the directions: "Let's try merge and refine… I don't mind it being a refinement." The website "might have a bit more personality somehow, like we might use some unusual fonts"; the app stays clean. Site personality is for later.
- On Margin refined: "The small caps don't really work… We haven't really gained a lot by doing this, if I'm honest, but it's okay to ship it… let's make it the default."
- Keep screenshots of old themes for comparison as the look evolves.

### Decisions

| Decision | Where it lives |
| --- | --- |
| Four built-in themes: Margin (default), Tufte, Warm, Mono | `assets/themes/`, [docs/themes.md](themes.md) |
| Tufte: a near-copy of Tufte CSS; ET Book bundled (renamed family, ‹ › removed from its cmap) | `assets/themes/tufte.theme`, `assets/fonts/NOTICE.md` |
| Mono: reworked after iA Writer; iA Writer Quattro S bundled | `assets/themes/mono.theme`; old version in `assets/themes/previous/mono-1.theme` |
| Margin refined: New York for books, the Mac's system face for labels, white paper on Apple grey; small caps tried and dropped | `assets/themes/margin.theme`; old version in `assets/themes/previous/margin-6.theme` |
| App and site: one identity, two volumes. They share faces, colours, the one blue for the reader, notes beside their line and the wordmark; the site may be bigger and more pictorial. Its picture of the app is a real screenshot | [directions page](design/mockups/directions-2026-12-25.html) |
| Design the app first, then restyle the site from the built app in the same pass | same |
| Dark is a quiet extra; PDF pages stay white; no sepia | [design README](design/README.md) |
| Every theme change gets a dated folder of screenshots on the same book page, old ones kept | [design/built/README.md](design/built/README.md#themes-over-time) |

### Artifacts and records

- Brief and mood board, rounds 1 and 2 (same page, republished): https://claude.ai/artifact/6RCYYWTMfdioYinyKzjTbw. Private to Rufus.
- Directions for the default theme and the site, with app and site side by side: https://claude.ai/artifact/RLyEXxsgH4pnsnQiBMTbhX (private); copy in the repo at [design/mockups/directions-2026-12-25.html](design/mockups/directions-2026-12-25.html).
- References kept, dropped and why, for both rounds: [design/references.md](design/references.md).
- Screenshots of every theme on 25 December, including Margin before the rework and the 11 December Mono: [design/built/themes-2026-12-25](design/built/themes-2026-12-25/README.md).
- Margin against Margin refined, side by side: [design/built/margin-refined-2026-12-25](design/built/margin-refined-2026-12-25/README.md).
- The site's theme gallery: https://leafdesk.app/themes.
- Candidate picture for the site: "Relieur doreur", a bindery, from Diderot's Encyclopédie (Rijksmuseum RP-P-2015-26-370, CC0, on Wikimedia Commons).

### Next

- The site's personality: typefaces (Rufus is open to something unusual on the site), colours and one strong picture, within "one identity, two volumes". Page layout belongs to the site layout work (leaf-fvd.44.4, done); colours and faces are CSS variables in `site/custom.css`.
- App polish later, keeping the app clean.
- Round 2 found few pictures of physical books (bindings, endpapers); add some if the site needs them.
