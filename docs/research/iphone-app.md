# An iPhone and iPad Leafdesk

Research and recommendation, 18 December 2026. Question: how would Rufus build an iPhone (and iPad) app that reads his Leafdesk library and stays in step with the desktop app? This is a recommendation and a plan, not a build. Tasks are in Beads under the epic `leaf-42u`. A draft was critiqued by a separate reviewer, who tested the merge behaviour in a scratch repository; the findings changed the recommendation and are folded in below.

## The recommendation in brief

- **A native iPhone app that reuses the desktop's reading page and its Rust engine.** The desktop already shows books in an Apple web view running its own page script. The phone app wraps that same page in a native SwiftUI shell, and calls the desktop's Rust code (library, notes format, sync) compiled for iOS. Highlights then land in exactly the same place on both devices, and the themes come for free. GPUI, the desktop's interface toolkit, does not run on iOS.
- **Sync the same two things the desktop uses: the library's Git repository for records and notes, and Google Drive for the book files.** The phone keeps its own copy of the repository. Book files come down when opened and are checked against the fingerprint in each record. No iCloud, no Leafdesk account.
- **How two devices merge notes is fixed first, on the desktop.** Git's "union" merge could bring back a deleted highlight and move your place back to a stale position, between two Macs as much as with a phone. Fixed on 18 December 2026 (`leaf-42u.1`): Leafdesk now reads the merged files with that in mind.
- **Ship in two steps.** First a read-only phone app in about three weeks: see the library, read, see your highlights, keep your place on the phone. Then writing: highlights and notes that sync both ways. The full first version is more like ten to fourteen weeks for one person working with agents.
- **It can start before the Apple enrolment lands.** A free Apple ID puts it on Rufus's phone, but the install lapses every 7 days and has to be redone from Xcode on the Mac. TestFlight and longer installs wait for the Datopian enrolment (Beads `leaf-m4n.2`).

## What the library is, as the phone will see it

Checked on Rufus's Mac on 18 December 2026:

- `~/.leafdesk/library` is a Git repository with a private GitHub remote. It holds 3,950 files under `sources/` (about 18 MB: one Markdown record per work, plus notes) and 402 collections. The Git history is 5.7 MB. A full copy fits easily on a phone.
- Each record has YAML front matter: title, collections, `attachment: ../files/<name>.pdf`, and for stored files `attachment_sha256` (a fingerprint of the file) and `attachment_size`.
- A book's notes are two files beside its record: `<name>.notes.md`, the page you read and edit, and `<name>.notes.jsonl`, one line per highlight saying where it is, plus a line with the reading position ([docs/notes-format.md](../notes-format.md)). The repository's `.gitattributes` tells Git to merge both with its "union" rule.
- The book files are in Google Drive under `leafdesk/files`, reached through rclone. On the Mac, `files/` is a cache: a work is fetched when opened. About 150 MB is cached today.
- The desktop does not commit, pull or push the library itself. Rufus runs Git by hand ([docs/library-and-sync.md](../library-and-sync.md)).

## 1. What the phone app must do first

The bar is "a better iBooks" and "simple before complete" ([REQUIREMENTS.md](../../REQUIREMENTS.md)). Apple Books on the phone opens to what you were reading and its sync is invisible. The requirement already written for the phone: "Resume the same reading position and annotate offline. Independent notes made on two devices should both survive reconciliation."

**Step one, read-only (about three weeks).**

1. **See the library.** The desktop's Home: continue the last book, the few books last opened, pinned collections, a search box over titles and authors, the full list one tap away.
2. **Read EPUB and PDF** in the desktop's reading page, with its themes and text size. A book not yet on the phone opens at once with download progress.
3. **See your highlights and notes** from the Mac, in place and in a list.
4. **Keep your place on the phone.** Position is kept locally; nothing is written back yet.
5. **Download for offline**: mark a book or a collection to keep on the phone, and a small "last synced" line that turns into a plain message when sync fails.

This tests the things most likely to disappoint (how reading feels on the phone, the Google sign-in, whether desktop highlights show correctly) before any code can lose a note.

**Step two, writing (the rest of the first version).**

6. **Highlight and note in EPUBs**, saved to the same `notes.md` page the desktop writes, so they open in Obsidian.
7. **Position follows you** between phone and Mac, and never jumps backwards without asking (KOReader's rule).
8. **Works offline**; changes go up the next time the app is open on a network.

Left out of the first version: highlighting PDFs (they can be read, and existing highlights shown), adding or importing books, Zotero, editing collections, search inside books, Markdown books, margin notes beside the text (a sheet on the phone), iPad-specific layout, and settings. The iPad runs the phone app; a wider layout comes later.

A cheaper stopgap already in Beads is to read on the phone with Readest against the same files and bring its highlights back (`leaf-t0b.9`). It does not keep the notes format and needs a paid Readest tier to use your own storage ([landscape](landscape.md)), so it is a bridge, not an answer.

## 2. Sync

### The options

| Option | Keeps plain files | Offline | Two devices editing one book | Works with a Windows desktop later | Needs the paid Apple account |
| --- | --- | --- | --- | --- | --- |
| **Git (records and notes)** | Yes: the same repository | Full local copy | Union merge, read with care by the shared code (see below) | Yes | No |
| **Google Drive (books)** | Yes: the files already there | App's own cache | Books are not edited | Yes | No |
| iCloud Drive folder | Yes | Good, but iCloud evicts files | Conflict copies to resolve | Poor | Yes |
| CloudKit (Apple's database) | No | Good | You write the merge | Only through Apple's web service | Yes |
| Syncthing (Möbius Sync on iOS) | Yes | Good | Conflict files | Yes | No |
| A small server of our own | Optional | App's own cache | You design it | Yes | No |

**Git for records and notes.** The case for Git on the phone is that there is then one sync, written once in the shared Rust code, proven on two Macs before the phone uses it, and the library stays an ordinary repository Rufus can inspect. The phone keeps its own copy and syncs when the app opens, a few seconds after a note is saved, and when the app goes to the background. The Rust `git2` library wraps libgit2, which Working Copy, the best-known iOS Git app, is built on ([Working Copy](https://apps.apple.com/gb/app/working-copy/id896694807)); the pure-Rust `gitoxide` is the alternative if it builds more easily for iOS. Neither was tried in the spike. Setting up means pasting a GitHub access token limited to the one repository; it is kept in the phone's keychain. That is a one-off wart worth accepting.

**Google Drive for the books.** The files are already there, and Drive reports a SHA-256 fingerprint for each file ([files resource](https://developers.google.com/workspace/drive/api/reference/rest/v3/files)), the same one the desktop writes into records, so the phone can check every download. The catch is Google's permission rules. The narrow permission that needs no review only sees files the app itself created or that you pick one by one, so it cannot see the folder rclone filled. Reading that folder needs the broader read-only permission, which Google restricts ([scopes](https://developers.google.com/workspace/drive/api/guides/api-specific-auth)). For one person that works with his own Google project and himself as a test user, but Google says sign-ins for apps in testing lapse after 7 days ([OAuth expiry](https://developers.google.com/identity/protocols/oauth2#expiration)). Publishing the project without Google's review may avoid that, with an "unverified app" warning; that is untested. The alternative is Cloudflare R2, which the desktop already speaks to ([docs/library-and-sync.md](../library-and-sync.md)): the phone would fetch with a key in its keychain and no Google sign-in, but the master copy of the files would move from Drive to R2.

**Why not iCloud.** It is what Apple Books uses and it syncs well ([Apple support](https://support.apple.com/en-au/118661)). But it needs the paid Apple account, so it cannot start now; Git repositories inside iCloud Drive break as iCloud evicts files inside `.git` ([report](https://discussions.apple.com/thread/256182335); [write-up](https://dev.to/architchandra/a-side-effect-of-storing-a-git-repository-in-icloud-drive-7ed)), so records would need a second sync beside Git; and Obsidian warns that iCloud Drive on Windows "may lead to file duplication or corruption" ([Obsidian help](https://obsidian.md/help/Getting+started/Sync+your+notes+across+devices)). It stays a possible later home for the book files alone.

**Why not CloudKit, a server or Syncthing.** CloudKit keeps records in Apple's database, not files. A server is more to build and run, and brings the account the vision rules out. Syncthing on iOS only runs while the app is open or briefly after ([Möbius Sync FAQ](https://mobiussync.com/faq)).

### Conflicts: the same book annotated on both

**The union rule was not safe enough on its own; fixed on 18 December 2026.** Git's union merge keeps every line from both sides wherever the two sides changed nearby lines. Tested on 18 December 2026 in a scratch repository with the library's own `.gitattributes`:

- One device deletes the last highlight while the other adds a new one: the deleted highlight comes back.
- One device deletes a highlight while the other only moves on in the book: the merged locator file holds both position lines, with the stale one second. The reader takes the later line ([src/notes.rs](../../src/notes.rs), "The later line wins"), so your place jumps back to where the other device was.

So the position line, which changes almost every session, made collisions routine, between two Macs as much as with a phone.

**The fix, done on 18 December 2026 (Beads `leaf-42u.1`): read the merged files with union in mind.** A first idea was a merge driver that compares the files note by note, but a custom driver needs setting up in each copy of the repository, and without it Git falls back to conflict markers, which is worse than union for a hand-run `git pull`. So union stays, and Leafdesk reads what it produces correctly. Removing a highlight in the app leaves a small "removed" line in the locator file that beats any copy of the highlight a merge brings back, and the next save tidies the page. The reading position carries the time it was set, changed only when the position moves, and the newest wins. Both lines are ones an older Leafdesk keeps without complaint, and libgit2's built-in union driver gives the phone the same result. Tests merge with real Git and reproduce both cases ([docs/notes-format.md](../notes-format.md), Two devices). Still to do on the phone: never jump backwards without asking.

**Other cases the sync must handle**, each a short test:

- An app killed during a merge leaves Git's lock or half-merge files; the app clears them at launch and retries.
- If the remote history is rewritten, local notes go to a rescue branch and the app takes a fresh copy. It never forces.
- An interrupted push is safe: Git updates the remote all at once or not at all.
- A phone offline for weeks merges like any other; removal lines and position times do not care how far apart the two sides are.
- Format changes: an older build reading a newer notes format must leave unknown fields alone, not refuse the file or strip them. Today `notes::compose` rewrites the position line from its own fields, so new position fields would be lost by an old desktop.
- The desktop's own side: an open book must pick up notes pulled in while it is open, and must not overwrite a pulled position with its next save; automatic commits must cover only notes and records Leafdesk wrote, not half-finished hand edits or imports; and a record renamed on the Mac while the phone adds notes under the old name must not split a book's notes.

### How the others do it

- **Apple Books** syncs position, highlights, notes and collections through iCloud ([Apple support](https://support.apple.com/en-au/118661)). Seamless, but the data stays in Apple's store; getting highlights out is the complaint ([landscape](landscape.md)).
- **Readest** syncs books, progress and notes through its own account (a Supabase backend, per its dependencies and a developer comment, not confirmed in code), or through your own storage on a paid tier ([sync docs](https://readest.com/docs/sync#how-it-works); [README](https://github.com/readest/readest)). Its conflict rules were not found.
- **Obsidian Sync** merges Markdown with diff-match-patch and takes the newest version of other files ([troubleshooting](https://obsidian.md/help/sync/troubleshoot)). Obsidian supports iCloud on Apple devices, calls Git through Working Copy possible but unofficial, and warns against mixing sync services ([sync options](https://obsidian.md/help/Getting+started/Sync+your+notes+across+devices)).
- **KOReader** syncs position only, through a small self-hostable server; on a conflict it asks, and by default never jumps backwards ([kosync plugin](https://raw.githubusercontent.com/koreader/koreader/master/plugins/kosync.koplugin/main.lua); [server](https://raw.githubusercontent.com/koreader/koreader-sync-server/master/README.md)). Highlights stay in a file per book ([wiki](https://github.com/koreader/koreader/wiki/Progress-sync)).

## 3. App stack

| Option | Feel on iOS | Reuse of desktop code | Highlights land in the same place | Main risk |
| --- | --- | --- | --- | --- |
| **SwiftUI shell + the desktop's reading page in a web view + shared Rust code** | Good; scrolling as on the desktop, page turns to be added | Highest: engine and reading page | Yes, same code on both | Page-turn feel; adapting a desktop page to touch |
| SwiftUI + Readium (EPUB) + PDFKit + shared Rust code | Best out of the box | Engine only | Must be translated, with risk | Locator mismatch |
| Tauri 2 mobile + foliate-js (Readest's route) | Web-page grade | Engine | Must be translated | Tauri's mobile tooling |
| GPUI on iOS | Unknown | All, in theory | Yes | No upstream support |

**Why the desktop's own reading page.** The desktop places a highlight by counting characters through the chapter as its page shows it: after its own clean-up of the book's HTML (`markup::clean`), after its page script rewrites footnotes, and with empty chapters dropped, so its chapter number is not the book's own spine number ([src/book/epub.rs](../../src/book/epub.rs), [src/reader/page.js](../../src/reader/page.js)). Any other reader renders the original files and counts differently, so every highlight would have to be translated between two systems, the hardest and least visible part of the whole app. Running the same page on the phone removes the problem. Apple's web view on iOS gives native touch selection, and the page already listens for selection changes. What the page lacks is phone layout and page-by-page turning; the desktop's reading page scrolls. Scrolling is a fine start; turning pages can follow.

**Readium remains the fallback.** BSD-licensed, maintained (3.11 in October 2026, 4.0 in alpha), draws EPUB highlights, and Thorium Reader's iOS app is built on it ([swift-toolkit](https://github.com/readium/swift-toolkit); [changelog](https://raw.githubusercontent.com/readium/swift-toolkit/develop/CHANGELOG.md); [Thorium](https://apps.apple.com/app/id6745025189)). Its locator carries the same quote, before and after text the desktop stores ([Readium locators](https://readium.org/architecture/models/locators/)), but its position is a fraction through the original chapter, not the desktop's character count. If the desktop page feels poor on the phone after step one, Readium is where to go, with that translation cost.

**PDF.** The desktop gets each PDF page's image and text from Apple's PDFKit, through a small Objective-C file (`src/book/pdf.m`) written for the Mac. PDFKit exists on iOS, so that file needs porting from Mac image calls to iPhone ones. It must not be swapped for a different text extractor: PDF highlights are character counts into PDFKit's text, and another extractor would count differently.

**GPUI cannot run on iOS today.** A pull request adding iOS support to Zed's GPUI was closed unmerged on 12 December 2025, with the on-screen keyboard still a stub ([zed#43655](https://github.com/zed-industries/zed/pull/43655)). A community crate, `gpui-mobile`, calls itself early ([README](https://docs.rs/crate/gpui-mobile/0.1.0/source/README.md)).

**What to share from Rust.** Mozilla's UniFFI generates the Swift side of the bridge; Firefox for iOS and Bitwarden ship with it ([uniffi-rs](https://github.com/mozilla/uniffi-rs); [application-services](https://github.com/mozilla/application-services); [Bitwarden sdk](https://github.com/bitwarden/sdk-internal)).

- Share: reading records and collections, the library index, the notes page and locator file with their merge rules, Git sync, fetching files with fingerprint checks, and the chapter HTML the reading page shows.
- Write natively: the shell and its screens, Google sign-in, the keychain, downloads in the background, and the PDF bridge for iOS.
- Leave out of the phone build: the desktop's GPUI screens, Zotero and Apple Books import, adding books.

### The spike: does the engine build for iOS?

It compiles and links. On 18 December 2026 a scratch crate took the desktop's engine modules unchanged (`book`, `store`, `notes` and the library's `capture`, `identifiers`, `covers` and `index`), with the same dependencies minus GPUI, and built them in release for iPhone (`aarch64-apple-ios`) and the iPhone simulator in under a minute each, SQLite included. A small exported function calling `notes::load` linked into a Swift program for the simulator. Not proven: that it runs (the iOS simulator is not installed on this Mac), and nothing of Git, UniFFI or the reading page. Learnt:

- The engine modules use nothing from GPUI, but they share one crate with the screens and refer to each other through `crate::library::capture`, so splitting out a `leafdesk-core` crate is a small refactor. The only shim needed was the data folder.
- On iOS the PDF code falls back to a different text extractor, which is wrong for highlights (see PDF above).
- The unstripped library is 54 MB and the test program 23 MB; real app size should be checked once it is stripped.

## 4. Shipping

- **On Rufus's own phone, now, for free.** A free Apple ID in Xcode installs on up to 3 devices; the install lapses after 7 days and must be redone from Xcode with the phone connected ([Apple: compare memberships](https://developer.apple.com/support/compare-memberships/)). For daily reading that weekly chore is a real cost. iCloud and push are not available to a free team ([Apple forums](https://developer.apple.com/forums/thread/855896)); this design uses neither. The phone needs Developer Mode switched on once.
- **With the paid account (the Datopian enrolment).** Installs last a year. TestFlight takes up to 100 internal testers and builds last 90 days, so updates arrive through the TestFlight app ([TestFlight overview](https://developer.apple.com/help/app-store-connect/test-a-beta-version/testflight-overview)). An organisation account shows the company's legal name as the seller ([enrolment](https://developer.apple.com/support/enrollment/)). Rufus needs access to certificates in Datopian's team to sign builds ([roles](https://developer.apple.com/help/account/manage-your-team/roles/)).
- **The App Store.** Nothing in an app that reads your own files is a problem. Apple requires Sign in with Apple only when another sign-in is the app's main account; signing in to Google Drive just to fetch files is probably not that, but it is untested ([review guidelines](https://developer.apple.com/app-store/review/guidelines/)). Any public release needs Rufus's separate go-ahead.

So the enrolment does not block building or using the app; it blocks comfortable updates and any public release.

## 5. Effort and risks

| Piece | Rough size |
| --- | --- |
| **Step zero, desktop:** safe merging of notes and automatic sync of the library on the Mac (both done 18 December 2026) | done |
| **Step one, read-only phone:** split out `leafdesk-core`, the Swift bridge, Git copy and pull, Drive sign-in and fetch, Home, the reading page in a native shell, offline books, sync status | about 3 weeks |
| **Step two, writing:** highlight and note, two-way sync on the phone, position that follows, failure recovery | 3–4 weeks |
| Living with it, polish, page turns, iPad basics | 2–4 weeks |

Ten to fourteen weeks in all. Step zero is worth doing whatever happens to the phone; its merge fix already helps two Macs. Steps zero and one can partly overlap, since step one writes nothing.

The hardest parts, in order:

1. **Never losing or resurrecting a note across devices.** The merge rules (done for two Macs), their tests on the phone, and the desktop picking up changes while a book is open.
2. **Reading that feels good on a phone.** The desktop page must be adapted to touch and small screens; if it feels poor, Readium is the fallback at the cost of translating highlights.
3. **Git on a phone.** Building it for iOS, secure connections, and an app the system may suspend halfway through a sync.
4. **Google's permission rules.** A weekly sign-in would be irritating; R2 is the way out.
5. **PDF on iOS.** Porting the PDFKit bridge; PDF highlighting comes after the first version.

## Decisions only Rufus can make

- **Where the phone gets the book files.** The real choice is between "keep Drive and risk a weekly Google sign-in" and "move the master copy of the files to R2, with no sign-in on the phone". Recommended: keep Drive and test the sign-in in step one; move to R2 only if it nags.
- **Identical reading page or a more native one.** Recommended: the desktop's page, so highlights match exactly and the look is the same; accept scrolling first and page turns later. The alternative is Readium's more native page turning, with the risk of highlights landing in slightly the wrong place.
- **Automatic Git sync on the Mac.** Agreed and built on 18 December 2026 (`leaf-42u.2`, [docs/library-and-sync.md](../library-and-sync.md)); `leafdesk sync off` turns it off.
- **When, and whether to start before the enrolment.** The roadmap puts iPhone under Later, after replacing Zotero. Step zero, the merge fix and automatic sync on the Mac, is done. Starting the phone app on free 7-day installs is possible; it is pleasanter once the Datopian account allows TestFlight.

## Sources not checked first-hand

Apple's documentation pages did not render for the research agents, so some claims rest on secondary sources: the free-team limits beyond iCloud and push, ad hoc device limits, and team roles in detail. Readest's sync backend and conflict rules were not confirmed in its code. Whether Google lets an unreviewed personal project avoid the 7-day sign-in lapse is untested.

## Tasks

Beads epic `leaf-42u` holds the plan, in order: the two-device merge bug (`leaf-42u.1`, fixed 18 December 2026), automatic sync on the desktop (`.2`), splitting out `leafdesk-core` (`.3`), the Swift bridge (`.4`), Git on the phone (`.5`), the reading page in a phone shell (`.6`), PDFKit on iOS (`.7`), books from Drive (`.8`), the read-only app (`.9`), writing on the phone (`.10`) and TestFlight (`.11`, after the Datopian enrolment). It replaces the earlier parked items `leaf-0pk` and `leaf-vg3`.

**Progress, 19 December 2026.** The engine is now its own crate, `crates/leafdesk-core`, with no interface, and builds for the iPhone (`leaf-42u.3`, done). A UniFFI bridge, `crates/leafdesk-ffi`, and a first SwiftUI app in [ios/](../../ios/README.md) list the library, search it and show each book's highlights (`leaf-42u.4`). Called from Swift on a copy of the real library, it lists 1,399 works, builds its index in about 1 second, and reads the highlights the Mac wrote. The Xcode project builds for the phone and the simulator (19 December, after Rufus ran Xcode's first-launch setup), and it runs in the iOS 27.3 simulator on a copy of the real library: home, the full list, search and each book's highlights with Rufus's comments all work. Running it showed two things to fix, both fixed: home now says "With highlights" rather than "Carry on reading" until the phone has opened a book, and a reinstall, which moves the app's folder, no longer lists every book twice. Still to do: install it on Rufus's phone. Found on the way and fixed: the library lost a book's highlight count while its file was away in storage, which is how most books will be on a phone.
