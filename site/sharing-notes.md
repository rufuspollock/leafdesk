---
title: "You can share a line from a book. Can you share your notes on it?"
description: "What Kindle, Apple Books, Readwise, Glasp, Hypothesis, BookFusion and Readest let you share of your highlights and notes, and the gap I want LeafDesk to fill."
date: 2026-12-24
authors:
  - rufus-pollock
---


I write notes as I read, and then want to send them to someone. One line is easy. A whole book's worth is not: I end up finding a file, tidying it and typing in the title and page numbers. So I looked at what reading tools offer. I am building one, [LeafDesk](/), so weigh what I say with that in mind.

I have not tried these sharing features hands-on. This comes from help pages, project pages, one blog report and user forums, checked in December 2026, some of it only through search results.

## Sending a quote

**Kindle.** In 2020 the Kindle iOS app added [quote images with the author and title](https://blog.the-ebook-reader.com/2020/01/16/kindle-ios-app-adds-option-to-turn-quotes-into-images-for-sharing/). A reader commented in 2022 that sharing sent only the cover; I do not know how it behaves now. Going by search results, you can also [export a book's notebook by email](https://help.goodreads.com/s/article/000001752). In 2017 Goodreads announced that you could [make chosen Kindle notes visible](https://www.goodreads.com/blog/show/1084) on a page where friends can comment. They start out private.

What it does not do for me: Readwise reports that publishers set export limits, [often 10 to 20 percent of a book](https://docs.readwise.io/readwise/docs/importing-highlights/kindle), and highlights past the limit get cut off. The Goodreads route is for Kindle books only, needs a linked account and, as announced, worked in only some Amazon stores.

**Apple Books.** You can [send a selection or a note through the Mac's Share menu](https://support.apple.com/guide/books/share-book-quotes-notes-and-more-ibks3b8c08a0/mac). Apple says quote sharing is only available in the US and stops at 200 words. A user on the PopClip forum shows [copied text arriving with the title, author, a store link and a copyright notice](https://forum.popclip.app/t/is-there-any-way-to-make-popclip-work-in-apple-books/1252). I found no built-in way to export all of a book's highlights.

## Publishing a page

**Readwise.** Readwise can turn a highlight into [an image](https://docs.readwise.io/reader/docs/faqs/sharing). Its Reader app can also publish a document, with your highlights and notes, at a public link that you enable and can disable again. This is very close to what I want. But the same page says public links are not available for EPUBs and PDFs you upload, for privacy reasons. So it does not cover the books you own as files.

**Glasp.** Glasp is a social highlighter built around web pages. Going by search results from its own site, [web highlights are public on your profile by default](https://glasp.co/support), while [Kindle imports start private](https://glasp.co/posts/how-to-highlight-privately-on-glasp). I could not load those pages to check, or see what a visitor without an account gets.

## Annotating together

**Hypothesis.** Every annotation gets its own link. [Annotations are public by default and anyone can read public ones without logging in](https://web.hypothes.is/help/who-can-see-my-annotations-in-the-web-app/), though plain highlights stay private. Groups let a class or team share a layer of notes, and it can [match notes across copies of the same PDF](https://web.hypothes.is/help/annotating-locally-saved-pdfs/).

What it does not do for me: it lives in the web browser, so a PDF on your computer has to be opened there. It is not an ebook reader.

**BookFusion** takes your own files and, according to [its help pages](https://support.bookfusion.com/hc/en-us/articles/5890539504013-Update-Visibility-for-a-Highlight-or-Note) as they appear in search, lets you choose who sees each highlight and copy a link to it. I could not confirm that it makes public pages.

## The closest: Readest

Readest is an open-source ebook reader and does a lot of this well. Its [documentation](https://readest.com/docs/reading) describes quote cards you can style, an export of all your highlights and notes as Markdown, and a way to share a book through a link that expires after one, three or seven days. The quote cards, [added in October](https://github.com/readest/readest/pull/6701), can carry a QR code back to the passage.

What I did not find in its documentation is a lasting, public page of one reader's notes on a book.

## The gap

If you want to send one good line, you have several options. What I did not find is a tool that gives me a lasting web page of my notes on an EPUB or PDF that anyone can read without an account, and that I can take down again. I may have missed one.

You can do this by hand. LeafDesk saves your highlights and notes as a plain Markdown page beside the book (plus a small file that remembers where each one belongs), so you could publish that page with Obsidian Publish or Flowershow. What I want is to skip the finding, tidying and adding of title, author and page.

LeafDesk is an early alpha, and **the shared page does not exist yet.** The plan is this. Choose Share on a note, or on a book's notes, and get a link. The page shows each quote, your comment, the book, the author, where in the book it is, and a way to get the book. Only your highlights and their comments go out, not the other things you wrote on your notes page. Nothing is published unless you click. Unshare removes the page, though it cannot recall copies people have already made.

The first version will have limits. The page will live on your own site on [Flowershow](https://flowershow.app), a Markdown publishing service that I have a hand in. You will need a Flowershow account, and the first share will take some setting up. The page will be unlisted, not private: anyone with the link can read it, and someone who looks hard may find it without one. And the books need to be free of DRM.

## What about copyright?

This is not legal advice.

Kindle's export limits and Apple's 200 words are product rules. They are not the law, and staying under them does not by itself make a quotation lawful.

In the US, fair use is weighed case by case, and the Copyright Office says there is [no formula or fixed percentage](https://www.copyright.gov/fair-use/more-info.html). In the UK, the law allows [quotation from a work that has been made available to the public](https://www.legislation.gov.uk/ukpga/1988/48/section/30) if the use is fair, takes no more than the purpose needs, and acknowledges the source (unless that is impossible). Other countries have their own rules.

My own reading: a few quotes with your comments on them are much easier to defend than a long dump of highlights with nothing added. And every quote should carry its source.

If you share notes from your reading some other way, or I have got one of these tools wrong, I would like to hear.

<div class="ld-next"><p>LeafDesk is a Mac reader whose margin notes are Markdown files. <a href="/">See what it does</a></p><p><span>Next in Writing</span><br><a href="/one-column-is-enough">One column is enough</a></p></div>
