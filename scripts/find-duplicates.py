#!/usr/bin/env python3
"""Find likely duplicate works in a LeafDesk library. Read-only: it never changes the library.

    python3 scripts/find-duplicates.py                  # summary and examples
    python3 scripts/find-duplicates.py --json out.json  # every group, for later merging
    python3 scripts/find-duplicates.py --library ~/.leafdesk/library --catalog PATH

Matches records in sources/*.md on four keys: the same file hash (attachment_sha256),
the same ISBN, the same DOI, and the same normalised main title plus first author's
surname. Records linked by any key form one group. Each group is then sorted by what
kind of duplicate it is (byte-identical, same edition, different editions, EPUB and PDF,
same item in two Zotero libraries, Apple Books and Zotero, already linked by edition_of)
and flagged when a member has no file or when more than one member has notes.

It also reads the app's search catalog (read-only) for other folders LeafDesk indexes,
such as ~/src/life-itself/library/books, and matches their books against the library,
because search shows both.

The script has no write mode: there is nothing to dry-run. --json writes only the
report file you name.
"""

import argparse
import hashlib
import json
import os
import re
import sqlite3
import sys
import unicodedata
from collections import Counter, defaultdict
from pathlib import Path


# ---------- front matter ----------

def unquote(v):
    v = v.strip()
    if len(v) >= 2 and v[0] == v[-1] == "'":
        return v[1:-1].replace("''", "'")
    if len(v) >= 2 and v[0] == v[-1] == '"':
        return v[1:-1]
    return v


def front_matter(text):
    """A small YAML subset: top-level scalars and lists; nested maps kept one level deep."""
    if not text.startswith("---"):
        return {}
    end = text.find("\n---", 3)
    if end < 0:
        return {}
    data, key, sub = {}, None, None
    for line in text[3:end].splitlines():
        if not line.strip():
            continue
        if not line.startswith(" ") and not line.startswith("-"):
            k, _, v = line.partition(":")
            key, sub = k.strip(), None
            v = v.strip()
            data[key] = unquote(v) if v else None
        elif line.lstrip().startswith("- ") and key:
            if not isinstance(data.get(key), list):
                data[key] = []
            data[key].append(unquote(line.lstrip()[2:]))
        elif line.startswith("  ") and key:
            k, _, v = line.strip().partition(":")
            if not isinstance(data.get(key), dict):
                data[key] = {}
            data[key][k.strip()] = unquote(v)
    return data


# ---------- normalising ----------

def fold(s):
    s = unicodedata.normalize("NFKD", s or "")
    s = "".join(c for c in s if not unicodedata.combining(c)).lower()
    s = s.replace("&", " and ")
    s = re.sub(r"[^a-z0-9]+", " ", s)
    return " ".join(s.split())


def volume(title):
    m = re.search(r"\b(?:vol(?:ume)?|v|part|book|tome)\.?\s*([0-9ivx]+)\b", fold(title))
    return m.group(1) if m else ""


def words(title):
    return set(main_title(title).split())


def similar(a, b):
    """Titles close enough that a shared ISBN or DOI is believable (Zotero has some wrong ones)."""
    wa, wb = words(a["title"]), words(b["title"])
    if not wa or not wb:
        return True
    return len(wa & wb) / len(wa | wb) >= 0.5 and volume(a["title"]) == volume(b["title"])


def main_title(title):
    t = title or ""
    t = re.sub(r"\s*\([^)]*\.(pdf|epub|docx?|djvu|mobi|azw3?)\)\s*$", "", t, flags=re.I)
    t = re.split(r"[:—–]| - ", t)[0]
    t = fold(t)
    t = re.sub(r"^(the|a|an) ", "", t)
    return t


def surname(authors):
    if not authors:
        return ""
    a = authors[0] if isinstance(authors, list) else authors
    a = a.strip()
    if "," in a:
        a = a.split(",")[0]
    else:
        a = a.split()[-1] if a.split() else ""
    return fold(a)


def isbn13(raw):
    out = set()
    for tok in re.findall(r"[0-9Xx][0-9Xx\- ]{8,20}[0-9Xx]", raw or ""):
        d = re.sub(r"[^0-9Xx]", "", tok).upper()
        if len(d) == 10:
            core = "978" + d[:9]
            s = sum((1 if i % 2 == 0 else 3) * int(c) for i, c in enumerate(core))
            out.add(core + str((10 - s % 10) % 10))
        elif len(d) == 13 and d.isdigit():
            out.add(d)
    return out


def doi(raw):
    if not raw:
        return None
    m = re.search(r"10\.\d{4,9}/\S+", raw)
    return m.group(0).lower().rstrip(".") if m else None


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


# ---------- loading ----------

def count_notes(notes_md, notes_jsonl):
    """Highlights and notes, not the header or reading-position lines."""
    if notes_jsonl.exists():
        n = 0
        for line in notes_jsonl.read_text(errors="replace").splitlines():
            try:
                o = json.loads(line)
            except ValueError:
                continue
            if isinstance(o, dict) and "id" in o and "leafdesk" not in o and "removed" not in o:
                n += 1
        return n
    if notes_md.exists():
        return notes_md.read_text(errors="replace").count("\n## ")
    return 0


def load_records(lib):
    recs = []
    src = lib / "sources"
    for p in sorted(src.glob("*.md")):
        if p.name.endswith(".notes.md"):
            continue
        fm = front_matter(p.read_text(errors="replace"))
        if fm.get("type") != "leafdesk-source":
            continue
        stem = p.stem
        notes_md = src / f"{stem}.notes.md"
        notes_jsonl = src / f"{stem}.notes.jsonl"
        n_notes = count_notes(notes_md, notes_jsonl)
        att = fm.get("attachment") or ""
        authors = fm.get("authors") or []
        if isinstance(authors, str):
            authors = [authors]
        z = fm.get("zotero") if isinstance(fm.get("zotero"), dict) else {}
        recs.append({
            "where": "library",
            "stem": stem,
            "title": fm.get("title") or "",
            "authors": authors,
            "year": fm.get("year") or "",
            "publisher": fm.get("publisher") or z.get("publisher") or "",
            "edition": z.get("edition") or "",
            "source": fm.get("source") or "",
            "zlib": fm.get("library") or "",
            "format": Path(att).suffix.lstrip(".").lower() if att else "",
            "sha": fm.get("attachment_sha256") or "",
            "isbn": sorted(isbn13(" ".join(filter(None, [fm.get("isbn") or "", z.get("ISBN") or ""])))),
            "doi": doi(fm.get("doi") or z.get("DOI") or ""),
            "edition_of": (re.findall(r"\[\[([^\]|]+)", fm.get("edition_of") or "") or [None])[0],
            "apple_books": fm.get("apple_books") or "",
            "collections": fm.get("collections") or [],
            "notes": n_notes,
            "has_file": bool(att),
            "file_here": bool(att) and (src / att).exists(),
        })
    return recs


def load_other_folders(catalog, lib):
    """Books in other folders the app indexes, from its search catalog (opened read-only)."""
    if not catalog or not Path(catalog).exists():
        return []
    con = sqlite3.connect(f"file:{catalog}?mode=ro", uri=True)
    sources = str(lib / "sources")
    roots = [r for (r,) in con.execute("select path from roots where folder=1") if r != sources]
    out = []
    for path, fmt, title, author in con.execute(
        "select w.path, w.format, c.c0, c.c1 from works w join catalog_content c on c.id=w.id"
    ):
        if not any(path.startswith(r + "/") for r in roots):
            continue
        if "/Examples/" in path:
            continue
        p = Path(path)
        sha = sha256(p) if p.is_file() else ""
        out.append({
            "where": next(r for r in roots if path.startswith(r + "/")),
            "stem": path,
            "title": title or p.stem,
            "authors": [a.strip() for a in (author or "").split(";") if a.strip()] or ([author] if author else []),
            "year": "", "publisher": "", "edition": "", "source": "folder", "zlib": "",
            "format": fmt.lower(), "sha": sha, "isbn": [], "doi": None, "edition_of": None,
            "apple_books": "", "collections": [],
            "notes": count_notes(Path(path + ".notes.md"), Path(path + ".notes.jsonl")), "has_file": True, "file_here": p.is_file(),
        })
    return out


# ---------- grouping ----------

class DSU:
    def __init__(self, n):
        self.p = list(range(n))

    def find(self, x):
        while self.p[x] != x:
            self.p[x] = self.p[self.p[x]]
            x = self.p[x]
        return x

    def union(self, a, b):
        a, b = self.find(a), self.find(b)
        if a != b:
            self.p[b] = a


def groups(recs):
    dsu = DSU(len(recs))
    keys = defaultdict(list)
    for i, r in enumerate(recs):
        if r["sha"]:
            keys[("sha", r["sha"])].append(i)
        for n in r["isbn"]:
            keys[("isbn", n)].append(i)
        if r["doi"]:
            keys[("doi", r["doi"])].append(i)
        t = main_title(r["title"])
        s = surname(r["authors"])
        # Short or generic titles match too much on their own; demand a surname and some length.
        if s and len(t) >= 8 and len(t.split()) >= 2:
            keys[("title", t, s, volume(r["title"]))].append(i)
    why = defaultdict(set)
    for k, idx in keys.items():
        if len(idx) < 2:
            continue
        if k[0] in ("isbn", "doi"):
            # Link only pairs whose titles agree, so one wrong ISBN cannot chain two books.
            pairs = [(x, y) for n, x in enumerate(idx) for y in idx[n + 1:] if similar(recs[x], recs[y])]
        else:
            pairs = [(idx[0], y) for y in idx[1:]]
        for x, y in pairs:
            dsu.union(x, y)
            why[x].add(k[0])
            why[y].add(k[0])
    out = defaultdict(list)
    for i in range(len(recs)):
        out[dsu.find(i)].append(i)
    return [g for g in out.values() if len(g) > 1], why


def classify(g, recs):
    rs = [recs[i] for i in g]
    tags = []
    lib = [r for r in rs if r["where"] == "library"]
    other = [r for r in rs if r["where"] != "library"]
    if other and lib:
        tags.append("also in another indexed folder")
    if len(other) > 1 and not lib:
        tags.append("twice in another indexed folder")
    shas = Counter(r["sha"] for r in rs if r["sha"])
    if any(c > 1 for c in shas.values()):
        tags.append("byte-identical file")
    stems = {r["stem"] for r in lib}
    if any(r["edition_of"] in stems for r in lib):
        tags.append("already linked (edition_of)")
    fmts = {r["format"] for r in rs if r["format"]}
    if len(fmts) > 1:
        tags.append("different formats (" + "+".join(sorted(fmts)) + ")")
    srcs = {r["source"] for r in lib}
    if "apple-books" in srcs and "zotero" in srcs:
        tags.append("Apple Books and Zotero")
    zlibs = {r["zlib"] for r in lib if r["source"] == "zotero" and r["zlib"]}
    if len(zlibs) > 1:
        tags.append("in two Zotero libraries")
    isbns = [set(r["isbn"]) for r in rs if r["isbn"]]
    years = {str(r["year"])[:4] for r in rs if r["year"]}
    if (len(isbns) > 1 and not set.intersection(*isbns)) or len(years) > 1:
        tags.append("different editions (ISBN or year differ)")
    if any(not r["has_file"] for r in lib):
        tags.append("a record with no file")
    if sum(1 for r in rs if r["notes"]) > 1:
        tags.append("notes split across records")
    elif any(r["notes"] for r in rs):
        tags.append("notes on one record")
    return tags


def cause(tags, rs):
    """One main cause per group, for the headline table."""
    if "also in another indexed folder" in tags or "twice in another indexed folder" in tags:
        return "Another indexed folder holds the same book"
    if "already linked (edition_of)" in tags:
        return "Second file of one work, already linked by edition_of"
    if "Apple Books and Zotero" in tags:
        return "Apple Books and Zotero both brought it in"
    if "in two Zotero libraries" in tags:
        return "Same item in two Zotero libraries"
    srcs = {r["source"] for r in rs}
    if srcs == {"zotero"}:
        return "Two Zotero items in one library"
    return "Other (drop, paste or mixed)"


def kind(rs):
    """What the copies are to each other, for deciding how to merge (one per group).

    "Same edition" needs evidence: a shared ISBN, or the same year on both. Without it the
    edition is unknown until the books' own metadata or text is compared.
    """
    filed = [r for r in rs if r["has_file"]]
    if not filed:
        return "No file on any copy (Zotero entries only)"
    if len(filed) < 2:
        return "Extra record with no file beside one with a file"
    shas = {r["sha"] for r in filed if r["sha"]}
    if len(shas) == 1 and all(r["sha"] for r in filed):
        return "Byte-identical file (same bytes, by stored or computed SHA-256)"
    fmts = {r["format"] for r in filed}
    isbns = [set(r["isbn"]) for r in filed if r["isbn"]]
    years = [str(r["year"])[:4] for r in filed if r["year"]]
    eds = {fold(r["edition"]) for r in filed if r["edition"]}
    if (len(isbns) > 1 and not set.intersection(*isbns)) or len(set(years)) > 1 or len(eds) > 1:
        return "Different editions (ISBN, year or edition differ)"
    same = (len(isbns) == len(filed) and set.intersection(*isbns)) or (len(years) == len(filed))
    if len(fmts) > 1:
        return ("Same edition" if same else "Edition unknown") + ", EPUB and PDF"
    return ("Same edition" if same else "Edition unknown") + " and format, different bytes"


def describe(r):
    bits = [r["format"].upper() or "no file", r["source"] if r["where"] == "library" else "folder"]
    if r["zlib"]:
        bits.append(r["zlib"])
    if r["year"]:
        bits.append(str(r["year"]))
    if r["isbn"]:
        bits.append("ISBN " + ",".join(r["isbn"]))
    if r["notes"]:
        bits.append(f"{r['notes']} notes")
    return f"{r['title'][:70]} — {', '.join(r['authors'][:1])} [{' · '.join(bits)}]"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--library", default=os.path.expanduser("~/.leafdesk/library"))
    ap.add_argument("--catalog", default=os.path.expanduser("~/Library/Application Support/Leafdesk/catalog.sqlite3"))
    ap.add_argument("--json", help="write every group here (the only thing this script writes)")
    ap.add_argument("--examples", type=int, default=4)
    a = ap.parse_args()
    lib = Path(a.library).expanduser()
    recs = load_records(lib)
    folder = load_other_folders(a.catalog, lib)
    allr = recs + folder
    gs, why = groups(allr)

    # Byte-identical files in files/ under different names (only those held on this Mac).
    by_hash = defaultdict(list)
    for p in sorted((lib / "files").glob("*")):
        if p.is_file():
            by_hash[sha256(p)].append(p.name)
    same_bytes_local = {h: n for h, n in by_hash.items() if len(n) > 1}

    print(f"Library: {len(recs)} records ({sum(r['has_file'] for r in recs)} with a file, "
          f"{sum(r['file_here'] for r in recs)} of those on this Mac); "
          f"{sum(1 for r in recs if r['notes'])} with notes.")
    print(f"Other indexed folders: {len(folder)} books.")
    lib_groups = [g for g in gs if any(allr[i]["where"] == "library" for i in g)]
    extra = sum(len([i for i in g if allr[i]["where"] == "library"]) - 1 for g in lib_groups
                if len([i for i in g if allr[i]["where"] == "library"]) > 1)
    print(f"Duplicate groups: {len(gs)}  (library records that are extra copies: {extra})")
    print(f"files/ on this Mac: {sum(len(n) for n in by_hash.values())} files, "
          f"{len(same_bytes_local)} sets byte-identical under different names.\n")

    by_key = Counter()
    for g in gs:
        for k in set().union(*(why[i] for i in g)):
            by_key[k] += 1
    print("Groups found by key (a group can count under several):")
    for k, n in by_key.most_common():
        print(f"  {k:6} {n}")

    tagc, causec, kindc, examples = Counter(), Counter(), Counter(), defaultdict(list)
    kind_ex = defaultdict(list)
    report = []
    for g in gs:
        rs = [allr[i] for i in g]
        tags = classify(g, allr)
        c = cause(tags, rs)
        causec[c] += 1
        for t in tags:
            tagc[t] += 1
        k = kind(rs)
        kindc[k] += 1
        kind_ex[k].append(rs)
        examples[c].append(rs)
        report.append({"cause": c, "kind": k, "tags": tags, "members": rs})

    print("\nMain cause (one per group):")
    for c, n in causec.most_common():
        print(f"  {n:4}  {c}")
    print("\nWhat the copies are to each other (one per group):")
    for k, n in kindc.most_common():
        print(f"  {n:4}  {k}")
    print("\nTraits (a group can have several):")
    for t, n in tagc.most_common():
        print(f"  {n:4}  {t}")

    print("\nExamples:")
    for c, _ in causec.most_common():
        print(f"\n## {c}")
        # Prefer groups with notes, then books (ISBN), so Rufus recognises them.
        ex = sorted(examples[c], key=lambda rs: (-sum(r["notes"] for r in rs), -sum(bool(r["isbn"]) for r in rs)))
        for rs in ex[: a.examples]:
            for r in rs:
                print("   - " + describe(r))
            print()

    print("Examples by what the copies are:")
    for k, _ in kindc.most_common():
        print(f"\n## {k}")
        ex = sorted(kind_ex[k], key=lambda rs: (-sum(r["notes"] for r in rs), -sum(bool(r["isbn"]) for r in rs)))
        for rs in ex[: a.examples]:
            for r in rs:
                print("   - " + describe(r))
            print()

    if same_bytes_local:
        print("Byte-identical files in files/ under different names:")
        for h, names in same_bytes_local.items():
            print("   " + " = ".join(names))

    if a.json:
        Path(a.json).write_text(json.dumps(report, indent=1, default=list))
        print(f"\nWrote {len(report)} groups to {a.json}")


if __name__ == "__main__":
    sys.exit(main())
