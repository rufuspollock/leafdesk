#!/bin/sh
# Generate the two editorial Flowershow pages from the canonical product documents.
set -eu
cd "$(dirname "$0")/.."
for doc in product roadmap; do
  case "$doc" in
    product) source=PRODUCT.md; title="Product guide";;
    roadmap) source=ROADMAP.md; title=Roadmap;;
  esac
  {
    printf '%s\n' '---' "title: $title" 'layout: plain' 'showToc: false' '---' '' '<article class="leaf-guide">'
    pandoc --from=commonmark --to=html5 --wrap=none "$source"
    printf '%s\n' '</article>'
  } > "site/$doc.md"
done
