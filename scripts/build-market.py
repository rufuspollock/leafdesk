"""Generate the private research database and the Flowershow market page from the dated catalog."""
import json
import sqlite3
import subprocess
from html import escape
from pathlib import Path
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parents[1]
research = ROOT / "research"
records = json.loads((research / "readers.json").read_text())
database = sqlite3.connect(":memory:")
images = json.loads((research / "screenshots/manifest.json").read_text())
fields = ["name", "license", "platforms", "price", "history", "reading", "library", "portability", "screenshot", "checked"]
with database:
    database.execute("PRAGMA foreign_keys=ON")
    database.execute("CREATE TABLE readers(name TEXT PRIMARY KEY, " + ", ".join(f + " TEXT NOT NULL" for f in fields[1:]) + ")")
    database.execute("CREATE TABLE sources(reader TEXT REFERENCES readers(name), url TEXT, PRIMARY KEY(reader,url))")
    for record in records:
        database.execute("INSERT INTO readers VALUES (" + ",".join("?" for _ in fields) + ")", [record[f] for f in fields])
        database.executemany("INSERT INTO sources VALUES (?, ?)", [(record["name"], url) for url in record["sources"]])
    database.execute("CREATE TABLE screenshots(reader TEXT PRIMARY KEY REFERENCES readers(name), file TEXT, page TEXT, image_url TEXT, description TEXT)")
    for shot in images:
        database.execute("INSERT INTO screenshots VALUES (?,?,?,?,?)", tuple(shot[k] for k in ("name", "file", "page", "image_url", "description")))
(research / "readers.sqlite3").write_bytes(database.serialize())
database.close()
gallery = ["# Reader screenshot catalog", "", "Ten publisher-supplied views, cached for private research. These are selected interface details from different versions and devices. Open each source to see its original context.", ""]
for shot in sorted(images, key=lambda x: x["name"].lower()):
    gallery.extend(["## " + shot["name"], "", "![" + shot["description"] + "](screenshots/" + shot["file"] + ")", "", shot["description"] + " [Publisher page](" + shot["page"] + ") · [Original image](" + shot["image_url"] + ")", ""])
(research / "GALLERY.md").write_text("\n".join(gallery))
html = subprocess.check_output(["pandoc", "-f", "gfm-tex_math_dollars", "-t", "html5", "--wrap=none", research / "2026-12-10-market.md"], text=True)
def link(url, label):
    return '<a href="' + escape(url, quote=True) + '">' + escape(label) + '</a>'
shots_by_name = {shot["name"]: shot for shot in images}
blocks = [html, '<h2>Reader catalog</h2>']
for r in records:
    blocks.append('<details><summary>' + escape(r["name"]) + '</summary>')
    for key in ["license", "platforms", "price", "history", "reading", "library", "portability"]:
        blocks.append('<p><strong>' + key.title() + '</strong> · ' + escape(r[key]) + '</p>')
    shot = shots_by_name[r["name"]]
    refs = [link(shot["image_url"], "Screenshot"), link(shot["page"], "Screenshot context")]
    refs.extend(link(u, urlparse(u).netloc + urlparse(u).path.rstrip("/")) for u in r["sources"])
    blocks.append('<p>' + ' · '.join(refs) + '</p></details>')
page = "---\ntitle: \"Does LeafDesk fill a gap?\"\ndescription: \"The market study behind LeafDesk: which readers and libraries exist, and what is missing between them.\"\ndate: 2026-12-10\nlayout: plain\nshowToc: false\n---\n\n<article class=\"leaf-guide leaf-market\">\n" + "\n".join(blocks).replace("fill a gap?</h1>", "fill a gap?</h1>\n<time class=\"ld-date\" datetime=\"2026-12-10\">10 December 2026</time>", 1) + "\n</article>\n"
(ROOT / "site/blog/does-leafdesk-fill-a-gap.md").write_text(page)
