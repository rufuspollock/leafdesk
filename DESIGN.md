# Leafdesk design

## DataDeck

The website follows the DataDeck homepage at `~/src/datasets/datadeck/site`. The words sit on the left and a working example stays in view on the right as the reader scrolls. Narrow screens put the example beneath the opening paragraph. The reference is the December DataDeck website and its brand brief in `docs/brand.md`.

Use Iosevka Etoile for headings, Aile for explanatory copy, and Extended for controls and metadata. Start with white paper, ink, hairline dividers, square controls and one burnt-orange accent. In the demo the colour connects an excerpt to its margin note. Read, Annotate and Find are interactive examples built around Leafdesk’s sample books. The screenshot farther down shows the installed app.

## Serif

The alternative theme uses Source Serif 4 for titles and continuous reading with warmer paper. Navigation, filenames and keyboard hints keep a compact technical face. The same passages and controls occupy the same places in both themes. Theme preference belongs to the device or browser, so sharing a book never changes another person’s reading setup.

## Flowershow

The site uses the same content structure as DataDeck. The homepage, product guide and roadmap are Markdown pages with plain layouts. The site configuration owns navigation and scripts. Shared styling lives in `site/custom.css`, with the homepage layout in `site/css/home.css`. The local preview reads those same source files. A live Flowershow deployment is a separate publishing action.
