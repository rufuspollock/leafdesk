"""Build the site's changelog page from the entries in changelog/. Run it after adding an entry.

An entry that is a whole essay (it has its own headings) keeps only its opening here; the essay
itself is on the blog. Pictures are copied, smaller, to site/assets/changelog.
"""
import re
import subprocess
import tempfile
from datetime import date
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SITE, ENTRIES = ROOT / "site", ROOT / "changelog"
REPO = "https://github.com/rufuspollock/leafdesk/blob/main/"


def picture(source):
    if source.is_relative_to(SITE):
        return "/" + source.relative_to(SITE).as_posix()
    out = SITE / "assets/changelog" / (source.stem + ".jpg")
    if not out.exists() or out.stat().st_mtime < source.stat().st_mtime:
        out.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["sips", "-s", "format", "jpeg", "-s", "formatOptions", "80", "--resampleWidth", "1360", str(source), "--out", str(out)], check=True, capture_output=True)
    return "/" + out.relative_to(SITE).as_posix()


def entry(path):
    _, meta, body = path.read_text().split("---\n", 2)
    meta = dict(re.findall(r"^(\w+): (.*)$", meta, re.M))
    body = re.split(r"^## ", body, maxsplit=1, flags=re.M)[0]
    target = lambda link: (path.parent / link).resolve()
    body = re.sub(r"!\[([^\]]*)\]\((?!https?:)([^)]+)\)", lambda m: f"![{m[1]}]({picture(target(m[2]))})", body)
    body = re.sub(r"(?<!!)\[([^\]]*)\]\((?!https?:|/)([^)#]+)", lambda m: f"[{m[1]}]({REPO}{target(m[2]).relative_to(ROOT).as_posix()}", body)
    # Links to the site itself stay on the site, wherever it is being looked at.
    body = body.replace("(https://leafdesk.app)", "(/)").replace("(https://leafdesk.app/", "(/")
    html = subprocess.run(["pandoc", "--from=gfm", "--to=html5", "--wrap=none"], input=body, capture_output=True, text=True, check=True).stdout
    html = html.replace("<img ", '<img loading="lazy" ')
    html = re.sub(r"<figcaption.*?</figcaption>", "", html, flags=re.S)
    title = meta["title"].strip()
    title = title[1:-1] if title.startswith('"') and title.endswith('"') else title
    return date.fromisoformat(meta["date"]), path.stem, title, html.strip()


items = sorted((entry(p) for p in ENTRIES.glob("*.md")), key=lambda e: (e[0], e[1]), reverse=True)
out = ['---', 'title: Changelog', 'description: "What is new in LeafDesk, newest first."', 'layout: plain', 'showToc: false', '---', '',
       '<article class="leaf-guide ld-changelog">', '<h1>Changelog</h1>',
       '<p>What is new in LeafDesk, newest first. The newest changes may reach the <a href="https://github.com/rufuspollock/leafdesk/releases/latest">download</a> a little later.</p>']
last = None
for day, slug, title, html in items:
    if day != last:
        if last:
            out.append('</div></section>')
        out.append(f'<section class="ld-day"><time datetime="{day}">{day.day} {day:%B %Y}</time><div>')
        last = day
    out.append(f'<h2 id="{slug}">{escape(title, quote=False)}</h2>\n{html}')
out += ['</div></section>', '</article>', '']
# A blank line would end the HTML block and hand the rest to the Markdown parser.
head, body = "\n".join(out).split('---\n\n', 1)
(SITE / "changelog.md").write_text(head + '---\n\n' + re.sub(r"\n{2,}", "\n", body))
print(f"{len(items)} entries")
