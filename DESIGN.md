# Leafdesk design

The design system lives in [docs/design/README.md](docs/design/README.md), with a table of where everything is: brand, tokens, mockups, app themes, screenshots of the app as built, and the website. Direction: Margin, where the book is printed in black and everything you add is in blue ink. It replaced the DataDeck and Serif themes on 10 December 2026, and the app and site were rebuilt to it on 11 December 2026.

## Website

- Live at https://leafdesk-rufuspollock.flowershow.me, on Flowershow premium.
- Source is `site/`. Styles are `site/custom.css` and, for the home page, `site/css/home.css`. Fonts load from Google Fonts.
- **Pushing to `main` publishes the site.** The Flowershow site `leafdesk` is synced from `rufuspollock/leafdesk`, branch `main`, root directory `site`. Do not publish it with the `fl` command line: each GitHub sync replaces the site's files.
- The vision, story, roadmap and prototype guide pages are generated from the root documents with `sh scripts/build-site-docs.sh`. Run it after changing those documents. The roadmap page is a kanban board (Now, Next, Later, Parked) built from the tables in `ROADMAP.md` by `scripts/build-roadmap-page.py`, so keep its sections and table columns as they are.
- Preview locally with `python3 scripts/preview-site.py`.
