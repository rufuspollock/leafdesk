"""Generate site/roadmap.md, a kanban board, from ROADMAP.md.

Columns are the roadmap's sections: Now, Next, Later and Parked. Each feature row becomes a card
showing what it is, why (from the vision) and where the prototype is today. Sections from
"## Open decisions" onward are for contributors and are left off the site.
"""
import html
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REPO = "https://github.com/rufuspollock/leafdesk/blob/main/"
PAGES = {"VISION.md": "/vision", "STORY.md": "/story", "ROADMAP.md": "/roadmap", "PRODUCT.md": "/product"}


def link(target):
    if target.startswith(("http://", "https://", "/", "#")):
        return target
    return PAGES.get(target, REPO + target.rstrip("/"))


def inline(text):
    """The small part of Markdown the roadmap uses: links, code and bold."""
    out = html.escape(text, quote=False)
    out = re.sub(r"`([^`]+)`", r"<code>\1</code>", out)
    out = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", out)
    out = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", lambda m: f'<a href="{html.escape(link(m[2]))}">{m[1]}</a>', out)
    return re.sub(r"Leafdesk(?![.\-]\w)", "LeafDesk", out)  # the site spells it LeafDesk (Rufus, 11 Dec 2026)


def sections(text):
    text = text.split("\n## Open decisions")[0]
    head, *rest = re.split(r"\n## ", text)
    return head, {s.split("\n", 1)[0]: s.split("\n", 1)[1] if "\n" in s else "" for s in rest}


def table(body):
    rows = [l for l in body.splitlines() if l.startswith("|")]
    cells = [[c.strip() for c in r.strip().strip("|").split("|")] for r in rows]
    return [c for c in cells[2:]]  # drop header and rule


def bullets(body):
    return [l[2:].strip() for l in body.splitlines() if l.startswith("- ")]


def done_when(body):
    m = re.search(r"\*\*Done when\*\*(.*?)(?:\n\n\||\Z)", body, re.S)
    if not m:
        return ""
    first, *items = m[1].strip().split("\n- ")
    lead = inline(first.strip().rstrip(":"))
    lead = f"<p><strong>Done when</strong> {lead}{':' if items else ''}</p>"
    return lead + ("<ul>" + "".join(f"<li>{inline(i.strip())}</li>" for i in items) + "</ul>" if items else "")


def state(today):
    t = today.lower()
    if t.startswith("new"):
        return "new", "Not started"
    if t.startswith(("working", "built", "done", "indexes")):
        return "working", "Working"
    return "part", "Partly there"


def card(title, why="", today="", tag=None):
    parts = [f'<li class="ld-card-k">']
    if tag:
        parts.append(f'<span class="ld-tag ld-tag-{tag[0]}">{tag[1]}</span>')
    parts.append(f"<h3>{inline(title)}</h3>")
    if why:
        parts.append(f'<p class="ld-why">{inline(why)}</p>')
    if today:
        parts.append(f'<p class="ld-today">{inline(today)}</p>')
    parts.append("</li>")
    return "".join(parts)


def column(key, name, subtitle, intro, cards):
    return (f'<section class="ld-col-k ld-col-{key}"><header><h2>{name}</h2><p class="ld-sub">{subtitle}</p>'
            f'<span class="ld-count">{len(cards)}</span></header>'
            f'{f"<div class=ld-done>{intro}</div>" if intro else ""}<ol>{"".join(cards)}</ol></section>')


def main():
    head, sec = sections((ROOT / "ROADMAP.md").read_text())
    title = head.splitlines()[0].lstrip("# ").strip()
    paras = [p.strip() for p in head.split("\n\n")[1:] if p.strip()]
    now_key = next(k for k in sec if k.startswith("Now"))
    next_key = next(k for k in sec if k.startswith("Next"))
    later_key = next(k for k in sec if k.startswith("Later"))
    park_key = next(k for k in sec if k.startswith("Parked"))

    def features(key):
        return [card(f, w, f"Today: {t}", state(t)) for f, w, t in table(sec[key])]

    cols = [
        column("now", "Now", inline(now_key.split("·", 1)[1].strip()), done_when(sec[now_key]), features(now_key)),
        column("next", "Next", inline(next_key.split("·", 1)[1].strip()), done_when(sec[next_key]), features(next_key)),
        column("later", "Later", "Ideas, in no fixed order", "", [card(b) for b in bullets(sec[later_key])]),
        column("parked", "Parked or dropped", "Out of the prototype, and why", "",
               [card(w, "", r, ("park", d)) for w, d, r in table(sec[park_key])]),
    ]
    page = "\n".join([
        "---", "title: Roadmap", "layout: plain", "showToc: false", "---", "",
        "<!-- Generated from ROADMAP.md by scripts/build-roadmap-page.py. Edit ROADMAP.md, then run scripts/build-site-docs.sh. -->",
        '<article class="leaf-guide ld-roadmap">',
        f"<h1>{inline(title)}</h1>",
        *[f"<p>{inline(p)}</p>" for p in paras[:1]],
        '<div class="ld-board">', *cols, "</div>",
        *[f'<p class="ld-after">{inline(p)}</p>' for p in paras[1:]],
        "</article>", "",
    ])
    (ROOT / "site" / "roadmap.md").write_text(page)


if __name__ == "__main__":
    main()
