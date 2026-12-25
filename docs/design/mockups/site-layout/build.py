"""Build the site layout mockups: python3 build.py. Shared pieces here, one body per direction."""
from pathlib import Path
REL="https://github.com/rufuspollock/leafdesk/releases/latest"
def nav(on=""):
    l="".join(f'<a class="l{" on" if n==on else ""}" href="#">{n}</a>' for n in ["Guide","Themes","Writing","Story"])
    return f'<header class="wrap nav"><a class="wm" href="#"><img src="img/icon.svg" alt="">LeafDesk</a>{l}<a class="btn" href="#download">Download</a><button class="menu" aria-label="Menu"><i></i><i></i><i></i></button></header>'
FOOT='''<footer class="foot"><div class="wrap"><p class="who quiet">LeafDesk is made by Rufus Pollock, for his own library first. Free and open source.</p>
<div><b>Use it</b><a href="#">Download</a><a href="#">Guide</a><a href="#">Themes</a></div>
<div><b>Read</b><a href="#">Writing</a><a href="#">Story</a><a href="#">Vision</a></div>
<div><b>Follow</b><a href="#">Roadmap</a><a href="#">GitHub</a><a href="#">Report a problem</a></div></div></footer>'''
FILE='''<div class="file"><b>walden.epub.notes.md</b><pre><i># Notes on Walden</i>

&gt; I went to the woods because I wished to live deliberately, to front only the essential facts of life, and see if I could not learn what it had to teach, and not, when I came to die, discover that I had not lived. <i>^6f1c2a9e</i>

The whole book in one sentence. He is not against having things. He is against things getting in the way.

&gt; Our life is frittered away by detail. <i>^a09e44d1</i>

A reader could take this as a rule for software.</pre></div>'''
WIN='<div class="win"><picture><source media="(max-width:760px)" srcset="img/walden-phone.jpg"><img src="img/walden.jpg" alt="A page of Walden in LeafDesk: two highlighted passages, each with a note in the margin level with its line"></picture></div>'
H="Your margin notes are a Markdown file beside the book."
SUB="LeafDesk is a Mac reader for EPUB and PDF. Highlight a line, write beside it, and the note is saved as plain text next to the book."
STATE='Free and <a href="#">open source</a>. An early alpha, for Macs with Apple silicon.'
APPLE="Everything you have highlighted in Apple Books comes across in one step, with its notes. On my own library that was 1,069 highlights in 45 books. Apple Books is only read, never changed, and you can run it again."
STORE="A book bought in Apple’s store is locked, so its highlights come across but the book does not."
FEW="The Aa panel in a book has two: the size of the type, and the theme."
STAY="Point LeafDesk at the folders you already have. It finds the books and papers in them and leaves every file where it was."
LOSE="If LeafDesk disappeared tomorrow, your books and notes would still be there."
FIRST="Apple has not yet checked this app, so macOS will stop it the first time. Go to System Settings, then Privacy &amp; Security, and choose Open Anyway."
NEED="Needs a Mac with Apple silicon and macOS 15 or later. Opens books without copy protection. No iPhone app."
WHO="I am Rufus Pollock. I wanted my notes to be files next to the book, and I could never get my highlights out of Apple Books. So I am building the reader I want, in the open."
SAMPLE="Sample notes on <i>Walden</i>. A second small file keeps each highlight’s exact place."
W=[("What’s out there for reading and keeping books and papers","A tour of the apps, from Zotero to Apple Books to Readest."),("One column is enough","Two-column pages, built one evening and taken out the same evening."),("Can you share your notes on a book?","What Kindle, Readwise and the rest let you send to a friend.")]
def page(name,title,css,body,on=""):
    Path(name).write_text(f'<!DOCTYPE html>\n<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{title}</title><link rel="stylesheet" href="layout.css"><style>{css}</style></head><body>\n{nav(on)}\n<main>{body}</main>\n{FOOT}\n</body></html>\n')

# A. One big picture, few words
page("a.html","A. One big picture",'''
.top{display:grid;grid-template-columns:minmax(0,7fr) minmax(0,4fr);gap:24px 72px;align-items:end;padding-top:40px;padding-bottom:36px}
.top p{margin-bottom:20px}.top .quiet{margin:14px 0 0}
.facts{display:grid;grid-template-columns:1fr 1fr;gap:48px 72px;padding-top:80px}.facts h2{font-size:24px;margin-bottom:8px}.facts .lead{grid-column:1/-1;display:grid;grid-template-columns:subgrid}.facts .lead h2{font-size:clamp(27px,3vw,36px)}.facts p+p{margin-top:8px}
.get{background:var(--desk);margin-top:88px;padding:64px 0}.get .wrap{display:grid;grid-template-columns:minmax(0,7fr) minmax(0,4fr);gap:28px 72px;align-items:center}.get p{margin-top:12px;max-width:36em}
.wr{padding-top:72px}.wr a{display:grid;grid-template-columns:minmax(0,7fr) minmax(0,4fr);gap:4px 72px;padding:18px 0;border-top:1px solid var(--rule);text-decoration:none}.wr h2{margin-bottom:20px}
@media(max-width:760px){.top,.facts,.facts .lead,.get .wrap,.wr a{grid-template-columns:1fr}.top{padding-top:24px}.facts{padding-top:56px;gap:36px}.get{margin-top:56px;padding:48px 0}}
''',f'''<section class="wrap top"><h1>{H}</h1><div><p>{SUB}</p><a class="btn" href="#download">Download for Mac</a><p class="quiet">{STATE}</p></div></section>
<div class="wrap pic">{WIN}</div>
<section class="wrap facts"><div class="lead"><h2>Bring your Apple Books highlights</h2><div><p>{APPLE}</p><p class="quiet">{STORE}</p></div></div>
<div><h2>Nothing to export</h2><p>The notes page sits next to the book. Open it in Obsidian, search it, keep it in Git. {LOSE}</p></div>
<div><h2>Your books stay where they are</h2><p>{STAY}</p></div>
<div><h2>Two settings</h2><p>{FEW}</p></div><div><h2>Who makes it</h2><p>{WHO}</p></div></section>
<section class="get" id="download"><div class="wrap"><div><h2>Download for Mac</h2><p>{FIRST}</p><p class="quiet">{NEED} A Linux build and the source are on <a href="#">GitHub</a>.</p></div><div><a class="btn" href="{REL}">Download for Mac</a></div></div></section>
<section class="wrap wr"><h2>Writing</h2>{"".join(f'<a href="#"><h3>{t}</h3><span class="quiet">{d}</span></a>' for t,d in W)}</section>''')

# B. The site is laid out like the reading page: a column of text, a margin for notes
MARG='''
.pg{display:grid;grid-template-columns:minmax(0,680px) minmax(0,1fr);column-gap:80px;row-gap:0}
.pg>*{grid-column:1}.pg>.n{grid-column:2;font:400 15.5px/1.5 var(--read);color:var(--quiet);position:relative;align-self:start;max-width:320px}
.pg>.n::before{content:"";position:absolute;left:-30px;top:.75em;width:16px;height:1px;background:#a5a6aa}
.pg>.wide{grid-column:1/-1}
.pg p{font:400 19px/1.6 var(--read)}
@media(max-width:900px){.pg{grid-template-columns:1fr}.pg>.n{grid-column:1;margin:14px 0 0;max-width:none;padding-left:16px;border-left:1.5px solid #a5a6aa}.pg>.n::before{display:none}}
'''
def sec(h,p,n,extra=""): return f'<h2 class="s">{h}</h2><p>{p}</p><div class="n">{n}</div>{extra}'
page("b.html","B. The margin",MARG+'''
.pg{padding-top:48px}.pg h1{margin-bottom:22px}.pg .cta{margin:26px 0 52px}.pg .s{margin:72px 0 12px}.pg .wide{margin-top:32px}
.pg .head{align-self:end;margin-bottom:52px}
.list a{display:block;font:500 20px/1.35 var(--read);padding:14px 0;border-top:1px solid var(--rule);text-decoration:none}
@media(max-width:900px){.pg{padding-top:24px}.pg .cta{margin:22px 0 0}.pg .head{margin-bottom:32px}.pg .s{margin-top:56px}}
''',f'''<div class="wrap pg"><h1>{H}</h1><p>{SUB}</p><div class="cta"><a class="btn" href="#download">Download for Mac</a></div><div class="n head">{STATE}</div>
<div class="wide pic" style="margin-top:0">{WIN}</div>
{sec("The note is a file",f"The notes page sits next to the book. Open it in Obsidian, search it, keep it in Git. {LOSE}","This is the file behind the page above. A second small file keeps each highlight’s exact place.",f'<div style="margin-top:28px">{FILE}</div>')}
{sec("Bring your Apple Books highlights",APPLE,STORE)}
{sec("Your books stay where they are",STAY,"Books kept as Markdown open too.")}
{sec("Two settings",FEW,'<img src="img/aa-crop.jpg" alt="The Aa panel: type size and four themes" style="border-radius:6px;box-shadow:0 0 0 1px var(--rule)">')}
{sec("Who makes it",WHO,'The longer version is in the <a href="#">story</a>.')}
<h2 class="s" id="download">Download for Mac</h2><p>{FIRST}</p><div class="n">{NEED} A Linux build and the source are on <a href="#">GitHub</a>.</div><div class="cta" style="margin-bottom:0"><a class="btn" href="{REL}">Download for Mac</a></div>
<h2 class="s">Writing</h2><div class="list">{"".join(f'<a href="#">{t}</a>' for t,_ in W)}</div></div>''')

# C. The page and the file, side by side
page("c.html","C. The page and the file",'''
.top{display:grid;grid-template-columns:minmax(0,7fr) minmax(0,4fr);gap:24px 72px;align-items:end;padding-top:40px;padding-bottom:40px}
.top p{margin-bottom:20px}.top .quiet{margin:14px 0 0}
.pair{max-width:1400px;margin:0 auto;padding:0 var(--pad);display:grid;grid-template-columns:minmax(0,2fr) minmax(0,1.1fr);gap:20px;align-items:stretch}.pair .win{padding:14px 0 0 14px}
.under{padding-top:16px}
.row{display:grid;grid-template-columns:minmax(0,5fr) minmax(0,6fr);gap:24px 80px;padding-top:104px}.row p+p{margin-top:12px}
.row.mid{align-items:center}.row.mid h2{margin-bottom:12px}
.row pre{background:var(--desk);border-radius:8px;padding:26px 28px;font:15px/1.8 var(--mono);white-space:pre-wrap}.row pre b{font-weight:600}
.small{display:grid;grid-template-columns:minmax(0,5fr) minmax(0,6fr);gap:48px 80px;padding-top:104px}.small h2{font-size:26px;margin-bottom:10px}.small img{max-width:290px;margin-top:20px;border-radius:6px;box-shadow:0 0 0 1px var(--rule)}
.get{background:var(--desk);margin-top:104px;padding:64px 0}.get .wrap{display:grid;grid-template-columns:minmax(0,7fr) minmax(0,4fr);gap:28px 72px;align-items:center}.get p{margin-top:12px;max-width:38em}
.wr{padding-top:80px}.wr a{display:grid;grid-template-columns:minmax(0,7fr) minmax(0,4fr);gap:4px 72px;padding:18px 0;border-top:1px solid var(--rule);text-decoration:none}.wr h2{margin-bottom:20px}
@media(max-width:760px){.top,.pair,.row,.small,.get .wrap,.wr a{grid-template-columns:1fr}.top{padding-top:24px;padding-bottom:32px}.row,.small{padding-top:64px}.row{gap:14px}.row.mid{gap:28px}.get{margin-top:64px;padding:48px 0}.wr{padding-top:56px}.pair .win{padding:0}}
''',f'''<section class="wrap top"><h1>{H}</h1><div><p>{SUB}</p><a class="btn" href="#download">Download for Mac</a><p class="quiet">{STATE}</p></div></section>
<div class="pair">{WIN.replace("img/walden.jpg","img/walden-pair.jpg")}{FILE}</div><p class="wrap quiet under">{SAMPLE}</p>
<section class="wrap row"><h2>Bring your Apple Books highlights</h2><div><p>{APPLE}</p><p class="quiet">{STORE}</p></div></section>
<section class="wrap row mid"><div><h2>Your books stay where they are</h2><p>{STAY}</p><p>{LOSE}</p></div><pre>Books/
  walden.epub
  <b>walden.epub.notes.md</b>
  walden.epub.notes.jsonl
  governing-the-commons.epub
Papers/
  as-we-may-think.pdf</pre></section>
<section class="wrap small"><div><h2>Two settings</h2><p>{FEW}</p><img src="img/aa-crop.jpg" alt="The Aa panel: type size and four themes"></div><div><h2>Who makes it</h2><p>{WHO}</p><p style="margin-top:12px"><a href="#">Read the story</a></p></div></section>
<section class="get" id="download"><div class="wrap"><div><h2>Download for Mac</h2><p>{FIRST}</p><p class="quiet">{NEED} A Linux build and the source are on <a href="#">GitHub</a>.</p></div><div><a class="btn" href="{REL}">Download for Mac</a></div></div></section>
<section class="wrap wr"><h2>Writing</h2>{"".join(f'<a href="#"><h3>{t}</h3><span class="quiet">{d}</span></a>' for t,d in W)}</section>''')

# Inner page: an essay on B's grid. It works with any of the three.
page("essay.html","Inner page: an essay",MARG+'''
.pg{padding-top:56px}.pg h1{margin-bottom:18px}.pg .lede{font:400 21px/1.5 var(--ui);color:#33353a;margin-bottom:40px}.pg p+p{margin-top:16px}.pg h2{margin:52px 0 12px}.pg .wide{margin:32px 0 18px}.pg .cap{margin-bottom:28px;color:var(--quiet);font-size:17px}.pg .meta{align-self:start;margin-top:12px}.next{margin-top:64px;border-top:1px solid var(--rule);padding-top:20px}.next a{font:500 20px/1.35 var(--read)}
@media(max-width:900px){.pg{padding-top:28px}.pg .meta{margin:0 0 32px}.pg .cap+.n{margin:0 0 28px}.pg .lede{margin-bottom:18px}}
''','''<article class="wrap pg"><h1>One column is enough</h1><div class="n meta">Rufus Pollock, 21 December 2026</div><p class="lede">We built two-column pages for LeafDesk one evening and took them out the same evening. Why simplicity won over a feature I liked.</p>
<p>Apple Books does something really nice on a big screen: it lays the book open in two columns, like a book on a table. I wanted that in LeafDesk too. We built it this evening, and this evening we took it out again.</p><p>Nothing was broken. This is a note about why it went.</p>
<h2>It worked</h2><p>There was a new choice under Aa: Scroll or Pages. Choose Pages in a wide window and you got two columns, turned with the arrow keys or a swipe. It looked like a book. Then I started to wonder how it sat with my notes.</p><p>LeafDesk puts your notes in the margin, level with the line they are about. Two columns use up the margin. So the notes had to go somewhere else, and the first place we put them was in the text, under the paragraph.</p>
<div class="wide win"><picture><source media="(max-width:760px)" srcset="img/walden-phone.jpg"><img src="img/folded.jpg" alt="Two columns of Walden with a note set into the text"></picture></div><p class="cap">First try: the note sits in the middle of Thoreau.</p><div class="n">The book in these pictures is <i>Walden</i>, with sample notes.</div>
<p>Now my note interrupts the author, and every note I add pushes the rest of the page down.</p><p>So we tried again. Each note became a small square beside its passage, and opened when you clicked it.</p>
<div class="wide win"><picture><source media="(max-width:760px)" srcset="img/marks-phone.jpg"><img src="img/marks.jpg" alt="The same columns with small squares in place of the notes"></picture></div><p class="cap">Second try: tidy, but I have to click to see what I wrote.</p>
<h2>Do we need it?</h2><p>I said yes to the squares, and in the same message asked something else: am I making the app more complex? Do we really need two columns?</p>
<div class="next"><p style="margin-bottom:28px">LeafDesk is a Mac reader whose margin notes are Markdown files. <a href="#">See what it does</a></p><span class="quiet">Next in Writing</span><br><a href="#">What’s out there for reading and keeping books and papers</a></div></article>''',on="Writing")

# C, second round (Rufus, 25 December 2026): no raw Markdown in the hero, "sync" for Apple Books, Zotero on the page,
# and words that match where notes are really saved (library books: the library folder; books read in place: beside them).
page("c2.html","C, revised",'''
h1 span{display:block;text-wrap:balance}
.top{display:grid;grid-template-columns:minmax(0,7fr) minmax(0,4fr);gap:24px 72px;align-items:end;padding-top:40px;padding-bottom:40px}
.top p{margin-bottom:20px}.top .quiet{margin:14px 0 0}
.row{display:grid;grid-template-columns:minmax(0,5fr) minmax(0,6fr);gap:32px 80px;padding-top:112px;align-items:center}.row h2{margin-bottom:14px}.row p+p{margin-top:12px}
.sheet{background:#fff;border-radius:6px;box-shadow:0 0 0 1px var(--rule),0 10px 30px rgba(0,0,0,.08);padding:36px 40px 40px;font:400 17px/1.6 var(--read)}
.sheet h3{font-size:25px;margin-bottom:22px}.sheet blockquote{margin:0 0 12px;padding-left:18px;border-left:2px solid var(--hi);color:var(--quiet)}.sheet p+blockquote{margin-top:26px}
.two{display:grid;grid-template-columns:minmax(0,5fr) minmax(0,6fr);gap:48px 80px;padding-top:112px}.two h2{margin-bottom:14px}.two p+p{margin-top:12px}.two.sm h2{font-size:26px;margin-bottom:10px}.two img{max-width:290px;margin-top:20px;border-radius:6px;box-shadow:0 0 0 1px var(--rule)}
.live{padding-top:112px}.live h2{margin-bottom:22px}.live dl{display:grid;grid-template-columns:minmax(0,5fr) minmax(0,6fr);margin:0}.live dt,.live dd{border-top:1px solid var(--rule);padding:18px 0;margin:0}.live dt{padding-right:80px}.live dt{font:500 20px/1.35 var(--read)}
.get{background:var(--desk);margin-top:112px;padding:64px 0}.get .wrap{display:grid;grid-template-columns:minmax(0,7fr) minmax(0,4fr);gap:28px 72px;align-items:center}.get p{margin-top:12px;max-width:38em}
.wr{padding-top:80px}.wr a{display:grid;grid-template-columns:minmax(0,7fr) minmax(0,4fr);gap:4px 72px;padding:18px 0;border-top:1px solid var(--rule);text-decoration:none}.wr h2{margin-bottom:20px}
@media(max-width:760px){.top,.row,.two,.live dl,.get .wrap,.wr a{grid-template-columns:1fr}.top{padding-top:24px;padding-bottom:32px}.row,.two,.live{padding-top:64px}.sheet{padding:26px 24px 28px}.live dt{padding-bottom:4px}.live dd{border:0;padding-top:0}.get{margin-top:64px;padding:48px 0}.wr{padding-top:56px}}
''',f'''<section class="wrap top"><h1><span>Write in the margin.</span> <span>Keep the notes.</span></h1><div><p>LeafDesk is a Mac reader for EPUB and PDF. Highlight a line, write beside it, and your notes are saved as Markdown you can open in Obsidian.</p><a class="btn" href="#download">Download for Mac</a><p class="quiet">{STATE}</p></div></section>
<div class="wrap">{WIN}</div>
<section class="wrap row"><div><h2>Your notes are a page of their own</h2><p>Each book gets a notes page: the lines you marked, with your thoughts under them. It is a plain Markdown file, so Obsidian, Git or any editor can open it.</p><p>{LOSE}</p></div>
<div class="sheet"><h3>Notes on Walden</h3><blockquote>I went to the woods because I wished to live deliberately, to front only the essential facts of life, and see if I could not learn what it had to teach, and not, when I came to die, discover that I had not lived.</blockquote><p>The whole book in one sentence. He is not against having things. He is against things getting in the way.</p><blockquote>Our life is frittered away by detail.</blockquote><p>A reader could take this as a rule for software.</p></div></section>
<section class="wrap two"><div><h2>Sync your Apple Books highlights</h2><p>Keep reading in Apple Books on your phone. Run the sync whenever you like, and LeafDesk brings across the highlights and notes you have made since last time. Nothing in Apple Books changes.</p><p class="quiet">{STORE}</p></div>
<div><h2>Bring your Zotero library</h2><p>Items, files, collections, highlights and notes come across together. On my own library that was 3,776 items and 402 collections, and all of them arrived. Zotero itself is left as it was.</p><p class="quiet">Let Zotero download its files to your Mac first.</p></div></section>
<section class="wrap live"><h2>Where things live</h2><dl><dt>Books in folders you already have</dt><dd>They stay where they are, and your notes are saved beside them.</dd><dt>Books you add to LeafDesk</dt><dd>They go in one library folder, with all their notes together, ready to keep in Git.</dd></dl></section>
<section class="wrap two sm"><div><h2>Two settings</h2><p>{FEW}</p><img src="img/aa-crop.jpg" alt="The Aa panel: type size and four themes"></div><div><h2>Who makes it</h2><p>{WHO.replace("files next to the book","files I own")}</p><p><a href="#">Read the story</a></p></div></section>
<section class="get" id="download"><div class="wrap"><div><h2>Download for Mac</h2><p>{FIRST}</p><p class="quiet">{NEED} A Linux build and the source are on <a href="#">GitHub</a>.</p></div><div><a class="btn" href="{REL}">Download for Mac</a></div></div></section>
<section class="wrap wr"><h2>Writing</h2>{"".join(f'<a href="#"><h3>{t}</h3><span class="quiet">{d}</span></a>' for t,d in W)}</section>''')
