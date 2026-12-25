# Reader market research

The [December 2026 analysis](2026-12-10-market.md) compares ten alternatives and sets a decision rule for the Leafdesk experiment. [readers.json](readers.json) is the source catalog. [readers.sqlite3](readers.sqlite3) contains one row per product, with source URLs in a related table. Use the records to inspect the basis of the comparison. The matrix is an editorial interpretation of the records. The project question and done-check live in the [planning brief](https://github.com/rufuspollock/planning/blob/main/projects/2612-leafdesk-market.md).

Run `python3 scripts/build-market.py` from the project root after editing the catalog or analysis. It rebuilds the SQLite database and the local [Flowershow page](../site/blog/does-leafdesk-fill-a-gap.md). Example query:

```sql
SELECT name, price, portability FROM readers ORDER BY name;
```

Screenshot references point to original product interfaces or official galleries. Cached research images and provenance are under [screenshots](screenshots/). The website links to publisher imagery.

[Browse the screenshot gallery](GALLERY.md). The SQLite `screenshots` table joins each image, source page, caption and original URL to its reader record by name.
