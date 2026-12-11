"""Serve the Flowershow source pages on localhost, with their configured nav and scripts."""
import argparse
import json
import re
from html import escape
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

SITE = Path(__file__).resolve().parents[1] / "site"

class Preview(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(SITE), **kwargs)

    def do_GET(self):
        path = urlsplit(self.path).path.strip("/") or "index"
        if path not in {"index", "vision", "story", "product", "roadmap", "market"}:
            return super().do_GET()
        config = json.loads((SITE / "config.json").read_text())
        page = (SITE / (path + ".md")).read_text()
        _, meta, article = page.split("---\n", 2)
        title = re.search(r"^title: (.+)$", meta, re.M)[1].strip('"')
        scripts = "".join(f'<script defer src="{escape(p)}"></script>' for p in re.findall(r"^  - (/js/[^ ]+\.js)$", meta, re.M))
        nav = config["nav"]
        links = "".join(f'<a class="site-navbar-link" href="{link["href"]}">{escape(link["name"])}</a>' for link in nav["links"])
        body = f"""<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{escape(title)} · {escape(config['siteName'])}</title><link rel="icon" href="/icon.svg"><link rel="stylesheet" href="/custom.css">{config['head']}{scripts}</head><body style="margin:0"><header class="site-navbar" style="position:sticky;top:0;z-index:10"><div class="site-navbar-inner preview-nav"><a class="site-navbar-site-title" href="/"><img class="site-navbar-site-logo" src="/icon.svg" alt=""><span class="site-navbar-site-name">{escape(nav["title"])}</span></a><nav class="site-navbar-links-container">{links}</nav><a class="site-navbar-cta-button" href="{nav['cta']['href']}">{nav['cta']['name']}</a></div></header><main class="rendered-mdx">{article}</main><footer>{(SITE / '_footer.html').read_text()}</footer></body></html>"""
        payload = body.encode()
        self.send_response(200)
        self.send_header("Content-Type","text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(payload)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(payload)

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=8764)
    args = parser.parse_args()
    ThreadingHTTPServer(("127.0.0.1", args.port), Preview).serve_forever()
