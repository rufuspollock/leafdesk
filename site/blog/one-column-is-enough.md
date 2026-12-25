---
title: "One column is enough"
description: "We built two-column pages for LeafDesk one evening and took them out the same evening. Why simplicity won over a feature I liked."
date: 2026-12-21
authors:
  - rufus-pollock
image: /assets/one-column/margin.png
---

Apple Books does something really nice on a big screen: it lays the book open in two columns, like a book on a table. I wanted that in LeafDesk too. We built it this evening, and this evening we took it out again.

Nothing was broken. This is a note about why it went.

## It worked

There was a new choice under Aa: Scroll or Pages. Choose Pages in a wide window and you got two columns, turned with the arrow keys or a swipe. It looked like a book. Then I started to wonder how it sat with my notes.

LeafDesk puts your notes in the margin, level with the line they are about. Two columns use up the margin. So the notes had to go somewhere else, and the first place we put them was in the text, under the paragraph.

![Two columns of Walden. A passage is highlighted at the top of the right-hand column, and the reader's note is set into the text beneath its paragraph](/assets/one-column/folded.png)

*First try: the note sits in the middle of Thoreau. (The book in these pictures is Walden, with sample notes.)*

Now my note interrupts the author, and every note I add pushes the rest of the page down.

So we tried again. Each note became a small square beside its passage, and opened when you clicked it.

![The same two columns, with the notes replaced by small grey squares beside their passages](/assets/one-column/marks.png)

*Second try: tidy, but I have to click to see what I wrote.*

## Do we need it?

I said yes to the squares, and in the same message asked something else: am I making the app more complex? Do we really need two columns?

On the screen it was one extra row in a small panel, and it was off unless you chose it. But an option still has to be built, explained and kept working. Finding a word, keeping your place, resizing the window, writing a note: each needed one answer for scrolling and another for pages. When we took Pages out, about 400 lines of code went with it.

Apple Books already does two columns well. What LeafDesk is for is the other thing: reading with your own thoughts beside the words, where you can see them.

![One column of Walden with two highlighted passages, and the reader's notes in the margin level with each](/assets/one-column/margin.png)

*What we kept.*

## What is left

An EPUB has one layout. It scrolls from the first page to the last without stopping between chapters, and your notes sit in the margin. Only in a narrow window, where there is no room for a margin, do they fold in under the paragraph. If you read without writing much, you may miss the two columns.

Our watchword is simplicity. This time it cost something I liked. Thoreau says it on the same page, three times over: "Simplicity, simplicity, simplicity!"

<div class="ld-next"><p>LeafDesk is a Mac reader whose margin notes are Markdown files. <a href="/">See what it does</a></p><p><span>Next on the blog</span><br><a href="/blog/whats-out-there">What’s out there for reading and keeping books and papers</a></p></div>
