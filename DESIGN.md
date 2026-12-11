# Leafdesk design

The design lives in [docs/design](docs/design/README.md): the feel, the chosen direction (Margin: the book is printed in black, everything you add is in blue ink), colour, type, spacing, motion, and mockups of the library, the reading page, adding and Zotero import, and the site home. It replaces the DataDeck and Serif themes described here before 10 December 2026.

The site source in `site/` was rebuilt to this design on 11 December 2026 and published, with Rufus's yes, at https://leafdesk-rufuspollock.flowershow.me. The site is on Flowershow premium. It should publish from GitHub, not the `fl` command line: the `leafdesk` site is connected to `rufuspollock/leafdesk`, branch `main`, root directory `site` (since 11 December 2026), so every push to main updates it. Because of that, do not publish with `fl`, because each GitHub sync replaces the site's files. The first publish on 11 December 2026 used `fl` only because GitHub was not yet connected. The app still wears the old look until phase 3 rebuilds it.

## Flowershow

The site's homepage, product guide and roadmap are Markdown pages with plain layouts. The site configuration owns navigation and scripts. Shared styling lives in `site/custom.css`, with the homepage layout in `site/css/home.css`. Fonts load from Google Fonts. Preview with `python3 scripts/preview-site.py`. A live Flowershow deployment is a separate publishing action and needs Rufus's yes.
