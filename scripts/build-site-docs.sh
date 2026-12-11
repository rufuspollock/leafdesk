#!/bin/sh
# Generate the editorial Flowershow pages from the canonical documents in the repository root.
# Sections from "## Open decisions" onward are for contributors and are left off the site.
set -eu
cd "$(dirname "$0")/.."
for doc in vision story product; do
  case "$doc" in
    vision) source=VISION.md; title="Vision";;
    story) source=STORY.md; title="Story";;
    product) source=PRODUCT.md; title="Prototype guide";;
  esac
  {
    printf '%s\n' '---' "title: $title" 'layout: plain' 'showToc: false' '---' '' '<article class="leaf-guide">'
    sed '/^## Open decisions/,$d' "$source" |
      sed -e 's#](VISION\.md)#](/vision)#g' -e 's#](STORY\.md)#](/story)#g' -e 's#](ROADMAP\.md)#](/roadmap)#g' -e 's#](PRODUCT\.md)#](/product)#g' |
      pandoc --from=commonmark+pipe_tables --to=html5 --wrap=none |
      perl -pe 's/Leafdesk(?![.\-]\w)/LeafDesk/g'  # the site spells it LeafDesk (Rufus, 11 Dec 2026); file names like Leafdesk.app stay
    printf '%s\n' '</article>'
  } > "site/$doc.md"
done
# The roadmap page is a kanban board, built from ROADMAP.md by its own script.
python3 scripts/build-roadmap-page.py
