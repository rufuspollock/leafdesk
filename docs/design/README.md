# Leafdesk design

The look and feel of Leafdesk: designed in phase 2 (10 December 2026), approved by Rufus on 11 December 2026, and built into the app and the website the same day. This page is the design system. Change it here first, then in the app and the site.

## Where everything is

| What | Where |
|---|---|
| Brand: name, character, voice | [docs/brand.md](../brand.md) |
| Design system: feel, colour, type, spacing, themes, motion, parts, words | this page |
| How the design was chosen: feel, the app before, mood board, three directions, the decision | [Brief page](index.html) (open in a browser); a copy is published privately to Rufus at https://claude.ai/artifact/2yNEPrwJSbBd1xmREbkigC |
| References scanned, with image sources and licences | [references.md](references.md), images in [img](img/) |
| Mockups | [library](mockups/library.html), [reading page](mockups/reader.html), [adding and Zotero import](mockups/adding.html), [site home](mockups/site-home.html), [themes](mockups/themes.html) |
| Design tokens (the source for the mockups) | [mockups/leafdesk.css](mockups/leafdesk.css) |
| App themes (the tokens as the app reads them) | [assets/themes/margin.theme](../../assets/themes/margin.theme), [assets/themes/mono.theme](../../assets/themes/mono.theme); loaded by `src/theme.rs` |
| App fonts and licences | [assets/fonts](../../assets/fonts/) |
| The app as built, beside each mockup | [built/README.md](built/README.md) |
| Website: source and styles | [site/](../../site/), styles in `site/custom.css` and `site/css/home.css`; notes in [DESIGN.md](../../DESIGN.md) |
| Website: live | https://leafdesk.app (publishes from `main` on every push) |
| Mark | Site icon [site/icon.svg](../../site/icon.svg): a page outlined in print black with one blue margin rule. Provisional; the app icon is still the old one ([assets/leafdesk.svg](../../assets/leafdesk.svg)) |

## The feel

> **25 December 2026:** Margin was refined to New York, the system face, white paper on Apple grey (`#F5F5F7`), corners 6/10/2 pt, book text at 1.07×. Rufus: "We haven't really gained a lot by doing this, if I'm honest, but it's okay to ship it… let's make it the default. Let's get rid of the small caps." Small caps on the first line were tried and dropped. The type tables below still give the pre-refinement sizes and faces; the theme file `assets/themes/margin.theme` is the source of truth. Before and after: [built/margin-refined-2026-12-25](built/margin-refined-2026-12-25/README.md).

**A Mac app made by a bookbinder.** Chosen by Rufus on 25 December 2026 ("yes go for that"), after round 2 of the mood board ([references](references.md)).

Apple's finish around the page, a printer's care on it. Calm and exact; warm the way paper and a good serif are warm, never brown. The craft shows in small things: small caps at a chapter's start, a note set level with its line, a cover given room. The test for any choice: would a bookbinder who works at Apple make it? References: Apple Books, Panic, Stripe Press online, Tufte CSS, Practical Typography, the Doves Bible, a glossed manuscript. Not: Robin Sloan's loud oddness, the power-reader SaaS look (Readwise Reader), sepia.

The first feel, still true of how the app behaves (11 December 2026): **a clear desk in front of full shelves.**

- The page comes first. While you read there is a page, a margin and almost nothing else.
- A note sits level with its line. A long note that would push the next one down is cut short with an ellipsis, never below three lines; pointing at it shows the rest. The note being written is never cut (Rufus, 23 December 2026).
- The shelves are already full. You point at a folder and watch your books arrive, in the folders you put them in.
- Any book in a few keystrokes. Nothing takes longer than a tenth of a second to answer.
- Nothing is hidden. Where a file lives and where a note was saved are always one glance away.

Not: a database with a toolbar, a dark pro tool, a wooden bookshelf, a product landing page.

## The direction: Margin

**The book is printed in black. What you are doing to it is in blue; your notes sit small in the margin.**

That one rule decides most questions. Text that comes from a book, and every label the app writes, is black or grey. Blue is kept for the reader: the note count beside a book, the selection, the caret and the focus ring. If something is blue, you did it or you are doing it. The app never uses blue to decorate, and there is no second accent colour. Margin notes were blue until 21 December 2026, when Rufus chose black, as in Tufte’s books: size and place already set a note apart. Highlights are yellow.

Two things are borrowed from the other directions: the cover wall as a second view of the library (from Shelf) and the open-anything bar with the file path under each result (from Ink).

### Rufus's first look (10 December 2026)

In his words, spoken after seeing the mockups:

- "I generally like the design direction you've got." "I really want something beautiful. I want a really, really beautiful text feeling. I really don't want to look like Calibre. I don't want to look like Zotero." "Clean and simplicity is good."
- "I'm not sure about the rounded corners."
- "I'm just not completely convinced about the grey backgrounds. But let's try it."
- On the Ink direction: he "did kind of like" it "with its yellow, but it was maybe a bit much, frankly, that highlighting yellow."
- "We can also allow for themes." He wants "some almost like monospace… really, really clean, like computery version of a theme", because the look is "one of the things people might want to swap".
- On the sans-serif used for labels (Source Sans 3): "It's just really clean. I love that."

What changed in response (my reading of the above, his to correct): corners went from 5 to 8 pt down to 2 to 4 pt; the grey sidebar and grey find field became paper with a hairline, leaving grey only behind a PDF page; themes became part of the design with a second theme, Mono, that is square, monospaced in its labels and uses a softer yellow; Source Sans 3 is confirmed as the interface face.

Rufus approved the design on 11 December 2026 after the changes above: "ok this is great… let's ship."

### Decision record

| Decision | Choice | Why | To change it |
| --- | --- | --- | --- |
| Direction | Margin, with the cover wall and the open-anything bar | The only direction built around notes, which is where the time goes; one rule makes each screen easy to decide; type and hairlines suit GPUI. Chosen by the design session, then liked by Rufus on first look the same day. | Say "Shelf" or "Ink" (both are on the brief page), or name the part to swap. |
| Accent | Blue ink `#1F3FA8` | Reads as a pen, not a brand colour. Far from the DataDeck orange and from the cream-and-terracotta look. | Change `--ink`, `--wash` and `--wash-soft` in the tokens file. |
| Highlight colours | One | A second colour needs a meaning, and nobody remembers what green meant. | Add tokens, and a way to choose, only if Rufus misses them after two weeks of use. |
| Reading face | New York (from 25 December 2026; Literata before) | Apple's own book face, on every Mac, nothing to bundle; the "Mac app made by a bookbinder" refinement. Literata stays bundled for Warm and as the fallback. | Change `--read`. |
| Interface face | The Mac's system face (`.SystemUIFont`, from 25 December 2026; Source Sans 3 before) | Apple's finish around the page. Source Sans 3 stays bundled. | Change `--ui`. |
| Corners | Nearly square: 2 pt controls, 4 pt floating things | Rufus was not sure about rounded corners. | `--r-control`, `--r-pop`, `--r-cover`. |
| Grey surfaces | None, except behind a PDF page | Rufus was not convinced by the grey sidebar. A hairline separates it instead. | `--side`, `--desk`. |
| Themes | Two ship: Margin (default) and Mono | Rufus wants the look to be swappable, and a clean monospaced version. | See Themes below. |
| Name | Leafdesk stays | The identity did not suggest a better one, and a rename has real cost (see [brand.md](../brand.md)). | Rufus's call at any time. |
| Mark | A page outline with a blue margin rule | It is the product in one drawing: a page, and your side of it. | Drawn inline in the mockups; redraw before any release. |

## Colour

| Token | Light | Dark | Use |
| --- | --- | --- | --- |
| `--paper` | `#FFFFFF` (was `#FBFBF8`) | `#1C1C1E` (was `#17181B`) | The page and main surfaces |
| `--desk` | `#F4F4F1` | `#101114` | Only the area behind a PDF page, and quoted-file cards on the site |
| `--side` | same as paper | same as paper | Sidebar surface, set off by a hairline |
| `--print` | `#16171A` | `#E9E7E1` | Book text, titles, primary labels, the one solid button |
| `--quiet` | `#63656B` | `#A3A5AB` | Secondary labels: author, year, explanations |
| `--faint` | `#808288` | `#6F7178` | Third level: counts, paths in the sidebar, placeholders. Never below 12 pt |
| `--rule` | `#E2E1DA` | `#2B2D33` | Hairlines, 1 px |
| `--ink` | `#1F3FA8` | `#9DB2FF` | The reader's hand, selection, caret, focus |
| `--tick` | same as ink | same as ink | The small mark beside a book or line that has notes |
| `--wash` | `#FADF62` | `#6B5A14` | Behind highlighted text (Apple Books' yellow, 21 December 2026) |
| `--wash-soft` | `#EEF1FB` | `#1E2540` | Selected row, focused result |
| `--warn` | `#8A5A00` | | A detail that was guessed and should be checked |
| `--stop` | `#A1271A` | | Something failed or will be deleted |

Covers bring all other colour. Nothing else in the window competes with them.

## Type

Two families, both under the SIL Open Font Licence, both bundled with the app.

| Role | Face | Size / line | Notes |
| --- | --- | --- | --- |
| Book text | Literata Regular | 18 / 29 | Default. The reader changes it under Aa: 15 to 24. Column 620 pt, about 68 characters |
| Chapter title | Literata Medium | 30 / 35 | |
| Margin note | Literata Regular, in `--print` | 12.5 / 18 | Column 240 pt |
| Screen title (All books, a folder name) | Literata Medium | 22 / 28 | |
| Book title in a list | Literata Regular | 16.5 / 21 | One line, cut with an ellipsis |
| Label | Source Sans 3 Regular | 14 / 20 | Sidebar items, buttons (Medium), bars |
| Small label | Source Sans 3 Regular | 13 / 18 | Author and year, status line, top and bottom of the reader |
| Smallest | Source Sans 3 Regular | 12 / 16 | Paths under folder names, keys |
| File contents shown as a file | System monospace | 13 / 21 | Only on the site, where a file's text is quoted |

Rules: sentence case everywhere. No capitals with wide spacing, no bold in running labels. Numbers in columns use tabular figures. Literata is for anything that is a book, a title or the reader's words; Source Sans is for anything the app says.

## Spacing and shape

- Spacing steps: 4, 8, 12, 16, 24, 32, 48, 64. Rows are 70 pt tall with covers, sidebar items 32 pt, bars 52 pt.
- Window layout: sidebar 216 pt, list fills, book margin 300 pt. Reader: text column 620 pt, gap 32 pt, note column 240 pt.
- Radius: 2 pt on controls and selected rows, 4 pt on the find bar, popovers and sheets, 1 pt on covers. The window keeps the system's own corner.
- Lines: 1 px in `--rule`. Lists are separated by lines, not boxed in cards.
- Shadow: two only. A small one under covers, and one lift under things that float (find bar, selection popover, a sheet). Nothing else has a shadow.
- Hit targets are at least 28 pt tall, 32 pt for anything in a bar.

## Themes

A theme is the token list and nothing else: colours, the two typefaces, the three radii, the note style and the colour of the reader's mark. Layout, sizes of parts and behaviour never change with a theme, so a new one cannot break a screen. In the app a theme is a small text file in the library's settings folder that you can copy and edit; this is the first step of "yours to change". Mockup: [themes](mockups/themes.html).

| | Margin (default) | Mono |
| --- | --- | --- |
| Idea | A printed page with your notes small in the margin | Clean and computery: white, black, square |
| Book text | Literata | iA Writer Quattro S (Source Sans 3 until 25 December 2026) |
| Labels | Source Sans 3 | IBM Plex Mono (open licence, bundled) |
| Your mark | Blue wash `#DFE6FA`, notes in small black type | Soft yellow wash `#FFEF9F`, notes in black monospace beside a yellow tick `#E0B400` |
| Paper | `#FBFBF8` | `#FFFFFF` |
| Corners | 2 and 4 pt | 0 |
| Floating things | One soft shadow | A 1 px black outline, no shadow |

The rule holds in every theme: one colour belongs to the reader and the app never uses it for anything else. In Mono that colour is the yellow.

Each theme needs a dark set too. Margin's is in the colour table. Mono's was not drawn; the built one is near-black paper with white text and the same yellow, dimmed for the wash.

## Motion

Calm and short. Motion says where something came from; it never makes you wait.

| What | How |
| --- | --- |
| Hover, press, selection | 120 ms, ease-out, colour only |
| Find bar, selection popover, sheets | Fade and rise 6 pt, 160 ms in, 100 ms out |
| Book margin and Notes list | Slide 12 pt and fade, 180 ms |
| A book arriving in the list or wall | Fade from 0 and rise 4 pt, 240 ms, at most 12 in flight; later ones appear without animation so a big folder is never slowed by it |
| File name turning into a title | Cross-fade, 200 ms |
| Reader top and bottom lines | Fade out 400 ms after 2 s without pointer movement; back in 120 ms |
| Opening a book | None. The page is simply there, inside half a second |
| Turning or scrolling pages | The system's own scrolling. No page-curl, no slide |

No bounce or spring. With Reduce Motion on, everything is a 100 ms fade or nothing.

## Parts

- **Sidebar.** Two groups: Library (All books, Reading, With notes, Added lately) and Folders (each folder by its own name, its path beneath, its count). Imported Zotero collections are a third group. "Add a folder…" sits at the foot.
- **Find bar.** One field, ⌘K. Finds works by title and author, on Return, best match first; pasting a link, DOI or ISBN turns it into Add. Every result shows where the file is.
- **Find in the book.** A small bar at the top right of the page, ⌘F. Looks on Return, never while typing. Matches are pale blue with an ink underline, the current one boxed in ink, so neither looks like a highlight. “Back to where I was reading” appears once a match has moved the page, and stays for 15 seconds after Escape.
- **Row.** Cover, title, author and year, where it lives, note tick and count. A started book has a 2 pt progress line.
- **Cover.** Real cover art where the file has it. Otherwise a set title page: title in Literata on paper, author and year at the foot. Never a grey box.
- **Book margin.** The right-hand column of the library: cover, the one button, the file's path, your latest notes. It is also where an import leaves its receipt.
- **Highlight.** `--wash` behind the text. One colour.
- **Margin note.** Small upright serif in the text colour (blue italic until 21 December 2026), level with the first line of its highlight, joined by a 10 pt tick. Under 900 pt of window width it folds under the paragraph with a grey rule on its left.
- **Selection popover.** Three words on a dark bar: Highlight, Note, Copy. Keys H and N.
- **Status line.** One line at the foot of the library, only while something is happening and for five seconds after. Plain sentences: "Found 134 books so far in library. Nothing is moved or renamed."
- **Sheet.** Used once, for the Zotero question. Everything else happens in place.
- **Buttons.** One solid button per view at most (`--print` on `--paper`); the rest are words. The blue button appears only on the Zotero sheet, where pressing it is the reader's own act.

## Words in the interface

Follow the voice in [brand.md](../brand.md). Say what happens to a file. "Nothing is moved or renamed." "Saved to leafdesk-notes.md, beside the book." Counts are always "of" the total when something is being brought in. No "library successfully synced", no exclamation marks, no empty-state cartoons: an empty library says "Add a folder, or drop a book here."

## Building it in GPUI

- Everything here is flex layout, text, 1 px borders, rounded rectangles and two shadows. There are no gradients, blurs or images apart from covers.
- **The hard part is the margin.** A note has to stay level with its line while EPUB and Markdown text reflows (window resize, type size) and beside a PDF page at any zoom. It needs the text layout to report the y position of a character range. Build this first, and if it cannot be done well, fall back to the folded note everywhere before giving up the idea.
- Notes can collide when two highlights sit on neighbouring lines. Push the later note down so they never overlap, and draw its tick at an angle back to its line.
- Bundle static cuts of Literata (Regular, Italic, Medium) and Source Sans 3 (Regular, Medium, Semibold) instead of relying on variable-font axes. Check Literata's italic at 14.5 pt on a non-Retina screen early.
- The highlight wash is a rectangle behind each line fragment of the range, 2 pt taller than the text.
- The cover wall should draw only the covers on screen and decode cover images off the main thread; the list must stay at full frame rate with several thousand books.
- Dark mode is the same layout with the dark column of the colour table. Follow the system setting by default.

## As built (11 December 2026)

The app was built to this design in phase 3 by improving the prototype in place. Screenshots beside the mockups are in [built](built/README.md). These are the choices made where the design was silent, and the places the build differs from it.

**Parts that were named but not drawn**

- **Contents** is a panel that drops from its word in the top line: the chapters in label type, the current one underlined, hairline and one soft shadow. No blue.
- **Aa** is the same kind of panel: type size (A−, the number, A+), and the theme, with "Show the themes folder" beneath. There is no typeface choice, since the typeface belongs to the theme, and no column-width control yet.
- **One layout.** An EPUB scrolls from start to finish without a stop between chapters, with its notes in the margin. A Pages layout with two columns was built and taken out on 21 December 2026, because it cost the notes their margin: [the story](../../changelog/2026-12-21-one-column-is-enough.md). A PDF still shows a page at a time.
- **Contents** is the book's own, nested as the book has it. We number chapters only when a book has no contents.
- **Notes** is set like the list in Apple Books (Rufus, December 2026): the passage in the highlighter's colour, the note in bold, then the date, with a rule between. Choosing one goes to it. While the list is open the margin notes step aside.
- **Mono in dark** as described under Themes.
- **Switching themes** is in the Aa panel, as small "Aa" tiles in each theme's own paper, ink and face, and in the View menu (Switch Theme ⇧⌘T). Themes switch while a book is open.
- **Your own themes** (24 December 2026): a theme file may end with a `[css]` section, CSS for the reading page only. Double-clicking or dropping a `.theme` file installs it and switches to it. Four ship: Margin, Tufte (25 December 2026: a near-copy of Tufte CSS in ET Book, Rufus: "yes on tufte"), Warm (pale cream, looser lines; see [the directions](mockups/reading-themes.html)) and Mono (reworked 25 December 2026 after iA Writer: books in iA Writer Quattro, Markdown `#` marks hanging before headings). Format for people and AIs: [docs/themes.md](../themes.md); gallery: site/themes.md.
- **Light or dark** follows the Mac and takes no room on screen (Rufus, 21 December 2026). The one switch is in the View menu (Switch Light or Dark ⇧⌘D): it turns the page to the other, and switching back returns to following the Mac.
- **Theme files** are plain `name: value` text files in the app's settings folder under `themes`. Margin and Mono are written there on first run; copy one, change the values and it appears in Aa. A theme can set colours for light and dark, the two faces, the radii, the note style and face, and whether floating things get a shadow or an outline.
- **A book with no cover** gets its title set in the reading face on paper, never a grey box.

**Where the build differs from the mockups**

- The find bar covers the whole window, and while it is open over a book the page is hidden behind it. The reading page is a native web view that the rest of the interface cannot draw over.
- Rows show folder and kind but not the year, and duplicates are not counted in the status line; the index does not hold either yet.
- The Zotero sheet does not offer "leave the files in Zotero's folder": the import engine always copies files that live in Zotero's own storage and links the ones already elsewhere on disk. The sheet says so.
- A PDF page is drawn wider than the 620 pt text column (about 744 pt at the default size) so a printed page stays readable; it narrows to keep its margin notes before they fold under the page.
- In a window narrower than about 912 pt notes fold in under their paragraph, as drawn. Under 1000 pt the library drops the book margin and a single click opens a book; under 720 pt it drops the sidebar.
- Motion is not built: panels and the selection bar appear at once.

**Building notes**

- GPUI only shortens text with an ellipsis when the element has a definite width, so titles, paths and sidebar names are given one computed from the window.
- The faces are bundled as static cuts with their licences: Literata, Source Sans 3 and IBM Plex Mono, and, for the Tufte and Mono themes, ET Book (MIT) and iA Writer Quattro S (OFL).
- Setting `LEAFDESK_REMOTE` to a folder turns on a small test remote (`src/remote.rs`) that takes typed commands and saves screenshots of the app's own window, so the interface can be checked unattended. It does nothing unless that variable is set.

## What is not designed yet

- Contents, the Aa panel and the Notes list were built without a drawing (see above); they would gain from one.
- Mono applied to the adding and import screens.
- Motion, as specified above, is not yet built.
- Settings (folders, storage, R2), and what sync looks like.
- The mark: the site icon is a provisional sketch and the app icon is still the old dark-green one with an orange bookmark. Draw one mark for both, at full size and at 16 px.
- Citations (keys, BibTeX) if they move up to Now.
