# Leafdesk design

The look and feel of Leafdesk, from the phase 2 redesign (10 December 2026). Phase 3 builds the interface to this in Rust with GPUI.

- [Brief page](index.html): the feel, the app before, the mood board, three directions and the choice.
- Mockups: [library](mockups/library.html), [reading page](mockups/reader.html), [adding and Zotero import](mockups/adding.html), [site home](mockups/site-home.html), [themes](mockups/themes.html). Open them in a browser.
- [Tokens](mockups/leafdesk.css): every colour, size and radius used in the mockups, as CSS variables. This file is the source; the tables below repeat it.
- [References scanned](references.md), with image sources and licences.

## The feel

**A clear desk in front of full shelves.**

- The page comes first. While you read there is a page, a margin and almost nothing else.
- The shelves are already full. You point at a folder and watch your books arrive, in the folders you put them in.
- Any book in a few keystrokes. Nothing takes longer than a tenth of a second to answer.
- Nothing is hidden. Where a file lives and where a note was saved are always one glance away.

Not: a database with a toolbar, a dark pro tool, a wooden bookshelf, a product landing page.

## The direction: Margin

**The book is printed in black. Everything you add is in blue ink.**

That one rule decides most questions. Text that comes from a book, and every label the app writes, is black or grey. Blue is kept for the reader: highlights, margin notes, the tick beside a book that has notes, the selection, the caret and the focus ring. If something is blue, you did it or you are doing it. The app never uses blue to decorate, and there is no second accent colour.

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
| Reading face | Literata | Made for long reading on screens, has a real italic for notes, open licence, and it is not the Source Serif of the old theme. | Change `--read`. |
| Interface face | Source Sans 3, bundled | Quiet beside Literata, open licence, the same on every platform. Rufus: "really clean. I love that." | Change `--ui`. |
| Corners | Nearly square: 2 pt controls, 4 pt floating things | Rufus was not sure about rounded corners. | `--r-control`, `--r-pop`, `--r-cover`. |
| Grey surfaces | None, except behind a PDF page | Rufus was not convinced by the grey sidebar. A hairline separates it instead. | `--side`, `--desk`. |
| Themes | Two ship: Margin (default) and Mono | Rufus wants the look to be swappable, and a clean monospaced version. | See Themes below. |
| Name | Leafdesk stays | The identity did not suggest a better one, and a rename has real cost (see [brand.md](../brand.md)). | Rufus's call at any time. |
| Mark | A page outline with a blue margin rule | It is the product in one drawing: a page, and your side of it. | Drawn inline in the mockups; redraw before any release. |

## Colour

| Token | Light | Dark | Use |
| --- | --- | --- | --- |
| `--paper` | `#FBFBF8` | `#17181B` | The page and main surfaces |
| `--desk` | `#F4F4F1` | `#101114` | Only the area behind a PDF page, and quoted-file cards on the site |
| `--side` | same as paper | same as paper | Sidebar surface, set off by a hairline |
| `--print` | `#16171A` | `#E9E7E1` | Book text, titles, primary labels, the one solid button |
| `--quiet` | `#63656B` | `#A3A5AB` | Secondary labels: author, year, explanations |
| `--faint` | `#808288` | `#6F7178` | Third level: counts, paths in the sidebar, placeholders. Never below 12 pt |
| `--rule` | `#E2E1DA` | `#2B2D33` | Hairlines, 1 px |
| `--ink` | `#1F3FA8` | `#9DB2FF` | The reader's hand, selection, caret, focus |
| `--tick` | same as ink | same as ink | The small mark beside a book or line that has notes |
| `--wash` | `#DFE6FA` | `#27315A` | Behind highlighted text |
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
| Margin note | Literata Italic, in `--ink` | 14.5 / 21 | Column 240 pt |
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
| Idea | A printed page with your notes in blue ink | Clean and computery: white, black, square |
| Book text | Literata | Source Sans 3 |
| Labels | Source Sans 3 | IBM Plex Mono (open licence, bundled) |
| Your mark | Blue wash `#DFE6FA`, notes in blue italic | Soft yellow wash `#FFEF9F`, notes in black monospace beside a yellow tick `#E0B400` |
| Paper | `#FBFBF8` | `#FFFFFF` |
| Corners | 2 and 4 pt | 0 |
| Floating things | One soft shadow | A 1 px black outline, no shadow |

The rule holds in every theme: one colour belongs to the reader and the app never uses it for anything else. In Mono that colour is the yellow.

Each theme needs a dark set too. Margin's is in the colour table; Mono's is not drawn yet.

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
- **Find bar.** One field, ⌘K. Finds titles, authors, passages and your notes; pasting a link, DOI or ISBN turns it into Add. Every result shows where the file is.
- **Row.** Cover, title, author and year, where it lives, note tick and count. A started book has a 2 pt progress line.
- **Cover.** Real cover art where the file has it. Otherwise a set title page: title in Literata on paper, author and year at the foot. Never a grey box.
- **Book margin.** The right-hand column of the library: cover, the one button, the file's path, your latest notes. It is also where an import leaves its receipt.
- **Highlight.** `--wash` behind the text. One colour.
- **Margin note.** Blue italic, level with the first line of its highlight, joined by a 10 pt tick. Under 900 pt of window width it folds under the paragraph with a blue rule on its left.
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

## What is not designed yet

- Contents, the Aa panel (which is also where a theme is chosen) and the Notes list are named in the reading mockup but not drawn.
- Mono in dark, and Mono applied to the adding and import screens.
- Settings (folders, storage, R2), and what sync looks like.
- The app icon at full size, and the mark at small sizes.
- Citations (keys, BibTeX) if they move up to Now.
- The site's inner pages. The home page sets their type and colour.
