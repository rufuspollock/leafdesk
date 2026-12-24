---
title: "Themes"
description: "Make LeafDesk look the way you like to read. Themes are small text files: install one with a double-click, make your own with an AI, and share it."
image: /assets/themes/aa-panel.jpg
---

A LeafDesk theme is one small text file. It sets the colours, the typefaces and the corners for the whole app, and it can add a little CSS to change how the book itself is set. Three themes come with the app. Here are those and a few more.

## Install a theme

1. Click **Download** under a theme below. If your browser shows the text instead of saving it, choose **File ▸ Save As…** (⌘S).
2. Double-click the saved file, or drop it on the LeafDesk window.

LeafDesk switches to it at once. Switch back any time under **Aa** in a book, or with **View ▸ Switch Theme** (⇧⌘T). Every theme has a light and a dark version, and follows your Mac.

![The Aa panel open beside a book, with four themes shown as small tiles: Margin, Warm, Mono and Paperback](/assets/themes/aa-panel.jpg)

## Built in

### Margin

The default. A printed page with your notes small in the margin. Literata for the book, a yellow highlighter. [Download](https://raw.githubusercontent.com/rufuspollock/leafdesk/main/assets/themes/margin.theme)

<div style="display:grid;grid-template-columns:1fr 1fr;gap:12px">
<img src="/assets/themes/margin-light.jpg" alt="A page of The Open Revolution in Margin, light: near-white paper, two highlighted passages and a note in the margin">
<img src="/assets/themes/margin-dark.jpg" alt="The same page in Margin, dark">
</div>

### Warm

A pale cream page and a little more air between the lines, for long reading. [Download](https://raw.githubusercontent.com/rufuspollock/leafdesk/main/assets/themes/warm.theme)

<div style="display:grid;grid-template-columns:1fr 1fr;gap:12px">
<img src="/assets/themes/warm-light.jpg" alt="The same page in Warm, light: cream paper with looser line spacing">
<img src="/assets/themes/warm-dark.jpg" alt="The same page in Warm, dark: a warm charcoal page">
</div>

### Mono

Clean and computery: white, black and square, the book in a sans-serif and your notes in monospace. [Download](https://raw.githubusercontent.com/rufuspollock/leafdesk/main/assets/themes/mono.theme)

<div style="display:grid;grid-template-columns:1fr 1fr;gap:12px">
<img src="/assets/themes/mono-light.jpg" alt="The same page in Mono, light: white paper, a sans-serif book face and a monospaced note">
<img src="/assets/themes/mono-dark.jpg" alt="The same page in Mono, dark">
</div>

## Shared

### Paperback

Iowan Old Style, the face every Mac has for books, on white, with indented and justified paragraphs and small-capital headings, like a printed paperback. [Download](https://raw.githubusercontent.com/rufuspollock/leafdesk/main/themes/paperback.theme)

<div style="display:grid;grid-template-columns:1fr 1fr;gap:12px">
<img src="/assets/themes/paperback-light.jpg" alt="The same page in Paperback, light: justified, indented paragraphs and a small-capital heading">
<img src="/assets/themes/paperback-dark.jpg" alt="The same page in Paperback, dark">
</div>

## Make your own

The easy way is to ask an AI. Paste this into Claude, ChatGPT or any assistant, and change the last part to what you want:

```
Read https://raw.githubusercontent.com/rufuspollock/leafdesk/main/docs/themes.md
and make me a LeafDesk theme that feels like an old Penguin paperback.
```

Save what it writes as a file ending in `.theme` and double-click it. If it isn't quite right, tell the assistant what to change and install it again.

To edit by hand, open **View ▸ Show the Themes Folder**, copy one of the files there and change the values. The [theme format](https://github.com/rufuspollock/leafdesk/blob/main/docs/themes.md) lists every value. A theme changes how things look, never where they are, so margin notes always stay beside their lines.

## Share yours

Made a theme you like? Add it to this gallery: open a pull request that puts the file in the [themes folder](https://github.com/rufuspollock/leafdesk/tree/main/themes) with a screenshot, or [open an issue](https://github.com/rufuspollock/leafdesk/issues/new) with the file attached.
