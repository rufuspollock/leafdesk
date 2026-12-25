"""Preview the Flowershow site on localhost before it is published.

Pages are put into the same markup Flowershow produces and use its own stylesheets, read once from
the live site at start-up, so widths and breakpoints match. Without a network the pages still show,
with only our own CSS. Markdown pages need pandoc.
"""
import argparse
import json
import re
import subprocess
import urllib.request
from html import escape
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

SITE = Path(__file__).resolve().parents[1] / "site"
LIVE = "https://leafdesk.app"
MENU = "document.querySelector('.site-navbar-mobile-nav-button').onclick=()=>{const m=document.querySelector('.mobile-nav');m.hidden=!m.hidden}"


def flowershow_css():
    try:
        with urllib.request.urlopen(LIVE + "/", timeout=10) as r:
            page = r.read().decode()
    except OSError as error:
        print(f"No Flowershow stylesheets ({error}); showing our own CSS only")
        return ""
    return "".join(f'<link rel="stylesheet" href="{LIVE}{p}">' for p in dict.fromkeys(re.findall(r'/_next/static/css/[^"\\?]+\.css', page)))


def front_matter(text):
    _, meta, body = text.split("---\n", 2)
    return dict((k, v.strip().strip('"')) for k, v in re.findall(r"^(\w+): (.*)$", meta, re.M)), body


def page(path, base):
    config = json.loads((SITE / "config.json").read_text())
    nav, social = config["nav"], config.get("social", [])
    meta, body = front_matter((SITE / f"{path}.md").read_text())
    if meta.get("layout") == "plain":
        main = f'<div class="rendered-mdx is-plain mdxpage">{body}</div>'
    else:
        body = subprocess.run(["pandoc", "--from=gfm", "--to=html5", "--wrap=none"], input=body, capture_output=True, text=True, check=True).stdout
        body = re.sub(r"<p>(<img[^>]*>)</p>", r"\1", body)  # Flowershow lifts a picture out of its paragraph
        date = f'<div class="page-header-metadata-container"><div class="page-header-date"><time>{meta["date"]}</time></div></div>' if "date" in meta else ""
        who = re.search(r"^authors:\n  - (.+)$", (SITE / f"{path}.md").read_text(), re.M)
        if who:
            person, _ = front_matter((SITE / "people" / f"{who[1]}.md").read_text())
            byline = f'<div class="page-header-authors-container"><div class="page-header-authors-avatars-container"><img class="page-header-author-avatar" src="{person["avatar"]}" alt=""></div><div class="page-header-authors-names-container"><a class="page-header-author-name" href="/people/{who[1]}">{person["title"]}</a></div></div>'
            date = date.replace('container">', 'container">' + byline, 1)
        main = f'<div class="layout-inner"><div class="layout-inner-center"><main class="page-main"><header class="page-header"><h1 class="page-header-title">{escape(meta["title"])}</h1><p class="page-header-description">{escape(meta.get("description", ""))}</p>{date}</header><div class="page-body"><div class="rendered-mdx mdxpage">{body}</div></div></main></div></div>'

    def links(kind):
        return "".join(f'<a class="{kind}" href="{l["href"]}"{" aria-current=page" if l["href"] == "/" + path.removesuffix("/index") else ""}>{escape(l["name"])}</a>' for l in nav["links"])

    icons = "".join(f'<a class="site-navbar-social-link" href="{s["href"]}" aria-label="{s["label"]}"><svg class="site-navbar-social-link-icon" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10" fill="currentColor"/></svg></a>' for s in social)
    named = "".join(f'<a class="mobile-nav-social-link" href="{s["href"]}">{s["label"].title()}</a>' for s in social)
    return f"""<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{escape(meta["title"])}</title><link rel="icon" href="/icon.svg">{base}<link rel="stylesheet" href="/custom.css"></head><body><div class="site-layout">
<nav class="site-navbar" aria-label="Main"><div class="site-navbar-inner"><a class="site-navbar-site-title" href="/"><img class="site-navbar-site-logo" src="/icon.svg" alt=""><span class="site-navbar-site-name">{escape(nav["title"])}</span></a><div class="site-navbar-links-container">{links("site-navbar-link")}</div><div class="site-navbar-social-links-container">{icons}</div><a class="site-navbar-cta-button" href="{nav["cta"]["href"]}">{nav["cta"]["name"]}</a><button class="site-navbar-mobile-nav-button" aria-label="Open main menu"><svg class="site-navbar-mobile-nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M3.75 6.75h16.5M3.75 12h16.5m-16.5 5.25h16.5"/></svg></button></div><div class="mobile-nav" hidden><div class="mobile-nav-links-container">{links("mobile-nav-link")}</div><div class="mobile-nav-social-links-container">{named}</div><a class="mobile-nav-cta-button" href="{nav["cta"]["href"]}">{nav["cta"]["name"]}</a></div></nav>
<div class="site-body">{main}</div><footer class="site-footer site-footer--custom"><div class="site-footer-inner"><div class="site-footer-custom">{(SITE / "_footer.html").read_text()}</div></div></footer></div><script>{MENU}</script></body></html>"""


class Preview(SimpleHTTPRequestHandler):
    base = ""

    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(SITE), **kwargs)

    def log_message(self, *args):
        pass

    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def do_GET(self):
        path = urlsplit(self.path).path.strip("/") or "index"
        if (SITE / path / "index.md").is_file():
            path += "/index"
        for r in json.loads((SITE / "config.json").read_text()).get("redirects", []):
            if "/" + path == r["from"]:
                self.send_response(308)
                self.send_header("Location", r["to"])
                self.end_headers()
                return None
        if not (SITE / f"{path}.md").is_file():
            return super().do_GET()
        payload = page(path, self.base).encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=8764)
    args = parser.parse_args()
    Preview.base = flowershow_css()
    ThreadingHTTPServer(("127.0.0.1", args.port), Preview).serve_forever()
