# Making a LeafDesk theme

This page is for people and for AI assistants. To make a theme, give an assistant this page and say what you want, for example: "Read https://raw.githubusercontent.com/rufuspollock/leafdesk/main/docs/themes.md and make me a LeafDesk theme that feels like an old Penguin paperback." Save what it writes as a file ending in `.theme`, then double-click it or drop it on the LeafDesk window.

## What a theme is

A theme is one plain text file ending in `.theme`. It has two parts:

1. **Values** (colours, typefaces, corners). These colour the whole app: the library, the bars and panels, and the reading page.
2. **CSS** (optional), after a line that says `[css]`. This styles the reading page only: line spacing, paragraph spacing, headings, the look of margin notes.

A theme is styling only. It cannot move, hide or add parts of the app, and it must not change where things sit on the page, because margin notes are placed level with the lines they belong to. Changing the layout is a job for plugins, which do not exist yet.

Anything a theme leaves out keeps the value from Margin, the default theme. So a theme can be three lines long, and a typo cannot break a screen: an unreadable value is ignored.

## Installing, switching, sharing

- **Install:** double-click a `.theme` file, drop it on the LeafDesk window, or open it with File ▸ Open File… (⌘O). LeafDesk copies it into its themes folder and switches to it. Installing a new version of a theme (same `name:`) replaces the old one. It never overwrites a built-in theme, or a different theme that happens to share the file name, which is kept beside it. A file a browser saved as `name.theme.txt` installs too.
- **Switch:** in a book, open **Aa** and choose a tile, or use View ▸ Switch Theme (⇧⌘T). The choice is remembered.
- **Light and dark:** a theme has a light set and a dark set of colours. LeafDesk follows the Mac's setting; View ▸ Switch Light or Dark (⇧⌘D) changes it for LeafDesk alone.
- **Edit or remove:** View ▸ Show the Themes Folder opens the folder (`~/Library/Application Support/Leafdesk/themes` on a Mac). Edit a file there, then choose its tile in Aa again to see the change; delete the file to remove the theme. The built-in themes (Margin, Tufte, Warm, Mono) come back if deleted.
- **Share:** send the file. To put it in the gallery at leafdesk.app/themes, open a pull request adding it to the `themes/` folder of the [LeafDesk repository](https://github.com/rufuspollock/leafdesk), with a screenshot, or open an issue with the file attached.

## The values

Lines are `key: value`. Lines starting with `#` are comments. Colours are six-digit hex such as `#F3F0E8`.

At the top, before any `[section]`:

| Key | What it sets | Example |
| --- | --- | --- |
| `name` | The name shown in Aa | `Warm` |
| `read` | The typeface for book text | `Literata` |
| `ui` | The typeface for labels, buttons and lists | `Source Sans 3` |
| `note-style` | Margin notes `normal` or `italic` | `normal` |
| `note-face` | Margin notes in the `read` or the `ui` typeface | `read` |
| `r-control` | Corner radius of buttons and selected rows, in points (0–12) | `2` |
| `r-pop` | Corner radius of panels and sheets (0–16) | `4` |
| `r-cover` | Corner radius of book covers (0–8) | `1` |
| `float` | Floating panels sit on a `shadow` or inside an `outline` | `shadow` |
| `ui-scale` | Size of labels, from 0.8 to 1.2 | `1` |
| `title-weight` | Weight of book titles in the library (100–900) | `400` |
| `heading-weight` | Weight of headings in the book (100–900) | `500` |

Typefaces: Literata, Source Sans 3, IBM Plex Mono, ET Book (the face of Edward Tufte's books) and iA Writer Quattro S are built in. Any typeface installed on the Mac also works, for example Iowan Old Style, Charter, Georgia, New York, Avenir Next or Menlo. A typeface the reader does not have falls back to Georgia for book text and the system font for labels.

Then a `[light]` section and a `[dark]` section, each with these colours:

| Key | What it colours |
| --- | --- |
| `paper` | The page and the main surfaces |
| `desk` | Behind a PDF page, and the space around things |
| `side` | The library's sidebar |
| `print` | Text |
| `quiet` | Secondary text: labels, authors, dates |
| `faint` | The least important text: hints, counts |
| `rule` | Hairlines between things |
| `ink` | The reader's colour: text selection, the caret, focus |
| `tick` | The short dash that joins a margin note to its line |
| `wash` | Highlights. Text in `print` must stay readable on it: aim for a contrast of at least 4.5 to 1 |
| `wash-soft` | A paler wash, behind the selected note and similar |
| `select` | Selected text in the book |
| `warn` | Warnings |
| `stop` | Errors |

In the dark set, darken `wash` well below the light one, so light text stays readable on it.

## The CSS

Everything after a line that says exactly `[css]` is CSS, applied to the reading page after LeafDesk's own styles. The values above are available as CSS variables: `var(--paper)`, `var(--print)`, `var(--wash)`, `var(--read)`, `var(--ui)` and so on. The reading page has the class `dark` on its root element in dark mode, so `:root.dark #text { … }` styles dark only.

Safe to style:

| Selector | What it is |
| --- | --- |
| `#text` | The book's text column: `line-height`, `letter-spacing`, `font-feature-settings`, `hyphens` |
| `#text p` | Paragraphs: spacing, `text-indent`, `text-align` |
| `#text h1`, `#text h2`, `#text h3` | Headings |
| `#text blockquote` | Quotations |
| `#text .title` | A chapter's title, set by LeafDesk above its text |
| `#text .eyebrow` | The small line above a chapter title (Part One, Chapter 3) |
| `#text p.opening` | A chapter's first paragraph, for small capitals on its first line (`p.opening::first-line`) or a large first letter |
| `#text h1::before` and similar | Text before a heading, such as a `#` mark |
| `#text a` | Links |
| `#text img` | Pictures, for example `filter` in dark mode |
| `.mnote` | A margin note: colour, typeface, size |
| `#notesList` | The Notes list beside the book |

Changing spacing inside the text is fine: `line-height`, `margin-top`, `margin-bottom`, `text-indent`, and `margin: 0` on paragraphs. The text reflows and the notes follow their lines. Do not change `width`, `position`, `margin-left` or `margin-right` (other than to 0), `display`, `float` or `transform` on the page, the text column or the notes. The type size is the reader's own (Aa ▸ Size): set sizes in `em`, not `px`, on book text.

Do not load anything from the web (`@import`, `url(https://…)`). The theme is a file the reader trusts to stay as it is.

## A whole example

```
# Warm: a pale cream page and a little more air between the lines.
name: Warm
read: Literata
ui: Source Sans 3
note-style: normal
note-face: read
r-control: 2
r-pop: 4
r-cover: 1
float: shadow

[light]
paper: #F3F0E8
desk: #EAE6DC
side: #F3F0E8
print: #2A2723
quiet: #625C53
faint: #7D776D
rule: #DCD6C9
ink: #9A4A1E
tick: #7D776D
wash: #F3CF52
wash-soft: #F1E4D6
select: #EDCDB2
warn: #8A5A00
stop: #A1271A

[dark]
paper: #252320
desk: #1C1A18
side: #252320
print: #E2DCD1
quiet: #ADA699
faint: #857E73
rule: #3A3631
ink: #E4A27A
tick: #857E73
wash: #5C4B1C
wash-soft: #3A2E26
select: #6A4530
warn: #D9A441
stop: #E5766A

[css]
#text { line-height: 1.72; }
#text p { margin-bottom: 0.9em; }
```

The built-in themes are in the repository's [assets/themes](../assets/themes) folder, and shared ones in [themes](../themes).

## For an AI writing a theme

- Write the whole file: every value at the top, all fourteen colours in both `[light]` and `[dark]`, then `[css]` only if the request needs more than colours and typefaces.
- Check contrast: `print` on `paper` at least 7 to 1, `print` on `wash` at least 4.5 to 1, in both sets.
- Keep the CSS short and to the safe selectors above. No layout, no web loads.
- Name the file after the theme, in lower case with hyphens, ending in `.theme`, for example `old-paperback.theme`.
