# Marketing strategy: LeafDesk first launch (winter 2026–27)

Channels: [channels.md](channels.md). Drafts: [drafts/](drafts/). Tasks: the marketing epic in Beads, `leaf-9la` (`bd show leaf-9la`). Product intent: [REQUIREMENTS.md](../../REQUIREMENTS.md). Voice: [docs/brand.md](../brand.md).

Status: draft for Rufus, 22 December 2026, revised after two critiques (a sceptical strategist and a reader from the primary audience). Nothing here has been posted. Every post, email and site change needs his yes.

## 1. Context

LeafDesk is a free, open-source reader for the Mac. It opens EPUB, PDF and Markdown books, and every highlight and margin note is saved as a Markdown file beside the book. The direction since 13 December is "a better iBooks": simple but powerful, with few options and none up front.

Why now: three weeks of building have produced something a stranger could use, and two essays that are worth reading whether or not you ever download the app. Nobody outside Rufus's circle knows it exists.

- **Done:** reading page with margin notes, library, find a work, find in the book, continuous scrolling, dark mode, Apple Books highlights import (run once, on Rufus's own library: 1,069 highlights in 45 books), notes that sync between Macs through the library's Git repository, the site, two essays ([What's out there](https://leafdesk.app/whats-out-there), [One column is enough](https://leafdesk.app/one-column-is-enough)).
- **Built but not proven:** Zotero import, tried only into a scratch folder.
- **In flight:** Mac signing (waiting on Apple enrolment, `leaf-m4n.2`); reading page polish (`leaf-fvd`).
- **Stuck or stale:**
  - The only download is v0.1.0 from 11 December. It has none of the last ten days' work (no Apple Books import, no find, no continuous scrolling). Releases are built only when a `v*` tag is pushed, and no tag has been pushed since. So the app people can download is much worse than the app Rufus runs.
  - That download is unsigned, so macOS blocks it on first open.
  - The social preview image and the README screenshot show the old blue highlight. The README still describes a "DataDeck / Serif" switch that is gone.
  - The home page leads with "where they already live" and gives Zotero a whole section. It does not mention Apple Books import, and its "Not yet" list is out of date.
  - The home page's sample of a notes file shows an older format and file name than the app writes now.
  - No iPhone app. Windows is parked. Mac only is the one sentence to use everywhere.
  - It cannot open books bought in Apple's store, which are protected. Their highlights come across; the book does not. The import has never been run on a library that has store books.
  - There is no stated way to write in, and no way to hear about a new version.
- **Assets on hand:**
  - GitHub repository, public: 0 stars, 0 watchers, no description or topics. The v0.1.0 Mac build has been downloaded 3 times.
  - The Flowershow site, at `leafdesk.app` since 23 December 2026.
  - Rufus's own accounts and lists (personal site, X, Life Itself newsletter). Sizes are not recorded here: to confirm with Rufus. These are for capture and a first nudge, not the main reach.

## 2. Goals

**Objective:** by the end of March 2027, a handful of strangers who read the way Rufus does are reading in LeafDesk and telling us what is missing, so the product is shaped by more than one reader. This is not a growth campaign. The vision still holds: it has to work really well for one person first.

Key results, by 31 March 2027. The first is the one that matters. The others have a floor (what the plan should produce with no luck) and a target (what it produces if one post travels).

1. **10 people Rufus does not know have written to say they read in it** (an issue, a reply, an email). Baseline: 0.
2. Downloads of the Mac build, counted across all releases: floor 75, target 300. Baseline: 3.
3. GitHub stars: floor 40, target 150. Baseline: 0.
4. 3 places we do not own link to it (a list, a newsletter, a blog). Baseline: 0.

*Counting:* downloads and stars from the GitHub API, weekly. Replies counted by hand in the epic's notes. Essay reads are left out as a key result because the site has no visit counts today; if Flowershow can give them, record them as a learning number. Why the floors are low: similar posts on the Obsidian forum had 79 to 358 views in a month, and readers posted to Hacker News mostly get under 10 points ([channels.md](channels.md)). The targets need a front page, and the plan does not depend on one.

Learning goals: which line of the pitch people repeat back; whether "notes as files" or "few options" pulls them in; how many have store-bought books and bounce; how many ask for iPhone. That last one is a count to record, not a commitment to build.

## 3. Audiences

Start from who gets real use from it today, on a Mac, with no phone app.

### Primary (about 70%): Obsidian users who read their own EPUBs and PDFs on a Mac

- **Who:** people who read nonfiction on a Mac from files they own (EPUBs without protection, and PDFs), highlight as they go, and keep their thinking in Obsidian or plain Markdown. Many use Apple Books for this today. They gather in the Obsidian forum and subreddit, and they have built at least five plugins whose only job is getting highlights out of Apple Books. People whose books are mostly bought in Apple's store are not this audience yet: LeafDesk can bring their highlights across but cannot open those books.
- **What they care about:** their highlights ending up somewhere they own, without a subscription or a plugin that breaks; a reading page that stays out of the way.
- **Hook:** "Think Apple Books, but your notes are plain files." Then: "Your margin notes are a Markdown file beside the book. There is nothing to export."
- **Likely objection:** "I read on my phone." Answer honestly: Mac only today. And say the useful thing, which no draft should hide: keep reading in Apple Books on the phone, and bring those highlights across on the Mac whenever you like. Running it again brings only what is new.
- **The question that decides a download:** "Is this another AI-made app that will vanish?" Answer before it is asked: who makes it, how, and that the notes are plain files that outlive it.
- **Second objection:** "Readest already does this." Answer: it does more, and that is the difference. Link the essay.

### Secondary (about 20%): people who build with plain text, local files and Rust

- **Who:** Hacker News readers, the "file over app" and local-first crowd, Rust and GPUI developers.
- **What they care about:** how it is made, where the data lives, and honest writing about trade-offs.
- **Hook:** the essays, not the app. "We built two-column pages one evening and took them out the same evening."
- **Likely objection:** "Another reader, and it is three weeks old." Answer: say so first. It is an early alpha built for one person, and here is what it does differently.

### Later (about 10%, mostly listening): researchers leaving Zotero

- **Who:** academics who use Zotero with Obsidian and find it heavy.
- **Why later:** the Zotero import has only been tried into a scratch folder, citation export is thin, and Zotero's forum is not a place to promote a replacement. Answer when asked; do not lead with it.

Not an audience now: Windows and Linux readers (parked), people who read mainly on a phone, Kindle owners, anyone who needs DRM.

## 4. Value proposition

**One line:** LeafDesk is a Mac reader for EPUB and PDF. Your margin notes are Markdown files beside the book.

**In conversation, and as the hook for the primary audience:** "Think Apple Books, but your notes are plain files." The reader from the primary audience picked this over every other line: four words say what it is, and the rest says what is different.

**A possible tagline, under the one line, never alone:** "Read in pencil."

No adjectives about ourselves. "Simple", "beautiful" and "calm" are what every vanished app said; show the screen and let the reader say it. "A better iBooks" stays the compass for product decisions, and is not a public headline: it invites a comparison on polish that a three-week-old app loses.

**Why it exists**, in two sentences that are true to the whole story and should be the same everywhere (Rufus to put in his own words): I wanted to leave Zotero, and I could never get my highlights out of Apple Books. I wanted my notes to be files next to the book. The public roadmap and vision still tell only the Zotero half, so a reader who clicks through meets a different story; see Appendix A.

What they get, each with its proof:

| Claim | Proof |
| --- | --- |
| Your notes are files you own | A screenshot of the notes page beside the book, open in Obsidian. "If LeafDesk disappeared tomorrow, you would lose nothing." |
| Few options, none up front | One screenshot of the whole Aa panel, which is all the settings there are. The one-column essay as the story behind it. |
| Your Apple Books highlights come with you | File ▸ Bring Apple Books Highlights Across: 1,069 highlights in 45 books on Rufus's library. Apple Books is only read, never changed, and it can be run again. |
| Notes sit in the margin, level with the line | The margin screenshot. |
| Fast and light | A book readable in about half a second; a search across 1,640 works in 20 to 40 ms, on one Mac. |
| Free, open source, no account | Apache 2.0, on GitHub. |

Why now: Apple Books has never had a real way to get highlights out. The fixes are Readwise, at $9.99 a month billed yearly, or free plugins that fail on particular books (two open bug reports on the main one in the last four months).

What every post must say, in the same words each time: Mac only (Apple silicon). Books without DRM only; a book bought in Apple's store brings its highlights but not the book. No iPhone app. Early.

Per audience: for the Obsidian readers, lead with the notes file in a vault. For developers, lead with how it is made and what it leaves out. For researchers, say plainly that the Zotero import has only been tried on a copy.

## 5. Messaging and channels

The shape of the story: I read in Apple Books and could not get my highlights out (why care). So I built a reader where the note is a text file beside the book (what it is). I looked hard at what exists first, and wrote it up (why trust this). Try it on a Mac, or just read the essay (what to do).

Principles:

- **Reply before you announce.** The cheapest way to "go places" is to answer a question that is already being asked, as a participant, saying it is yours only where it answers the question. It suits someone who does not like promoting, and it gives the account a history before the launch thread.
- **Essay first, download second.** Further-away audiences get the essay; the app is one line at the end. Only the Obsidian and ebook places get an app post.
- **Say the state before anyone else does.** Mac only, Apple silicon, early, built for one person.
- **One reader talking to another.** First person singular, plain, no launch language. Not "we": it is one person and his tools.
- **Vary the opening.** The regulars of these places overlap. The same first sentence in five posts reads as a campaign.
- **Disclose.** Every post says "I made this".
- **Answer for a day.** A post Rufus cannot answer comments on for a day is not posted that day.

**Shortlist for this run** (the full tables, with rules and checks, are in [channels.md](channels.md)):

| # | Channel | Segment | Format | Who | Stop rule |
|---|---|---|---|---|---|
| 1 | Eight to ten readers Rufus knows, by name | Primary | A short personal note with the download | Rufus sends | One reminder, then leave it |
| 2 | Three existing threads: two on the Obsidian forum, one on Mac Power Users Talk | Primary | A useful reply, saying it is his | Rufus, 30 minutes | No reply needed back; do not return to pitch |
| 3 | awesome-gpui, open-source-mac-os-apps, awesome-mac | Developers; Mac users | One pull request each | Agent prepares, Rufus says yes | One per list; never reopen |
| 4 | Obsidian forum, Workflows & Templates | Primary | One thread with a worked example in a vault | Rufus | Under 200 views and no replies in two weeks: stop |
| 5 | MobileRead, Self-Promotions | Ebook readers | One announcement thread | Rufus | One thread; bump only with a release |
| 6 | Local-First News | Developers | One line under Apps, by pull request | Agent prepares, Rufus says yes | Once |
| 7 | This Week in Obsidian | Primary | A short note to the author | Rufus sends | One note |
| 8 | Show HN (optional) | Developers | Repository link, first comment in Rufus's own words | Rufus | One post, a week after the forum thread, only if he wants that day |
| 9 | r/macapps and r/ObsidianMD (optional) | Primary; Mac users | A comment in the monthly or weekly thread | Rufus, ten minutes, after reading the rules | Skip if the rules or karma make it awkward |

Three things the channel research changed, all in [channels.md](channels.md): Hacker News asks for the maker's own words, so that draft is an outline, and it is the least-fit audience and the likeliest zero, so it is optional and no target depends on it; the Obsidian forum requires an app post to show how it works with Obsidian and to say whether it is AI-made; and Reddit could not be read by machine, so its rules must be checked by hand before any post there.

Rufus asked how he would "go places". The answer is that he does not have to find them or write for them: each place above has a draft in [drafts/](drafts/) that follows its rules, and an agent prepares everything up to the moment of posting. His part is to read, change what does not sound like him, post, and answer.

## 6. Budget

- **Rufus:** three to four working days in all, over ten weeks. That is more than the two first guessed, and it is the honest figure:
  - one sitting of about two hours to approve all of stage 0 at once (site, image, release, repository text)
  - about two hours to choose and write to eight to ten readers, and 30 minutes replying in three threads
  - writing his own "why" and his own answer on AI, an hour
  - four posting days at an hour each, plus the replies that follow, about a day in all
  - half a day more if he does the optional Hacker News post
- **Agents:** site changes, images, the release, drafts, pull requests, and the weekly count. No limit that matters.
- **Money:** Apple Developer Program, US$99 a year (already planned). `leafdesk.app`, about US$15 a year, if Rufus wants it. Nothing else.
- **Window:** 22 December 2026 to 31 March 2027.

If there are only two days: do the readers, the three replies, the Obsidian thread and the three list pull requests, and stop.

Not doing, and why:

- **Product Hunt, for now.** It is free, but the app should be more mature first: signed, with the first readers' fixes in. Look again in March or April 2027 ([details](channels.md#product-hunt)).
- **Press and YouTube pitches** (MacStories, How-To Geek, 9to5Mac, the Obsidian YouTubers). Not for a first version. They are recorded in the channel list for a later run.
- **Paid ads, a Discord, a newsletter of our own.** Nothing to sustain them yet.
- **Zotero's forum and r/Zotero.** Secondary audience, and bad manners.
- **Windows and Linux communities.** Parked platforms.
- **A launch video.** A 20-second screen recording is enough.

## 7. Risks

| Risk | Response |
| --- | --- |
| A stranger downloads v0.1.0 and meets a blocked, three-week-old app | No app post goes out until a current release is tagged. Stage 2 waits for the signed build. |
| Apple enrolment drags on | Stage 1 does not need it. If there is no signed build by 16 February 2027, do the list pull requests and the replies only, and hold the announcement threads until there is one. |
| A reader with store-bought books downloads it and finds they will not open | Every post says "books without DRM". The import is tested on a library with store books before stage 2. |
| It reads as one more AI-made app | Rufus's own plain account of how it is made goes on the site and in each post. The published essay says "we" and "in the same message", which gives it away without saying it; say it outright instead. |
| "Why not Readest?" is the top comment | Welcome it. The essay already answers it fairly. Never knock Readest. |
| "No iPhone, no use" | Say it first, in every post. Count how often it comes up: that is the evidence for the iPhone work. |
| A post is removed as self-promotion | Each draft follows that place's quoted rule. Where the rule is unclear, ask the moderators first. One post per place. |
| It gets more attention than an alpha can bear | Unlikely, and a good problem. The home page says "early alpha" and the issue tracker is open. |
| The plan grows instead of the posting | The calendar has four posting days and one optional one. After each, count; do not add research. |
| Nobody writes in, because nobody knows where | Every post and the app name one place to write (GitHub issues, and an address Rufus chooses). |
| People try it once and never hear of it again | The app changes weekly. One light way to hear about new versions before stage 2: a notice in the app, or a sign-up on a newsletter tool Rufus already has. |
| Bugs found in public | Stage 1 sends eight to ten friendly readers through it first. |

## 8. Calendar

Three stages. Dates assume Rufus's yes at each gate; stage 2's date moves with the signed build.

| Date | Piece | Channel | Owner | Status |
|---|---|---|---|---|
| **Stage 0: get ready**, by Fri 8 Jan 2027 | | | | |
| | Tag v0.2.0 so the download is current | GitHub releases | Agent, Rufus's yes | To do |
| | Site, social image, README and repository text, prepared on a branch for one review sitting | Site, GitHub | Agent, then Rufus | To do |
| | A place to write in, and a way to hear about new versions | App, site | Agent, Rufus chooses | To do |
| | Run the Apple Books import on a library that has store-bought books | n/a | Agent, with someone's library | To do |
| | Rufus writes his "why" and his answer on AI; names eight to ten readers; decides the name and domain | n/a | Rufus | To do |
| **Stage 1: quiet start**, 12 to 22 Jan 2027 | | | | |
| Tue 12 Jan | Note to eight to ten readers ([draft](drafts/01-note-to-readers.md)) | Email or message | Rufus | Drafted |
| Tue 12 Jan | Pull request to awesome-gpui ([draft](drafts/06-listings.md)) | GitHub | Agent, Rufus's yes | Drafted |
| Thu 14 Jan | Replies in three existing threads ([notes](drafts/02-replies-and-essay-posts.md)) | Obsidian forum, MPU Talk | Rufus | Notes |
| Tue 19 Jan | "What's out there", and "One column is enough" a few days later ([draft](drafts/02-replies-and-essay-posts.md)) | Rufus's own accounts | Rufus | Drafted |
| Fri 22 Jan | Fix what the readers found | n/a | Agent | n/a |
| **Gate:** a signed build opens cleanly on a Mac that has never seen it, and at least three of the stage 1 readers opened it a second time | | | | |
| **Stage 2: launch**, target week of 9 Feb 2027 | | | | |
| Tue 9 Feb | Obsidian forum thread ([draft](drafts/03-obsidian-forum.md)) | Obsidian forum | Rufus | Drafted |
| Wed 10 Feb | MobileRead thread ([draft](drafts/05-mobileread-and-reddit.md)); pull requests to the two Mac lists and Local-First News ([draft](drafts/06-listings.md)) | MobileRead, GitHub | Rufus; agent | Drafted |
| Tue 16 Feb | Note to This Week in Obsidian ([draft](drafts/07-notes-to-editors.md)) | Message | Rufus | Drafted |
| Tue 16 or Wed 17 Feb, optional | Show HN ([outline](drafts/04-show-hn.md)), after fixing what the forum found | Hacker News | Rufus | Outline |
| Any day that week, optional | Comment in the r/macapps and r/ObsidianMD threads ([draft](drafts/05-mobileread-and-reddit.md)) | Reddit | Rufus | Drafted, rules unchecked |
| Weekly from 16 Feb | Count downloads, stars and replies; log them | Beads epic notes | Agent | n/a |
| Wed 31 Mar | Fill in Results | This file | Agent, Rufus | n/a |

The readiness gate, asked honestly today: is it simple (yes, that is the point), lovable (the reading page and margin notes are; the first open of an unsigned build is not), complete (no: the download is three weeks behind and the site shows stubs)? Stage 0 exists to turn the last two into yes. If the second gate fails, because the readers did not come back, do not launch: find out why first. If stage 2 slips twice, cut it to the Obsidian thread and the list pull requests and go.

## 9. Results (fill in at the end)

- The outcome against the five key results.
- What each channel produced (visits, downloads, replies).
- What we learned, and what to do differently next time.

## Appendix A: what the site should add

All of these are site changes, so each needs Rufus's yes before it is pushed. Prepare them together on a branch so he can approve them in one sitting.

Before launch:

1. **A new social preview image.** 1200 by 630, from a real screenshot of the reading page with the yellow highlight and a margin note. Replaces `site/reader.jpg`, which shows the old blue. Also set as the GitHub repository's social preview.
2. **A home page that leads with the reader.** What a reader from the primary audience said it would take to download:
   - The one line from section 4 as the headline.
   - A real screenshot of the window, and the same note open in Obsidian, in place of the drawn window.
   - Apple Books highlights as the second section, with the real count, what happens to store-bought books, and that it can be run again.
   - The notes sample corrected: it shows an older format and the name `leafdesk-notes.md`, where the app writes `book.epub.notes.md` and a small locator file beside it.
   - Zotero moved down and shortened. It is a third of the page and most of this audience does not use it.
   - One warning before the button, not three ("early alpha", "0.1.0", "not notarised").
   - "Not yet" brought up to date, with iPhone and store-bought books in it.
   - A plain line on who makes it, how, and since when.
3. **A download page of its own** (`/download`): the button, what you need (Apple silicon, macOS 15, books without DRM), what is new in this version, what is missing, and how to build from source.
4. **The essays in the navigation**, on a writing page. They are what stage 1 shares and they cannot be found from the home page today.
5. **One place to write in**, named on the home page and the download page.
6. **The story told the same way everywhere.** The vision, roadmap and story pages say this is built to replace Zotero for one person. The posts say Apple Books. Both are true; one added paragraph on the story page would join them. In "One column is enough", "we" and "in the same message" show an AI at work without saying so: add a sentence that says it.
7. **Off the site but the same job:** the GitHub repository's description, topics and website link (all empty today), and a README that matches the app (new screenshot, the DataDeck paragraph removed).

After launch, if it is worth it: a what's new page built from `changelog/`, a feed, and visit counts if Flowershow offers them.

A custom domain belongs here too: see Appendix B.

## Appendix B: the name and the address

Rufus asked on 22 December 2026 whether the name stays and what the address is.

**Decided 23 December 2026:** the name stays LeafDesk, and the site is at `https://leafdesk.app`. The reasoning below is kept for the record.

**Recommendation: keep LeafDesk, and register `leafdesk.app`.** It was unregistered when checked on 22 December 2026 (so were `leafdesk.dev` and, less reliably, `leafdesk.io`; `.com` and `.org` are taken). No clash was found on 10 December, though a Mac reader called "Leaf" and an Obsidian plugin called "Leaf Reader" turned up in search results on 22 December and should be looked at before paying for the domain. The repository, command, app bundle and site already use the name, and a launch is the worst moment to pay for a rename. It can still change later: an alpha with 3 downloads has nothing to lose.

**If a better name is wanted, decide before stage 2**, because after a public launch the name starts to cost something. A quick look for names that fit "a reader with your notes in the margin":

| Name | Sense | `.app` | `.com` | View |
| --- | --- | --- | --- | --- |
| LeafDesk | A leaf of a book on a desk | Free | Taken | Keep. Harmless and available. Sounds a little like help-desk software. |
| Apostil | An old word for a note in the margin | Free | Taken | The only real word found with a free `.app`. Obscure; also the name of a document-legalisation stamp (apostille). |
| Read in Pencil | Reading with a pencil in hand | Free | Free | Says what it is for. Long for an app name; better as a tagline. |
| Carrel, Postil | From the 10 December brand note | Taken | Taken | No better than before. |
| Verso, Recto, Quire, Lectio, Marginal, Sidenotes, Commonplace, Pagemark, Underline, Wellread, Dogear | Bookish single words | Taken | Taken | All gone. |

Domain checks were made against the registries' own records on 22 December 2026. No App Store or trademark search was done. "Read in pencil" is worth keeping as a line whatever the name: "LeafDesk: read in pencil."

## Appendix C: why downloads are stale

The release workflow (`.github/workflows/release.yml`) runs only when a tag starting with `v` is pushed, or when started by hand. The only tag is `v0.1.0`, from 11 December 2026, and the version in `Cargo.toml` is still 0.1.0. So nothing new has been built for download since then. That run also shows as failed because the parked Windows job fails, though the Mac and Linux builds were published.

The fix is small and is filed in the marketing epic: bump the version and tag `v0.2.0` now, then make releases routine (tag whenever the version in `Cargo.toml` changes on main, and stop the Windows job from marking the run as failed).
