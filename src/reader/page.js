(() => {
  "use strict";
  // EPUBs may use the same element IDs as the reader. Bind the controls before inserting book content.
  const controls = new Map(
    Array.from(document.querySelectorAll("[id]"), (node) => [node.id, node]),
  );
  const $ = (id) => controls.get(id);
  const post = (message) =>
    window.chrome?.webview ? window.chrome.webview.postMessage(JSON.stringify(message)) :
    window.ipc ? window.ipc.postMessage(JSON.stringify(message)) : window.webkit.messageHandlers.leafdesk.postMessage(message);
  // Windows and Linux, where the page sits in a window of its own inside the app's.
  const beside = !!(window.chrome?.webview || window.ipc);
  const root = document.documentElement,
    text = $("text"),
    reading = $("reading"),
    leaf = $("leaf"),
    tools = $("selectionTools");
  // Under this width there is no room for a margin, so notes fold under their paragraph.
  const MARGIN_FROM = 912;
  let chapter = 0,
    ids = [],
    titles = [],
    continued = [], // files that carry on the chapter before them
    contents = [], // the book's own table of contents
    notes = [],
    copy = false, // another copy of a library book, sharing that book's notes
    selection = null,
    marked = null, // the highlight the tools are open on
    picked = null, // the picture the tools are open on, not highlighted yet
    editing = null, // id of the note being typed
    wantEdit = false, // a new note is being saved; put the caret in it when it lands
    found = null,
    foundTimer;
  let locations = new Map(),
    noteNodes = new Map(),
    folded = new Map(),
    fontSize = 18,
    pdf = false,
    wide = true,
    savedLine = "",
    savedShown = false,
    saveTimer,
    typeTimer,
    statusTimer,
    restoring = true;
  // The chapters on the page, in order. More are added as the reader nears an end.
  let parts = [],
    stack = 0, // counts the times the page has been filled afresh
    turn = 0, // which page the app last sent, so a late word about an older one is ignored
    held = null; // a chapter just gone to, which is the current one until the reader scrolls
  // Room above the first line shown.
  const LEAD = 26;
  const partAt = (index) => parts.find((p) => p.index === index);
  function partOf(node) {
    const el = node?.nodeType === Node.TEXT_NODE ? node.parentElement : node;
    const section = el?.closest?.(".chapter");
    return section ? parts.find((p) => p.node === section) : undefined;
  }
  // Finding words in the book. The matches are worked out in src/reader/find.rs; the page
  // draws those in the chapters it holds and knows the way back.
  const find = {
    ranges: [], // the matches in the chapters on the page, in order
    current: null, // the current match: its chapter, and which of that chapter's it is
    waiting: null, // what was found while a chapter was being set
    key: "", // tells one search's matches from another's
    now: -1, // which of them is the current one
    jumped: false, // the current match was gone to, so the place shown is a look, not reading
    origin: null, // where the reader was when the bar opened
    drawn: null, // how far the drawn matches reach, when there are too many to draw at once
    leaving: 0,
    query: "", // the words last looked for
    said: "",
  };

  function element(tag, value, cls) {
    const node = document.createElement(tag);
    if (value !== undefined) node.textContent = value;
    if (cls) node.className = cls;
    return node;
  }
  function status(message) {
    toast(message, []);
  }
  // A message at the foot of the page, with buttons when there is something to do about it.
  // A sticky one (publishing) stays until the next message.
  function toast(message, actions, sticky) {
    const box = $("status");
    box.replaceChildren(element("span", message));
    box.classList.toggle("busy", !!sticky);
    for (const [label, act] of actions) {
      const b = element("button", label);
      b.onclick = () => {
        box.hidden = true;
        act();
      };
      box.append(b);
    }
    box.hidden = !message;
    clearTimeout(statusTimer);
    if (!sticky)
      statusTimer = setTimeout(() => {
        box.hidden = true;
      }, actions.length ? 12000 : 6500);
  }
  // Pages on the shares site: link by note id, the book's own page under "".
  let shared = {};
  // The book's title and authors, for quote cards; and whether a card carries the LeafDesk mark.
  let book = {},
    cardMark = true,
    cardFrom = null, // what the ⋯ choices make a card of, kept while they show
    bookCover = null, // the book's own cover, when it has one good enough for a card
    cardCover = true,
    cardTall = false, // portrait (1080x1350, for Instagram) rather than wide
    cardNote = true; // the reader's own note under the quote
  try {
    cardCover = localStorage.getItem("leafdesk.cardCover") !== "0";
    cardTall = localStorage.getItem("leafdesk.cardTall") === "1";
    cardNote = localStorage.getItem("leafdesk.cardNote") !== "0";
  } catch {}
  // Draw the card and hand it to the app, to copy or to save.
  function makeCard(from, save) {
    if (!from || !window.leafdeskCard) return;
    window.leafdeskCard
      .png({
        quote: from.quote,
        comment: cardNote ? from.comment : "",
        title: book.title || "",
        authors: book.authors || "",
        mark: cardMark,
        cover: cardCover ? bookCover : null,
        layout: "left",
        shape: cardTall ? "portrait" : "wide",
      })
      .then((png) => {
        const stem = (book.title || "Quote").replace(/[\\/:*?"<>|]+/g, "").slice(0, 60).trim();
        post({ action: "card", png, save, name: `${stem || "Quote"} quote.png` });
      });
  }
  // A card's words: the marked note's, with its comment, or else the words selected.
  function cardSource() {
    if (marked) {
      const note = notes.find((n) => n.id === marked);
      return note?.exact ? { quote: note.exact, comment: note.body || "" } : null;
    }
    const range = getSelection().rangeCount ? getSelection().getRangeAt(0) : null;
    const words = range && !range.collapsed ? plainText(range) : "";
    return words.trim() ? { quote: words, comment: "" } : null;
  }
  try {
    cardMark = localStorage.getItem("leafdesk.cardMark") !== "0";
  } catch {}

  // ---- where a passage is: offsets into the chapter's text ----
  function indexText(part) {
    const walker = document.createTreeWalker(part.body, NodeFilter.SHOW_TEXT);
    const nodes = [],
      parts = [];
    let offset = 0,
      node;
    while ((node = walker.nextNode())) {
      nodes.push({ node, offset });
      parts.push(node.data);
      offset += node.length;
    }
    const joined = parts.join(""),
      astral = [];
    // UTF-16 DOM offsets differ from Web Annotation positions only after supplementary characters.
    for (let i = 0; i < joined.length; i++)
      if (joined.codePointAt(i) > 0xffff) {
        astral.push(i - astral.length);
        i++;
      }
    part.cached = { nodes, joined, astral };
  }
  function rangeAt(part, start, end) {
    const { cached } = part;
    const range = document.createRange();
    function point(offset, isEnd) {
      // A start at a boundary belongs to the next text node. An end stays in the node that
      // holds its last character, so a passage never reaches into the paragraph after it.
      let lo = 0,
        hi = cached.nodes.length;
      while (lo < hi) {
        const mid = (lo + hi) >> 1;
        const at = cached.nodes[mid].offset;
        if (isEnd ? at < offset : at <= offset) lo = mid + 1;
        else hi = mid;
      }
      const entry = cached.nodes[Math.max(0, lo - 1)];
      return [entry.node, offset - entry.offset];
    }
    range.setStart(...point(start));
    range.setEnd(...point(end, end > start));
    return range;
  }
  // ---- pictures: kept with the note when a passage has them, or highlighted on their own ----
  // Ornaments and letters drawn as pictures are left out. A PDF page is one picture itself.
  const isPicture = (node) =>
    !pdf && node?.tagName === "IMG" && !!node.dataset.src && node.width >= 40 && node.height >= 40;
  const picturesIn = (part, range) =>
    Array.from(part.body.querySelectorAll("img")).filter(
      (img) => isPicture(img) && range.intersectsNode(img),
    );
  function describe(img) {
    const said = img.closest("figure")?.querySelector("figcaption")?.textContent || img.alt || "";
    return { src: img.dataset.src, alt: [...said.replace(/\s+/g, " ").trim()].slice(0, 200).join("") };
  }
  function textBefore(part, node) {
    const head = document.createRange();
    head.selectNodeContents(part.body);
    head.setEndBefore(node);
    return head.toString();
  }
  // Pictures with no words among them: the place is where the first stands in the text.
  function anchorPictures(part, images) {
    const before = textBefore(part, images[0]),
      start = [...before].length;
    return {
      chapter: ids[part.index],
      exact: "",
      prefix: [...before].slice(-40).join(""),
      suffix: [...part.cached.joined.slice(before.length)].slice(0, 40).join(""),
      start,
      end: start,
      pictures: images.map(describe),
    };
  }
  function resolvePictures(note, part) {
    const all = Array.from(part.body.querySelectorAll("img[data-src]")),
      wanted = note.pictures?.map((p) => p.src) || [];
    let first = null,
      nearest = Infinity;
    for (const img of all) {
      if (img.dataset.src !== wanted[0]) continue;
      const away = Math.abs([...textBefore(part, img)].length - note.start);
      if (away < nearest) [first, nearest] = [img, away];
    }
    if (!first) return null;
    let last = first;
    for (const src of wanted.slice(1))
      last = all.slice(all.indexOf(last) + 1).find((img) => img.dataset.src === src) || last;
    const range = document.createRange();
    range.setStartBefore(first);
    range.setEndAfter(last);
    return range;
  }
  function pickPicture(img) {
    const part = partOf(img);
    if (!part) return;
    pick(img, anchorPictures(part, [img]));
  }
  function pick(node, anchor) {
    picked = node;
    marked = null;
    selection = anchor;
    showTools(
      [
        ["highlight", "Highlight", "H"],
        ["annotate", "Note", "N"],
      ],
      node.getBoundingClientRect(),
    );
    drawMarks();
  }

  // ---- a figure on a PDF page: the page is one picture, so the reader draws a box round it ----
  // Boxes are kept in ten-thousandths of the page, whatever size it is shown at.
  const WHOLE = 10000;
  let drawing = null, // the box being drawn
    drew = false; // the click that ends a drag is not a click on the page
  function areaNode(sheet, area) {
    const node = element("i", undefined, "pdf-area");
    placeArea(node, area);
    // Under the words, which stay selectable, and after the other boxes: put in before one, it
    // would come into the range that marks it.
    sheet.insertBefore(node, sheet.querySelector(":scope > :not(.pdf-area)"));
    return node;
  }
  function placeArea(node, area) {
    ["left", "top", "width", "height"].forEach((side, i) => {
      node.style[side] = area[i] / (WHOLE / 100) + "%";
    });
  }
  // Every word on the page and its box, as parts of the page.
  function sheetWords(sheet) {
    if (!sheet.words) {
      const page = sheet.getBoundingClientRect();
      sheet.words = Array.from(sheet.querySelectorAll(".pdf-word"), (node) => {
        const box = node.getBoundingClientRect();
        return {
          node,
          left: (box.left - page.left) / page.width,
          right: (box.right - page.left) / page.width,
          top: (box.top - page.top) / page.height,
          bottom: (box.bottom - page.top) / page.height,
        };
      });
    }
    return sheet.words;
  }
  // The sheet, when a drag from here would draw a box: from clear space, or anywhere with ⌥.
  // Near words, and in the side margins level with a line, a drag selects text as ever.
  function drawable(e) {
    const sheet = pdf && e.target.closest?.(".pdf-sheet");
    if (!sheet || !text.contains(sheet)) return null;
    if (e.altKey) return sheet;
    const page = sheet.getBoundingClientRect(),
      x = (e.clientX - page.left) / page.width,
      y = (e.clientY - page.top) / page.height,
      nearX = 10 / page.width,
      nearY = 10 / page.height,
      words = sheetWords(sheet);
    let first = 1,
      last = 0,
      level = false;
    for (const w of words) {
      first = Math.min(first, w.left);
      last = Math.max(last, w.right);
      if (y < w.top - nearY || y > w.bottom + nearY) continue;
      level = true;
      if (x > w.left - nearX && x < w.right + nearX) return null;
    }
    return level && (x < first || x > last) ? null : sheet;
  }
  document.addEventListener("mousedown", (e) => {
    drew = false;
    drawing = null;
    const sheet = e.button === 0 && !tools.contains(e.target) && drawable(e);
    if (!sheet) return;
    e.preventDefault();
    if (editing) document.activeElement.blur();
    hideTools(); // whatever they were open on, the box is what is meant now
    getSelection().removeAllRanges();
    reading.focus({ preventScroll: true });
    drawing = { sheet, x: e.clientX, y: e.clientY, node: null, area: null };
  });
  document.addEventListener("mousemove", (e) => {
    if (!drawing) {
      const sheet = pdf && !e.buttons && e.target.closest?.(".pdf-sheet");
      if (sheet) sheet.classList.toggle("drawable", !!drawable(e));
      return;
    }
    const { sheet, x, y } = drawing;
    if (!drawing.node && Math.hypot(e.clientX - x, e.clientY - y) < 6) return;
    const page = sheet.getBoundingClientRect(),
      part = (at, from, size) =>
        Math.round(Math.max(0, Math.min(1, (at - from) / size)) * WHOLE),
      xs = [part(x, page.left, page.width), part(e.clientX, page.left, page.width)],
      ys = [part(y, page.top, page.height), part(e.clientY, page.top, page.height)];
    drawing.area = [
      Math.min(...xs),
      Math.min(...ys),
      Math.abs(xs[1] - xs[0]),
      Math.abs(ys[1] - ys[0]),
    ];
    if (!drawing.node) {
      drawing.node = areaNode(sheet, drawing.area);
      drawing.node.classList.add("drawing");
    } else placeArea(drawing.node, drawing.area);
  });
  document.addEventListener("mouseup", () => {
    const done = drawing;
    drawing = null;
    if (!done?.node) return;
    drew = true;
    done.node.classList.remove("drawing");
    const box = done.node.getBoundingClientRect();
    if (box.width < 24 || box.height < 24) return done.node.remove();
    pickArea(done.sheet, done.node, done.area);
  });
  async function pickArea(sheet, node, area) {
    const part = partOf(sheet);
    picked = node;
    drawMarks();
    let data;
    try {
      data = await cut(sheet, area);
    } catch {
      if (picked === node) hideTools();
      return status("Couldn’t read this part of the page.");
    }
    // Dismissed, or the page turned, while it was being cut out.
    if (picked !== node || !node.isConnected) return;
    const next = sheetWords(sheet).find((w) => w.top * WHOLE >= area[1]),
      before = next ? textBefore(part, next.node) : part.cached.joined,
      start = [...before].length;
    pick(node, {
      chapter: ids[part.index],
      exact: "",
      prefix: [...before].slice(-40).join(""),
      suffix: [...part.cached.joined.slice(before.length)].slice(0, 40).join(""),
      start,
      end: start,
      pictures: [
        { src: ids[part.index], alt: captionNear(sheet, area) || titles[part.index], data },
      ],
      area,
    });
  }
  // The part of the page's picture inside the box, as base64 JPEG.
  async function cut(sheet, [left, top, width, height]) {
    const page = new Image();
    page.src = sheet.style.backgroundImage.replace(/^url\(["']?|["']?\)$/g, "");
    await page.decode();
    const across = page.naturalWidth / WHOLE,
      down = page.naturalHeight / WHOLE,
      canvas = document.createElement("canvas");
    canvas.width = Math.max(1, Math.round(width * across));
    canvas.height = Math.max(1, Math.round(height * down));
    canvas
      .getContext("2d")
      .drawImage(page, left * across, top * down, width * across, height * down, 0, 0, canvas.width, canvas.height);
    return canvas.toDataURL("image/jpeg", 0.92).split(",")[1];
  }
  // "Figure 3. Rainfall by month", when a line that starts so is in the box or just by it.
  function captionNear(sheet, area) {
    const [left, top, width, height] = area.map((n) => n / WHOLE),
      words = sheetWords(sheet),
      at = words.findIndex(
        (w, i) =>
          /^(fig(ure|\.)?|table|chart|plate|exhibit|map|diagram)$/i.test(w.node.textContent.trim()) &&
          /^[\dA-Z][\w.:–-]*$/.test(words[i + 1]?.node.textContent.trim() || "") &&
          w.right > left &&
          w.left < left + width &&
          w.top > top - 0.06 &&
          w.top < top + height + 0.06 &&
          // The start of a line, not a mention in a sentence.
          !(words[i - 1] && Math.abs(words[i - 1].top - w.top) < 0.004 && w.left - words[i - 1].right < 0.02),
      );
    if (at < 0) return "";
    const said = [];
    for (let i = at; i < words.length; i++) {
      const w = words[i],
        was = words[i - 1];
      // A new paragraph, or the next column.
      if (i > at && (w.top - was.top > (was.bottom - was.top) * 1.9 || w.top < was.top - 0.01)) break;
      said.push(w.node.textContent.trim());
      const line = said.join(" ");
      if (line.length > 200) return line.slice(0, 199).trimEnd() + "…";
      if (said.length > 3 && /[.?!]$/.test(line)) break;
    }
    return said.join(" ");
  }
  function resolveArea(note, part) {
    const sheet = part.body.querySelector(".pdf-sheet");
    if (!sheet) return null;
    if (copy) {
      // Another copy of the book may have something else on this page: the words must agree.
      const squash = (s) => s.replace(/\s+/g, "");
      if (!squash(part.cached.joined).includes(squash(note.prefix + note.suffix))) return null;
    }
    const range = document.createRange();
    range.selectNode(areaNode(sheet, note.area));
    return range;
  }
  function anchorSelection() {
    const sel = getSelection();
    if (!sel.rangeCount || sel.isCollapsed) return null;
    const r = sel.getRangeAt(0).cloneRange();
    if (!text.contains(r.startContainer) || !text.contains(r.endContainer))
      return null;
    // A note belongs to one chapter: a selection that runs on into the next stops at its end.
    const part = partOf(r.startContainer);
    if (!part) return null;
    if (!part.body.contains(r.startContainer)) {
      // From the heading: start at the first words shown, not the book's own hidden heading.
      const first = part.cached.nodes.find((n) => n.node.data.trim() && !n.node.parentElement.closest("[hidden]"));
      r.setStart(first ? first.node : part.body, 0);
    }
    if (!part.body.contains(r.endContainer)) r.setEnd(part.body, part.body.childNodes.length);
    const head = document.createRange();
    head.selectNodeContents(part.body);
    head.setEnd(r.startContainer, r.startOffset);
    const before = head.toString(),
      exact = r.toString(),
      start = [...before].length;
    const images = picturesIn(part, r);
    if (!exact.trim()) return images.length ? anchorPictures(part, images) : null;
    const after = part.cached.joined.slice(before.length + exact.length);
    return {
      chapter: ids[part.index],
      exact,
      prefix: [...before].slice(-40).join(""),
      suffix: [...after].slice(0, 40).join(""),
      start,
      end: start + [...exact].length,
      pictures: images.map(describe),
    };
  }
  function resolve(note, part) {
    const { cached } = part;
    const content = cached.joined;
    if (!note.exact) return note.area ? resolveArea(note, part) : resolvePictures(note, part);
    if (!cached.nodes.length || !note.exact) return null;
    let lo = 0,
      hi = cached.astral.length;
    while (lo < hi) {
      const mid = (lo + hi) >> 1;
      if (cached.astral[mid] < note.start) lo = mid + 1;
      else hi = mid;
    }
    const pos = note.start + lo;
    if (
      content.startsWith(note.exact, pos) &&
      content.slice(0, pos).endsWith(note.prefix) &&
      content.startsWith(note.suffix, pos + note.exact.length)
    )
      return rangeAt(part, pos, pos + note.exact.length);
    // Editions can be edited. Match context, and leave an ambiguous note unattached.
    let index = -1,
      winner = -1,
      high = -1,
      tied = false;
    while ((index = content.indexOf(note.exact, index + 1)) !== -1) {
      const prefix = note.prefix || "",
        suffix = note.suffix || "";
      let left = 0,
        right = 0;
      while (
        left < prefix.length &&
        content[index - left - 1] === prefix[prefix.length - left - 1]
      )
        left++;
      while (
        right < suffix.length &&
        content[index + note.exact.length + right] === suffix[right]
      )
        right++;
      if (left + right > high) {
        high = left + right;
        winner = index;
        tied = false;
      } else if (left + right === high) tied = true;
    }
    if (winner >= 0 && !tied) return rangeAt(part, winner, winner + note.exact.length);
    return winner < 0 ? looseMatch(part, note.exact) : null;
  }
  // Another copy of the book may space its paragraphs differently: match the words alone,
  // and only where they appear once.
  function looseMatch(part, exact) {
    const { cached } = part;
    if (!cached.loose) {
      const chars = [],
        map = [];
      const all = cached.joined;
      for (let i = 0; i < all.length; i++)
        if (!/\s/.test(all[i])) {
          chars.push(all[i]);
          map.push(i);
        }
      cached.loose = { text: chars.join(""), map };
    }
    const want = exact.replace(/\s+/g, "");
    if (!want) return null;
    const { text, map } = cached.loose;
    const at = text.indexOf(want);
    if (at < 0 || text.indexOf(want, at + 1) !== -1) return null;
    return rangeAt(part, map[at], map[at + want.length - 1] + 1);
  }
  // The boxes of the text itself, line by line. Whole element boxes can include margins or
  // the unselected ends of lines when a range crosses paragraphs.
  function lineBoxes(range) {
    const boxes = [];
    const walker = document.createTreeWalker(
      range.commonAncestorContainer,
      NodeFilter.SHOW_TEXT,
      {
        acceptNode: (node) =>
          range.intersectsNode(node)
            ? NodeFilter.FILTER_ACCEPT
            : NodeFilter.FILTER_REJECT,
      },
    );
    let node =
      range.commonAncestorContainer.nodeType === Node.TEXT_NODE
        ? range.commonAncestorContainer
        : walker.nextNode();
    while (node) {
      const part = document.createRange();
      part.setStart(node, node === range.startContainer ? range.startOffset : 0);
      part.setEnd(node, node === range.endContainer ? range.endOffset : node.length);
      if (!part.collapsed)
        for (const box of part.getClientRects())
          if (box.width >= 0.1 && box.height >= 0.1)
            boxes.push({ left: box.left, right: box.right, top: box.top, bottom: box.bottom });
      node = walker.nextNode();
    }
    // Join the pieces of one line so the wash has no seams between words or styles.
    const lines = [];
    for (const box of boxes) {
      const gap = pdf ? (box.bottom - box.top) * 0.7 : 1.5;
      const line = lines.find(
        (l) =>
          Math.abs(l.top - box.top) < 3 &&
          Math.abs(l.bottom - box.bottom) < 3 &&
          box.left <= l.right + gap &&
          box.right >= l.left - gap,
      );
      if (line) {
        line.left = Math.min(line.left, box.left);
        line.right = Math.max(line.right, box.right);
        line.top = Math.min(line.top, box.top);
        line.bottom = Math.max(line.bottom, box.bottom);
      } else lines.push(box);
    }
    return lines;
  }
  // The chapter a note's words are in here: its own, or, for a note made in another copy of
  // the book whose chapters have other names, the one that has the same words.
  const chapterOf = (note) => note.here || note.chapter;
  function paint() {
    locations.clear();
    for (const node of text.querySelectorAll(".pdf-area")) if (node !== picked) node.remove();
    const shown = new Map(parts.map((p) => [ids[p.index], p]));
    for (const note of notes) {
      const part = shown.get(chapterOf(note));
      const range = part && resolve(note, part);
      if (range) locations.set(note.id, range);
    }
    arrange();
  }
  function drawMarks() {
    const layer = $("highlights"),
      origin = layer.getBoundingClientRect(),
      batch = document.createDocumentFragment(),
      pad = pdf ? 0 : 2;
    function draw(range, cls) {
      for (const box of lineBoxes(range)) {
        const mark = document.createElement("i");
        if (cls) mark.className = cls;
        mark.style.left = box.left - origin.left + "px";
        mark.style.top = box.top - origin.top - pad + "px";
        mark.style.width = box.right - box.left + "px";
        mark.style.height = box.bottom - box.top + pad * 2 + "px";
        batch.append(mark);
      }
    }
    // A picture has no lines to wash, so it is framed in the highlight's colour.
    function frame(img, cls) {
      const box = img.getBoundingClientRect(),
        mark = element("i", undefined, "picture" + cls);
      mark.style.left = box.left - origin.left + "px";
      mark.style.top = box.top - origin.top + "px";
      mark.style.width = box.width + "px";
      mark.style.height = box.height + "px";
      batch.append(mark);
    }
    for (const [id, range] of locations) {
      const note = notes.find((n) => n.id === id);
      if (!note?.pictures?.length) {
        draw(range, "");
        continue;
      }
      if (note.exact) draw(range, "");
      if (note.area) {
        frame(range.startContainer.childNodes[range.startOffset], "");
        continue;
      }
      const kept = new Set(note.pictures.map((p) => p.src));
      for (const img of picturesIn(partOf(range.startContainer), range))
        if (kept.has(img.dataset.src)) frame(img, "");
    }
    if (picked?.isConnected) frame(picked, " picked");
    if (found) draw(found, "found");
    layer.replaceChildren(batch);
    drawFinds();
  }

  // ---- find in the book ----
  function findOpen() {
    return !$("find").hidden && !$("find").classList.contains("left");
  }
  function drawFinds() {
    const layer = $("finds");
    find.drawn = null;
    if (!find.ranges.length) return layer.replaceChildren();
    const origin = layer.getBoundingClientRect(),
      batch = document.createDocumentFragment(),
      pad = pdf ? 1 : 2;
    let from = 0,
      to = find.ranges.length;
    if (to > 400) {
      // A common word in a long chapter: draw what is near the screen, more as it scrolls.
      const reach = innerHeight * 2;
      const firstBelow = (y) => {
        let lo = 0,
          hi = find.ranges.length;
        while (lo < hi) {
          const mid = (lo + hi) >> 1,
            box = find.ranges[mid].getBoundingClientRect();
          // No box: part of the book's own heading, which is hidden and comes first.
          if ((!box.width && !box.height) || box.bottom < y) lo = mid + 1;
          else hi = mid;
        }
        return lo;
      };
      from = firstBelow(-reach);
      to = firstBelow(innerHeight + reach);
      find.drawn = reading.scrollTop;
    }
    const draw = (range, now) => {
      const boxes = lineBoxes(range);
      if (!boxes.length && now) {
        // In the heading the page sets itself, above the text.
        const title = document.createRange();
        title.selectNodeContents(partAt(find.current.chapter).title);
        boxes.push(...lineBoxes(title));
      }
      for (const box of boxes) {
        const mark = document.createElement("i");
        if (now) mark.className = "now";
        mark.style.left = box.left - origin.left + "px";
        mark.style.top = box.top - origin.top - pad + "px";
        mark.style.width = box.right - box.left + "px";
        mark.style.height = box.bottom - box.top + pad * 2 + "px";
        batch.append(mark);
      }
    };
    for (let i = from; i < to; i++) if (i !== find.now) draw(find.ranges[i], false);
    if (find.ranges[find.now]) draw(find.ranges[find.now], true);
    layer.replaceChildren(batch);
  }
  // The screen shows a match that was jumped to, or the lines round it. Such a look is not
  // reading, so it does not move the saved place; reading on from there does.
  function glancing() {
    const now = find.ranges[find.now];
    if (!find.jumped || !now || !findOpen()) return false;
    const box = now.getBoundingClientRect();
    if (!box.width && !box.height) return place().chapter === find.current.chapter;
    return box.bottom > -innerHeight && box.top < innerHeight * 2;
  }
  function firstCaret() {
    const view = reading.getBoundingClientRect();
    return document.caretRangeFromPoint?.(text.getBoundingClientRect().left + 5, view.top + 8);
  }
  // Where the first line on screen is: its chapter, and the place in that chapter's text.
  function firstShown() {
    const at = firstCaret(),
      part = at && partOf(at.startContainer),
      entry = part?.cached.nodes.find((n) => n.node === at.startContainer);
    if (!entry || pdf) return { chapter, from: 0 };
    return { chapter: part.index, from: entry.offset + at.startOffset };
  }
  function openFind() {
    clearTimeout(find.leaving);
    endEdit();
    if (openPanel()) showPanel(null);
    hideTools();
    const box = $("find"),
      input = $("findText");
    if (!findOpen()) {
      find.origin = place();
      find.jumped = false;
      box.classList.remove("left");
      box.hidden = false;
      $("findBack").hidden = true;
      $("findCount").textContent = input.value ? "↩ to search" : "";
      $("findNote").hidden = true;
      post({ action: "findopen" });
    }
    input.focus({ preventScroll: true });
    input.select();
  }
  function closeFind() {
    const wasOpen = findOpen();
    clearTimeout(find.leaving);
    find.query = "";
    find.key = "";
    find.current = null;
    for (const part of parts) part.finds = [];
    gatherFinds();
    drawFinds();
    $("findText").blur();
    if (wasOpen) post({ action: "findclose" });
    // Left somewhere else in the book: the way back stays for a while.
    const away = wasOpen && !$("findBack").hidden;
    $("find").classList.toggle("left", away);
    $("find").hidden = !away;
    if (away) find.leaving = setTimeout(() => closeFind(), 15000);
    reading.focus({ preventScroll: true });
  }
  function findBack() {
    const origin = find.origin;
    $("findBack").hidden = true;
    closeFind();
    if (!origin) return;
    requestChapter(origin.chapter, { offset: origin.offset });
  }
  function gatherFinds() {
    find.ranges = parts.flatMap((p) => p.finds);
    find.now = -1;
    if (!find.current) return;
    let before = 0;
    for (const part of parts) {
      if (part.index === find.current.chapter) {
        if (part.finds[find.current.n]) find.now = before + find.current.n;
        return;
      }
      before += part.finds.length;
    }
  }
  function placeFinds(part, places) {
    part.finds = places
      .filter(([, end]) => end <= part.cached.joined.length)
      .map(([start, end]) => rangeAt(part, start, end));
  }
  // Asks for the matches in the chapters whose own are not known yet.
  function askFinds() {
    if (!findOpen() || !find.key) return;
    for (const part of parts)
      if (part.key !== find.key) {
        part.key = find.key;
        part.finds = [];
        post({ action: "findin", chapter: part.index });
      }
  }
  function setFoundIn(data) {
    const part = partAt(data.chapter);
    if (!part || !findOpen()) return;
    placeFinds(part, data.places);
    gatherFinds();
    drawFinds();
  }
  // What was found: how it is said, and one chapter's matches as places in its text.
  function setFound(data) {
    // The chapter is still being set: this is newer than what came with it.
    if (restoring) {
      find.waiting = data;
      return;
    }
    find.waiting = null;
    find.said = data.said;
    if (find.query === $("findText").value && find.query) $("findCount").textContent = data.said;
    $("findNote").textContent = data.note;
    $("findNote").hidden = !data.note;
    for (const name of ["findprevious", "findnext"])
      $("find").querySelector('[data-command="' + name + '"]').disabled = !data.total;
    const key = find.query + "|" + data.total;
    if (key !== find.key) find.current = null;
    find.key = key;
    if (data.now != null) find.current = { chapter: data.chapter, n: data.now };
    const part = partAt(data.chapter);
    if (part) {
      part.key = key;
      placeFinds(part, data.places);
    }
    askFinds();
    gatherFinds();
    if (find.now >= 0 && data.go) goToFound();
    drawFinds();
  }
  function goToFound() {
    const range = find.ranges[find.now];
    if (!range) return;
    find.jumped = true;
    hideFootnote();
    const box = range.getBoundingClientRect(),
      view = reading.getBoundingClientRect(),
      bar = $("find").getBoundingClientRect();
    if (!box.width && !box.height) goAlong(span(partAt(find.current.chapter)).start);
    // Already in plain sight: leave the page still.
    else if (
      box.right < view.left ||
      box.left > view.right ||
      box.top < view.top + 24 ||
      box.bottom > view.bottom - 48 ||
      (box.top < bar.bottom && box.right > bar.left)
    )
      goTo(range);
    const origin = find.origin,
      now = place();
    $("findBack").hidden =
      origin.chapter === now.chapter && Math.abs(now.offset - origin.offset) < 1e-4;
  }
  // Nothing is looked for until Return. Return again, on the same words, goes to the next.
  function lookFor() {
    const query = $("findText").value;
    if (query === find.query) return false;
    find.query = query;
    post({ action: "findtext", query, ...firstShown() });
    return true;
  }
  $("findText").addEventListener("input", () => {
    // The count belongs to the words last looked for.
    const same = $("findText").value === find.query;
    $("findCount").textContent = same ? find.said : $("findText").value ? "↩ to search" : "";
  });

  // ---- the margin: each note level with the first line of its highlight ----
  function geometry() {
    let column = pdf ? Math.round((744 * fontSize) / 18) : 620;
    // A PDF page gives up width before its notes give up the margin.
    if (pdf && innerWidth - 292 >= 560) column = Math.min(column, innerWidth - 292);
    wide = innerWidth >= (pdf ? column + 292 : Math.max(MARGIN_FROM, column + 292));
    if (pdf) {
      if (!wide) column = Math.max(280, Math.min(column, innerWidth - 32));
      root.style.setProperty("--sheet", column + "px");
    }
    document.body.classList.toggle("narrow", !wide);
  }
  // How far down the text a place on screen is.
  const along = (y) => y - reading.getBoundingClientRect().top + reading.scrollTop;
  // Where a chapter begins and ends, measured the same way.
  function span(part) {
    const box = part.node.getBoundingClientRect(),
      start = along(box.top);
    return { start, end: Math.max(start + 1, along(box.bottom)) };
  }
  const here = () => reading.scrollTop + LEAD;
  function goAlong(pos, room = 0) {
    reading.scrollTop = pos - LEAD - room;
  }
  // Brings a passage or an element into view, a little way down the window.
  function goTo(what, share = 0.28) {
    const box = what.getClientRects()[0] || what.getBoundingClientRect();
    goAlong(along(box.top), share ? reading.clientHeight * share - LEAD : 0);
  }
  function goOffset(part, offset) {
    const { start, end } = span(part);
    goAlong(offset > 0 ? Math.min(start + offset * (end - start), end - 4) : start);
  }
  const headAfter = (index) => {
    do index++;
    while (continued[index]);
    return index;
  };
  const headOf = (index) => {
    while (index > 0 && continued[index]) index--;
    return index;
  };
  function blockOf(node) {
    let at = node.nodeType === Node.TEXT_NODE ? node.parentElement : node;
    const block = at?.closest(
      "p,li,blockquote,h1,h2,h3,h4,h5,h6,pre,figure,table,dd,dt,.pdf-sheet",
    );
    if (block && text.contains(block)) return block;
    const body = partOf(node)?.body;
    while (at && at.parentElement !== body) at = at.parentElement;
    return at || body?.lastElementChild;
  }
  function noteNode(note) {
    let node = noteNodes.get(note.id);
    const edit = editing === note.id;
    if (node && (node.dataset.edit === "1") !== edit) {
      node.remove();
      node = null;
    }
    if (!node) {
      node = element("div", undefined, "mnote");
      node.dataset.id = note.id;
      node.dataset.edit = edit ? "1" : "0";
      node.append(element("i", undefined, "tick"));
      if (edit) {
        node.classList.add("edit");
        const area = element("textarea");
        area.rows = 1;
        area.placeholder = "Write in the margin";
        area.value = note.body || "";
        area.setAttribute("aria-label", "Your note");
        node.append(area);
      } else node.append(element("div", note.body, "body"));
      noteNodes.set(note.id, node);
    } else if (!edit) node.querySelector(".body").textContent = note.body;
    if (edit) {
      let line = node.querySelector("small");
      if (savedShown && savedLine && !line) node.append(element("small", savedLine));
      else if (!savedShown && line) line.remove();
    }
    return node;
  }
  // The note being written is as tall as its words, measured once it is in the page.
  function fitArea(node) {
    const area = node.querySelector("textarea");
    if (!area) return;
    area.style.height = "auto";
    area.style.height = area.scrollHeight + "px";
  }
  function layoutNotes() {
    const layer = $("notes");
    // Taking the folded notes' room away can shorten the page under the reader; put the
    // scroll back where it was once the room is given again.
    const scroller = $("reading"),
      scrolled = scroller.scrollTop;
    for (const [block, margin] of folded) block.style.marginBottom = margin;
    folded.clear();
    geometry();
    const listOpen = !$("notesList").hidden;
    layer.style.visibility = listOpen && wide ? "hidden" : "";
    const shown = [];
    for (const note of notes) {
      const range = locations.get(note.id);
      if (!range || (!note.body && editing !== note.id)) continue;
      let first = lineBoxes(range)[0] || range.getBoundingClientRect();
      // Beside a picture, the note starts level with its top.
      if (!note.exact) first = { top: first.top, bottom: first.top + 24, left: first.left };
      shown.push({ note, range, top: first.top, bottom: first.bottom, left: first.left });
    }
    shown.sort((a, b) => a.top - b.top || a.left - b.left);
    const keep = new Set(shown.map((s) => s.note.id));
    for (const [id, node] of noteNodes)
      if (!keep.has(id)) {
        node.remove();
        noteNodes.delete(id);
      }
    for (const item of shown) {
      item.node = noteNode(item.note);
      item.node.classList.toggle("fold", !wide);
      if (!item.node.isConnected) layer.append(item.node);
    }
    const origin = layer.getBoundingClientRect(),
      column = leaf.getBoundingClientRect();
    if (wide) {
      const x = column.right - origin.left + 32,
        width = Math.max(160, Math.min(240, origin.right - origin.left - x - 12));
      for (const item of shown) {
        const node = item.node;
        node.style.left = x + "px";
        node.style.width = width + (node.classList.contains("edit") ? 10 : 0) + "px";
        const body = node.querySelector(".body");
        if (body) body.style.webkitLineClamp = "";
        node.classList.remove("clamped");
        fitArea(node);
        item.line = (parseFloat(getComputedStyle(node).fontSize) || 14.5) * 1.45;
        // Level means the middles of the two first lines agree.
        item.level = (item.top + item.bottom) / 2 - origin.top - item.line / 2;
      }
      // A long note that would push the next one down is cut short, as in the margin of a
      // shared document, so the next sits level with its own line. Pointing at it shows the
      // rest; the note being written is never cut.
      let floor = -Infinity;
      shown.forEach((item, i) => {
        const node = item.node,
          body = node.querySelector(".body"),
          next = shown[i + 1];
        item.y = Math.max(item.level, floor);
        let height = node.offsetHeight;
        if (body && next && editing !== item.note.id) {
          const room = next.level - 10 - item.y,
            lines = Math.max(3, Math.floor((room - (height - body.offsetHeight)) / item.line));
          if (body.offsetHeight > lines * item.line + 1) {
            body.style.webkitLineClamp = String(lines);
            node.classList.add("clamped");
            height = node.offsetHeight;
          }
        }
        floor = item.y + height + 10;
      });
      for (const { node, y, level } of shown) {
        node.style.top = y + "px";
        // A note moved by its neighbour keeps a tick that leans back to its own line.
        const tick = node.querySelector(".tick"),
          drop = y - level;
        if (Math.abs(drop) > 0.5) {
          const length = Math.hypot(10, drop);
          tick.style.width = length + "px";
          tick.style.left = -8 - length + "px";
          tick.style.transform = "rotate(" + Math.atan2(drop, 10) + "rad)";
        } else tick.style.cssText = "";
      }
    } else {
      // Folded: each note sits under the paragraph its passage ends in, with room made for it.
      const groups = new Map();
      for (const item of shown) {
        const block = blockOf(
          item.note.exact
            ? item.range.endContainer
            : item.range.endContainer.childNodes[item.range.endOffset - 1] || item.range.endContainer,
        );
        if (!block) continue;
        item.node.style.left = column.left - origin.left + "px";
        item.node.style.width = column.width + "px";
        fitArea(item.node);
        item.node.style.top = "0";
        item.node.querySelector(".tick").style.cssText = "";
        if (!groups.has(block)) groups.set(block, []);
        groups.get(block).push(item);
      }
      for (const [block, items] of groups) {
        const room = items.reduce((sum, item) => sum + item.node.offsetHeight + 10, 16);
        folded.set(block, block.style.marginBottom);
        block.style.marginBottom = room + "px";
      }
      for (const [block, items] of groups) {
        let y = block.getBoundingClientRect().bottom - origin.top + 8;
        for (const item of items) {
          item.node.style.top = y + "px";
          y += item.node.offsetHeight + 10;
        }
      }
    }
    if (scroller.scrollTop !== scrolled) scroller.scrollTop = scrolled;
  }
  function placeList() {
    const list = $("notesList");
    if (list.hidden || !wide) return;
    const left = leaf.getBoundingClientRect().right + 32;
    list.style.left = left + "px";
    list.style.width = Math.max(200, Math.min(300, innerWidth - left - 16)) + "px";
  }
  // Everything that depends on where the text has flowed to.
  function arrange() {
    layoutNotes();
    drawMarks();
    placeList();
  }
  new ResizeObserver(arrange).observe(leaf);
  addEventListener("resize", () => {
    arrange();
    if (restoring) return;
    holdLine();
    fill();
  });

  // ---- writing ----
  function send(note, body) {
    post({
      action: "save",
      chapter: note.chapter,
      id: note.id || "",
      exact: note.exact,
      prefix: note.prefix,
      suffix: note.suffix,
      start: note.start,
      end: note.end,
      pictures: note.pictures || [],
      area: note.area,
      body,
    });
  }
  function flush() {
    clearTimeout(typeTimer);
    const node = noteNodes.get(editing),
      note = notes.find((n) => n.id === editing);
    if (!node || !note) return;
    const body = node.querySelector("textarea").value.replace(/[\uF700-\uF8FF]/g, "").trim();
    if (body !== (note.body || "")) {
      note.body = body;
      send(note, body);
    }
  }
  function beginEdit(id) {
    if (editing && editing !== id) endEdit();
    const note = notes.find((n) => n.id === id);
    if (!note) return;
    if (!$("notesList").hidden) showPanel(null);
    hideTools();
    editing = id;
    if (!locations.has(id)) {
      editing = null;
      return status("The original words have changed. Your note is still saved.");
    }
    arrange();
    const area = noteNodes.get(id)?.querySelector("textarea");
    if (!area) return;
    area.focus({ preventScroll: true });
    area.setSelectionRange(area.value.length, area.value.length);
    noteNodes.get(id).scrollIntoView({ block: "nearest" });
  }
  function endEdit() {
    if (!editing) return;
    flush();
    editing = null;
    if (savedShown) savedLine = "";
    savedShown = false;
    arrange();
    updateList();
  }
  $("notes").addEventListener("input", (e) => {
    if (!e.target.matches("textarea")) return;
    arrange();
    clearTimeout(typeTimer);
    typeTimer = setTimeout(flush, 600);
  });
  $("notes").addEventListener("focusout", (e) => {
    if (e.target.matches("textarea")) endEdit();
  });
  $("notes").addEventListener("click", (e) => {
    const node = e.target.closest(".mnote");
    if (node && node.dataset.edit !== "1") beginEdit(node.dataset.id);
  });

  // ---- the words above a selection or a highlight ----
  function hideTools() {
    tools.hidden = true;
    marked = null;
    cardFrom = null;
    if (picked) {
      if (picked.matches(".pdf-area")) picked.remove();
      picked = null;
      selection = null;
      drawMarks();
    }
  }
  function showTools(items, box) {
    tools.replaceChildren(
      ...items.map(([command, label, key]) => {
        const button = element("button", label);
        button.dataset.command = command;
        if (key) button.append(element("kbd", key));
        return button;
      }),
    );
    tools.hidden = false;
    tools.style.left =
      Math.max(6, Math.min(innerWidth - tools.offsetWidth - 6, box.left)) + "px";
    tools.style.top =
      (box.top < tools.offsetHeight + 12
        ? Math.min(innerHeight - tools.offsetHeight - 6, box.bottom + 8)
        : box.top - tools.offsetHeight - 8) + "px";
  }
  document.addEventListener("selectionchange", () => {
    if (document.activeElement?.matches?.("textarea")) return;
    const n = anchorSelection();
    if (!n) {
      if (picked) return;
      selection = null;
      if (!marked) tools.hidden = true;
      return;
    }
    // The card's ⋯ choices stay up over the same selection.
    if (cardFrom && !tools.hidden) return;
    if (picked) hideTools();
    selection = n;
    marked = null;
    showTools(
      [
        ["highlight", "Highlight", "H"],
        ["annotate", "Note", "N"],
        ["copy", "Copy", beside ? "Ctrl C" : "⌘C"],
        ["copysource", "Copy with source"],
        ["cardcopy", "Copy card"],
        ["card", "⋯"],
      ],
      getSelection().getRangeAt(0).getBoundingClientRect(),
    );
  });
  document.addEventListener("pointerdown", (e) => {
    if (tools.contains(e.target)) e.preventDefault();
    else if (marked || picked) hideTools();
    const open = openPanel();
    if (open && open !== "notes" && !$(panelId(open)).contains(e.target)) showPanel(null);
  });

  // ---- panels: Contents, Aa, Notes ----
  const panelId = (name) => ({ toc: "toc", aa: "aa", notes: "notesList" })[name];
  function openPanel() {
    return ["toc", "aa", "notes"].find((name) => !$(panelId(name)).hidden) || null;
  }
  function showPanel(name) {
    for (const other of ["toc", "aa", "notes"]) $(panelId(other)).hidden = other !== name;
    if (name === "notes") updateList();
    if (name === "toc")
      $("toc").querySelector('[aria-current="true"]')?.scrollIntoView({ block: "center" });
    arrange();
    post({ action: "rails", toc: name === "toc", aa: name === "aa", notes: name === "notes" });
  }
  function buildToc() {
    // The book's own contents. A book without any lists its chapters, numbered as we count them.
    const lines = contents.length
      ? contents
      : titles
          .map((title, index) => ({ title, chapter: index, number: index + 1 }))
          .filter((line) => !continued[line.chapter]);
    const here = lines.findLastIndex((line) => line.chapter <= chapter);
    // Of several lines for this chapter, the first stands for it.
    const current = lines.findIndex((line) => line.chapter === lines[here]?.chapter);
    $("toc").replaceChildren(
      ...lines.map((line, index) => {
        const b = element("button");
        b.setAttribute("aria-current", String(index === current));
        if (line.number) b.append(element("span", String(line.number), "num"));
        else b.className = "own";
        b.style.setProperty("--depth", Math.min(line.depth || 0, 4));
        b.append(element("span", line.title));
        b.onclick = () => {
          showPanel(null);
          requestChapter(line.chapter, line.fragment ? { fragment: line.fragment } : {});
        };
        return b;
      }),
    );
  }
  // What stands over a chapter's title: the part it belongs to, or, in a book with no contents
  // of its own, its number.
  function eyebrow(index) {
    if (!contents.length) return ids.length > 1 ? "Chapter " + (index + 1) + " of " + ids.length : "";
    const at = contents.findIndex((line) => line.chapter === index);
    if (at < 0) return "";
    const part = contents
      .slice(0, at)
      .findLast((line) => line.depth < contents[at].depth);
    return part?.title || "";
  }
  // "Sunday, 22 November 2026", by the reader's own clock.
  const longDate = new Intl.DateTimeFormat("en-GB", {
    weekday: "long",
    day: "numeric",
    month: "long",
    year: "numeric",
  });
  function dateLine(note) {
    const made = new Date(note.created || NaN);
    if (isNaN(made)) return null;
    const parts = Object.fromEntries(longDate.formatToParts(made).map((p) => [p.type, p.value]));
    return element("div", `${parts.weekday}, ${parts.day} ${parts.month} ${parts.year}`, "date");
  }
  function updateList() {
    const list = $("notesList");
    if (list.hidden) return;
    const head = element("div", undefined, "head");
    head.append(element("h2", "Highlights & Notes"));
    if (notes.length) {
      const copyAll = element("button", "Copy with source", "copyall");
      copyAll.title = "Copy every note on this book, with the book's details and a link to get it";
      copyAll.onclick = () => post({ action: "copysource" });
      head.append(copyAll);
      const link = (label, action, title) => {
        const b = element("button", label, "copyall");
        b.title = title;
        b.onclick = () => post({ action });
        head.append(element("span", " · ", "dot"), b);
      };
      if (shared[""] !== undefined) {
        link("Copy link", "copylink", "Copy the link to this book's shared notes");
        link("Unshare", "unshare", "Take the shared page of this book's notes down");
      } else
        link(
          "Share link",
          "sharelink",
          "Publish this book's notes as a page anyone with the link can read, and copy the link",
        );
    }
    list.replaceChildren(head);
    if (!notes.length)
      list.append(
        element(
          "p",
          "Select a passage, then press H to highlight it or N to write beside it." +
            (pdf ? " To mark a figure, drag a box round it." : ""),
          "empty",
        ),
      );
    const order = (n) => [ids.indexOf(chapterOf(n)), n.start];
    const sorted = [...notes].sort((a, b) => {
      const [ca, sa] = order(a),
        [cb, sb] = order(b);
      return ca - cb || sa - sb;
    });
    let under = null;
    for (const note of sorted) {
      const item = element("button", undefined, "item");
      const idx = ids.indexOf(chapterOf(note));
      // A chapter is named once, above its notes, even when the book cuts it into files.
      const name = titles[idx] || (copy ? "Not found in this copy" : "Chapter no longer in the book");
      if (name !== under) list.append(element("div", name, "chapter"));
      under = name;
      const quote = element("div", undefined, "quote");
      if (note.exact) quote.append(element("span", note.exact));
      else quote.textContent = note.pictures?.[0]?.alt || "";
      for (const picture of note.pictures || []) item.append(thumbnail(picture, idx));
      if (quote.textContent) item.append(quote);
      if (note.body) item.append(element("div", note.body.replace(/\n\s*\n/g, "\n"), "hand"));
      const date = dateLine(note);
      if (date) item.append(date);
      // The panel's item is itself a button, so its own Copy card is a span that acts as one.
      if (note.exact) {
        const card = element("span", "Copy card", "itemcard");
        card.setAttribute("role", "button");
        card.title = "Copy this note as a picture, with the book's title and author";
        card.onclick = (e) => {
          e.stopPropagation();
          makeCard({ quote: note.exact, comment: note.body || "" }, false);
        };
        (date || item.appendChild(element("div", undefined, "date"))).append(card);
      }
      item.onclick = () => {
        if (idx === -1)
          return status(
            copy
              ? "This copy doesn't have these words. Your note is still saved."
              : "This chapter is missing. Your note is still saved.",
          );
        if (!wide) showPanel(null);
        requestChapter(idx, { note: note.id });
      };
      list.append(item);
    }
    list.append(element("div", savedWhere, "where"));
  }
  // The picture is in the chapter's own text, which may not be on the page. One marked on a
  // page of a PDF is only in the file kept with the notes.
  const kept = new Map();
  function thumbnail(picture, index) {
    const img = element("img", undefined, "thumb");
    img.alt = picture.alt || "Picture";
    if (pdf) {
      img.dataset.file = picture.file;
      if (kept.has(picture.file)) img.src = kept.get(picture.file);
      else post({ action: "picture", file: picture.file });
    } else if (index >= 0)
      chapterDocument(index).then((doc) => {
        const from = Array.from(doc?.querySelectorAll("img") || []).find(
          (i) => i.dataset.src === picture.src,
        );
        if (from) img.src = from.src;
      });
    return img;
  }
  let savedWhere = "";
  function visit(id) {
    const range = locations.get(id);
    if (!range)
      return status("The original words have changed. Your note is still saved.");
    goTo(range);
  }

  // ---- moving through the book ----
  // Where the reader is: the chapter the first line is in, and how far through it.
  function place() {
    if (!parts.length) return { chapter, offset: 0 };
    const line = here(),
      last = parts[parts.length - 1];
    let part = parts[0];
    for (const p of parts) if (span(p).start <= line + 2) part = p;
    if (held && held.top === reading.scrollTop) {
      part = partAt(held.index) || part;
      // The place gone to, even where there is not yet text enough below to scroll to it.
      if (held.offset !== undefined) return { chapter: part.index, offset: held.offset };
    } else if (
      last.index === ids.length - 1 &&
      reading.scrollTop > 0 &&
      reading.scrollTop >= reading.scrollHeight - reading.clientHeight - 1
    )
      return { chapter: last.index, offset: 1 };
    const { start, end } = span(part);
    return {
      chapter: part.index,
      offset: Math.max(0, Math.min(1, (line - start) / (end - start))),
    };
  }
  function record(passing = glancing()) {
    if (!ids.length || restoring) return;
    const now = place();
    if (now.chapter !== chapter) {
      chapter = now.chapter;
      buildToc();
    }
    // Reading on with the bar open: this is now the place to come back to.
    if (!passing && findOpen()) {
      find.origin = now;
      $("findBack").hidden = true;
    }
    post({
      action: "position",
      passing,
      turn,
      ...now,
    });
  }
  function requestChapter(index, destination = {}) {
    if (index < 0 || index >= ids.length) return;
    endEdit();
    record();
    // Already on the page: go there, with nothing to load.
    if (!pdf && partAt(index)) {
      clearFound();
      arrive({ index, ...destination });
      return record(false);
    }
    post({ action: "chapter", index, ...destination });
  }
  function clearFound() {
    clearTimeout(foundTimer);
    if (!found) return;
    found = null;
    drawMarks();
  }
  function showSearch(phrase, part) {
    const { cached } = part;
    // Indexing inserts word separators around HTML blocks. Preserve source offsets
    // while comparing folded text so whitespace and inline markup do not break a hit.
    const normalize = (s) => s.toLowerCase().replace(/\s+/gu, "");
    const chars = [],
      starts = [],
      ends = [];
    let pos = 0;
    for (const c of cached.joined) {
      const part = normalize(c);
      if (part) {
        chars.push(part);
        for (let i = 0; i < part.length; i++) {
          starts.push(pos);
          ends.push(pos + c.length);
        }
      }
      pos += c.length;
    }
    const query = normalize(phrase),
      at = chars.join("").indexOf(query);
    if (!query || at < 0) {
      status("Opened the matching chapter. The passage has changed.");
      return;
    }
    found = rangeAt(part, starts[at], ends[at + query.length - 1]);
    goTo(found);
    drawMarks();
    foundTimer = setTimeout(() => {
      found = null;
      drawMarks();
    }, 12000);
  }

  // ---- the top of a chapter: the book's own heading and its epigraphs ----
  // The leading blocks of the chapter, looking through wrappers such as <section>.
  function leadingBlocks(body, limit) {
    const blocks = [];
    const walk = (node) => {
      for (const child of node.children) {
        if (blocks.length >= limit) return;
        if (
          /^(DIV|SECTION|HEADER|ARTICLE|HGROUP)$/.test(child.tagName) &&
          child.querySelector("p,h1,h2,h3,h4,h5,h6,div,blockquote,figure")
        )
          walk(child);
        else blocks.push(child);
      }
    };
    walk(body);
    return blocks;
  }
  function opening(body, title) {
    const alnum = (s) => s.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "");
    const want = alnum(title || "");
    const blocks = leadingBlocks(body, 14);
    const bare = (b) => !alnum(b.textContent);
    // The chapter title is set once, above the text. When the book's own opening blocks
    // repeat it (a number, a rule, the title), they stay in the text, since offsets
    // depend on them, but are not shown.
    let run = [],
      covered = 0,
      i = 0;
    for (; i < blocks.length; i++) {
      const b = blocks[i],
        t = alnum(b.textContent);
      if (!t) {
        // Rules, ornaments and empty spacers between the heading's parts.
        run.push(b);
        continue;
      }
      if (!want.includes(t)) break;
      run.push(b);
      covered += t.length;
    }
    // After the last repeated block, empty spacers go with the heading, but an image
    // (a frontispiece, a figure) belongs to the text.
    let end = run.length;
    while (end && bare(run[end - 1])) end--;
    while (end < run.length && !run[end].querySelector("img") && run[end].tagName !== "IMG") end++;
    i -= run.length - end;
    run.length = end;
    if (want && covered >= want.length / 2) for (const b of run) b.hidden = true;
    else i = 0;
    // Epigraphs: short quoted blocks near the top, each closed by a line that starts
    // with a dash, or blocks the book itself marks as an epigraph.
    const rest = blocks.slice(i).filter((b) => !b.hidden);
    const dash = /^\s*[—–―]|^\s*-{1,2}\s*\S/;
    const marked = (b) =>
      b.closest?.('[data-class*="epigraph" i],[data-type~="epigraph"],[data-type~="doc-epigraph"]');
    let quote = [];
    for (let k = 0; k < rest.length && k < 10; k++) {
      const b = rest[k],
        said = b.textContent.trim();
      if (!said) {
        if (quote.length) break;
        continue;
      }
      if (marked(b)) {
        b.classList.add(dash.test(said) ? "epigraph-by" : "epigraph");
        continue;
      }
      if (quote.length && dash.test(said) && said.length < 300) {
        for (const q of quote) q.classList.add("epigraph");
        b.classList.add("epigraph-by");
        quote = [];
        continue;
      }
      if (b.tagName === "BLOCKQUOTE" || (b.tagName === "P" && said.length < 900 && quote.length < 4))
        quote.push(b);
      else break;
    }
    // The chapter's first paragraph of running text, for themes that open a chapter in their
    // own way (small capitals, a large initial). Styling only: the text stays as it is.
    const first = rest.find(
      (b) => b.tagName === "P" && !b.classList.contains("epigraph") && !b.classList.contains("epigraph-by") && alnum(b.textContent),
    );
    if (first) first.classList.add("opening");
  }

  // ---- footnotes, shown where they are called rather than by turning away ----
  const footnote = $("footnote");
  const pages = new Map(); // chapter index -> parsed document, or a promise of one
  let footnoteFor = null,
    footnoteIn = 0, // the chapter the note shown is in
    footnotePinned = false,
    footnoteTimer;
  function chapterDocument(index) {
    const part = partAt(index);
    return part ? Promise.resolve(part.body) : peek(index);
  }
  // A chapter's text, asked for without turning to it.
  function peek(index) {
    if (!pages.has(index))
      pages.set(
        index,
        new Promise((resolve) => {
          pages.set("wait" + index, resolve);
          post({ action: "peek", index });
          setTimeout(() => resolve(null), 4000);
        }),
      );
    return Promise.resolve(pages.get(index));
  }
  function peeked(data) {
    const doc =
      typeof data.html === "string"
        ? new DOMParser().parseFromString("<body>" + data.html, "text/html").body
        : null;
    if (doc) doc.source = data.html;
    const resolve = pages.get("wait" + data.index);
    pages.delete("wait" + data.index);
    pages.set(data.index, doc);
    resolve?.(doc);
  }
  // A link that might be a note call: the book says so, or it is a short mark like 12, iv or *.
  function maybeNote(a) {
    if (!a || !text.contains(a) || !a.dataset.fragment) return false;
    const kind = a.dataset.type || "";
    if (/noteref/.test(kind)) return true;
    if (/backlink/.test(kind)) return false;
    // A mark that opens its paragraph is a note's own number, linking back to the text.
    const block = a.closest("p,li,div,dd,aside,blockquote,td");
    if (block) {
      const before = document.createRange();
      before.setStart(block, 0);
      before.setEndBefore(a);
      if (!before.toString().trim()) return false;
    }
    const mark = a.textContent.trim();
    if (/^[\[(]?(\d{1,4}|[*†‡§¶]{1,3})[\])]?\.?$/.test(mark)) return true;
    // Letters and roman numerals are notes only when raised, or "charts 5a–c" would be.
    const raised = a.closest("sup") || a.querySelector("sup");
    return !!raised && /^[\[(]?([ivxlc]{1,5}|[a-z])[\])]?$/i.test(mark);
  }
  // The note a link calls, as nodes to show, or null when the target is not a note
  // (an index entry, a cross-reference): those links still turn to their place.
  function noteNodesFor(a, root, index) {
    if (!root) return null;
    const fragment = a.dataset.fragment;
    const target = Array.from(root.querySelectorAll("[id]")).find((n) => n.id === fragment);
    if (!target) return null;
    const block = target.closest("p,li,aside,dd,div,blockquote,section,td") || target;
    if (block === root || block.textContent.length > 6000) return null;
    const kind = (block.dataset.type || "") + " " + (target.dataset.type || "");
    // A note links back to its call. Many books put the place it goes back to beside the call
    // or on its paragraph, not on the call itself, so any place in that paragraph will do.
    const from = partOf(a)?.index,
      around = a.closest("p,li,aside,dd,div,blockquote,section,td") || a;
    const near = new Set(
      [around, ...around.querySelectorAll("[id]")].map((n) => n.id).filter(Boolean),
    );
    const goesBack = (l) =>
      near.has(l.dataset.fragment) &&
      (l.dataset.chapter ? ids.indexOf(l.dataset.chapter) : index) === from;
    const backlink =
      !target.closest("h1,h2,h3,h4,h5,h6") &&
      Array.from(block.querySelectorAll("a[data-fragment]")).some(goesBack);
    if (!/footnote|endnote|rearnote|\bnote\b/.test(kind) && !backlink) return null;
    const nodes = [block];
    // A long note runs on in paragraphs of the same kind until the next note starts.
    for (let next = block.nextElementSibling; next && nodes.length < 12; next = next.nextElementSibling) {
      if (next.tagName !== block.tagName || next.dataset.class !== block.dataset.class) break;
      if (next.id || next.querySelector("[id]")) break;
      nodes.push(next);
    }
    return nodes.map((n) => {
      const copy = n.cloneNode(true);
      copy.hidden = false;
      copy.removeAttribute("class");
      for (const el of [copy, ...copy.querySelectorAll("[id]")]) el.removeAttribute("id");
      for (const link of copy.querySelectorAll("a[data-fragment]"))
        if (goesBack(link) || /backlink/.test(link.dataset.type || "")) {
          // An arrow back has nowhere to go from here; a number still says which note it is.
          if (!/[\p{L}\p{N}*†‡§¶]/u.test(link.textContent)) {
            link.remove();
            continue;
          }
          const mark = element("span", link.textContent.trim(), "fn-mark");
          link.replaceWith(mark);
        }
      if (copy.tagName !== "LI") return copy;
      // Out of its list a note has a bullet for its number: give it the number it was called by.
      const item = element("div");
      item.append(...copy.childNodes);
      const first = item.firstElementChild?.matches("p,div") ? item.firstElementChild : item;
      const number = a.textContent.trim().replace(/[\[\]().]/g, "");
      if (n === block && !item.textContent.trim().startsWith(number))
        first.prepend(element("span", number + ". ", "fn-mark"));
      return item;
    });
  }
  function placeFootnote(a) {
    const box = a.getBoundingClientRect(),
      column = text.getBoundingClientRect();
    const width = Math.min(460, Math.max(280, column.width));
    footnote.style.width = width + "px";
    // Kept over the text column where it fits, so it reads as part of the page.
    const right = Math.max(column.right, column.left + width);
    const left = Math.max(12, column.left, Math.min(box.left - 40, right - width, innerWidth - width - 12));
    footnote.style.left = left + "px";
    footnote.style.top = "0px";
    const height = footnote.offsetHeight;
    const below = box.bottom + 10;
    footnote.style.top =
      (below + height < innerHeight - 12 || box.top - height - 10 < 12
        ? below
        : box.top - height - 10) + "px";
  }
  // Resolves to true when the link was a note and is now shown.
  async function showFootnote(a, pinned) {
    const id = a.dataset.chapter;
    const index = id ? ids.indexOf(id) : (partOf(a)?.index ?? chapter);
    if (index < 0) return false;
    footnoteIn = index;
    const nodes = noteNodesFor(a, await chapterDocument(index), index);
    if (!nodes) return false;
    footnote.replaceChildren(...nodes);
    footnote.hidden = false;
    footnote.scrollTop = 0;
    footnoteFor = a;
    footnotePinned = pinned || footnotePinned;
    placeFootnote(a);
    return true;
  }
  function hideFootnote() {
    clearTimeout(footnoteTimer);
    footnote.hidden = true;
    footnoteFor = null;
    footnotePinned = false;
  }
  text.addEventListener("mouseover", (e) => {
    const a = e.target.closest?.("a");
    if (!maybeNote(a) || a === footnoteFor) return;
    clearTimeout(footnoteTimer);
    footnoteTimer = setTimeout(() => {
      if (!footnotePinned && a.matches(":hover")) showFootnote(a, false);
    }, 280);
  });
  text.addEventListener("mouseout", (e) => {
    const a = e.target.closest?.("a");
    if (!a || a !== footnoteFor || footnotePinned) {
      if (a && a !== footnoteFor) clearTimeout(footnoteTimer);
      return;
    }
    if (footnote.contains(e.relatedTarget)) return;
    footnoteTimer = setTimeout(() => {
      if (!footnotePinned && !footnote.matches(":hover")) hideFootnote();
    }, 300);
  });
  footnote.addEventListener("mouseleave", (e) => {
    if (footnotePinned || e.relatedTarget === footnoteFor) return;
    footnoteTimer = setTimeout(() => {
      if (!footnotePinned && !footnoteFor?.matches(":hover")) hideFootnote();
    }, 300);
  });
  footnote.addEventListener("mouseenter", () => clearTimeout(footnoteTimer));

  // ---- filling the page ----
  // A chapter as it stands on the page: its heading, set here, and the book's own text.
  function build(index, source) {
    const node = element("section", undefined, "chapter"),
      head = element("header"),
      title = element("h1", titles[index], "title"),
      body = element("div", undefined, "body"),
      over = eyebrow(index);
    if (over) head.append(element("div", over, "eyebrow"));
    head.append(title);
    head.hidden = !!continued[index];
    node.classList.toggle("continued", head.hidden);
    body.innerHTML = source;
    node.append(head, body);
    return { index, node, title, body, cached: null, finds: [], key: "" };
  }
  // What needs the chapter to be in the page.
  function finish(part) {
    if (!pdf && !continued[part.index]) opening(part.body, titles[part.index]);
    for (const a of part.body.querySelectorAll("a[data-fragment]"))
      if (maybeNote(a)) a.classList.add("note-call");
    indexText(part);
  }
  // Pictures have no height until they are read, and would push the text about.
  // The first line shown and where it stands, so that a change in what is above it, or in the
  // width of the window, does not move it.
  let steady = null;
  function rememberLine() {
    const at = !pdf && firstCaret();
    steady =
      at && text.contains(at.startContainer)
        ? { at, y: at.getBoundingClientRect().top, scroll: reading.scrollTop }
        : null;
  }
  function holdLine() {
    if (!steady || !text.contains(steady.at.startContainer)) return;
    const by = steady.at.getBoundingClientRect().top - steady.y;
    if (Math.abs(by) >= 1) reading.scrollTop += by;
    if (held?.top === steady.scroll) held.top = reading.scrollTop;
    steady.scroll = reading.scrollTop;
  }
  // Notes have changed, perhaps in a chapter above the line being read.
  function repaint() {
    rememberLine();
    paint();
    holdLine();
  }
  const pictures = (nodes, wait = 1500) =>
    Promise.race([
      Promise.all(
        nodes.flatMap((node) =>
          Array.from(node.querySelectorAll("img"), (img) => img.decode().catch(() => {})),
        ),
      ),
      new Promise((resolve) => setTimeout(resolve, wait)),
    ]);
  function chapterPage(data) {
    endEdit();
    clearTimeout(saveTimer);
    clearFound();
    turn = data.turn || 0;
    find.waiting = null;
    selection = null;
    hideTools();
    hideFootnote();
    if (!pdf && !data.error && partAt(data.index)) {
      // Leave off any filling under way for an earlier request.
      stack++;
      filling = false;
      return arrive(data);
    }
    const mine = ++stack;
    filling = false;
    restoring = true;
    for (const node of noteNodes.values()) node.remove();
    noteNodes.clear();
    folded.clear();
    held = null;
    chapter = data.index;
    parts = [build(data.index, data.html)];
    if (data.error) partAt(chapter).body.textContent = data.error;
    text.replaceChildren(...parts.map((p) => p.node));
    const paper = text.querySelector(".pdf-sheet");
    pdf = !!paper;
    document.body.classList.toggle("pdf", pdf);
    leaf.classList.toggle("sheet", pdf);
    geometry();
    // Fit Poppler word boxes to their printed widths for exact mouse selection.
    if (paper) {
      const width = paper.clientWidth;
      paper.querySelectorAll(".pdf-word[data-width]").forEach((word) => {
        const natural = word.getBoundingClientRect().width;
        if (natural > 0)
          word.style.transform =
            "scaleX(" + (Number(word.dataset.width) * width) / natural + ")";
      });
    }
    parts.forEach(finish);
    // Text runs on into the next chapter; the pages of a paper are turned.
    $("end").hidden = !pdf || chapter >= ids.length - 1;
    buildToc();
    gatherFinds();
    paint();
    updateList();
    // Await font metrics so position restoration survives the first font swap.
    requestAnimationFrame(() => {
      Promise.all([document.fonts.ready, pictures(parts.map((p) => p.node), 400)]).then(() => {
        if (mine === stack) arrive(data);
      });
    });
  }
  // Goes to the place asked for, in a chapter that is on the page.
  function arrive(data) {
    const part = partAt(data.index);
    let go = null,
      offset;
    chapter = data.index;
    held = null;
    restoring = false;
    const looked = find.waiting || data.find;
    if (looked && findOpen()) setFound(looked);
    if (looked?.go) {
      // Finding has already gone to its match.
    } else if (data.search) showSearch(data.search, part);
    else if (data.note) go = () => visit(data.note);
    else if (data.fragment) {
      const target = Array.from(part.body.querySelectorAll("[id]")).find(
        (n) => n.id === data.fragment,
      );
      if (target?.getClientRects().length) go = () => goTo(target, 0);
      else offset = 0;
    } else offset = data.offset || 0;
    if (offset !== undefined) go = () => goOffset(part, offset);
    go?.();
    held = { index: data.index, top: reading.scrollTop, offset, go };
    buildToc();
    arrange();
    rememberLine();
    askFinds();
    // Turned to by hand with the bar open.
    if (findOpen() && !looked?.go) record(false);
    fill();
  }
  // Scrolling: keeps a few windows of text ready before and after what is shown.
  let filling = false;
  async function fill() {
    if (filling || restoring || pdf || !parts.length) return;
    filling = true;
    const mine = stack;
    for (;;) {
      const tall = reading.clientHeight,
        above = reading.scrollTop,
        below = reading.scrollHeight - tall - above,
        first = parts[0].index,
        last = parts[parts.length - 1].index;
      const index =
        below < tall * 3 && last + 1 < ids.length
          ? last + 1
          : above < tall * 2 && first > 0
            ? first - 1
            : -1;
      if (index < 0) break;
      const doc = await peek(index);
      if (mine !== stack) return;
      pages.delete(index);
      if (!doc) break;
      const part = build(index, doc.source);
      await pictures([part.node]);
      if (mine !== stack) return;
      add(part);
    }
    filling = false;
  }
  function add(part) {
    const before = part.index < parts[0].index,
      still = parts[0].node,
      was = still.getBoundingClientRect().top,
      atHeld = held && held.top === reading.scrollTop;
    if (before) {
      parts.unshift(part);
      text.prepend(part.node);
    } else {
      parts.push(part);
      text.append(part.node);
    }
    finish(part);
    paint();
    gatherFinds();
    // What is being read stays where it is when a chapter is put in above it.
    if (before) reading.scrollTop += still.getBoundingClientRect().top - was;
    if (atHeld) {
      // Near the end of a chapter there may only now be text enough to go all the way.
      if (!before) held.go?.();
      held.top = reading.scrollTop;
    }
    rememberLine();
    askFinds();
  }
  function command(name) {
    switch (name) {
      case "toc":
      case "aa":
      case "notes":
        showPanel(openPanel() === name ? null : name);
        break;
      case "close":
        showPanel(null);
        break;
      case "find":
        openFind();
        break;
      case "findnext":
      case "findprevious":
        // With the bar closed, the last words are looked for again.
        if (!findOpen()) openFind();
        if (!lookFor()) post({ action: "findstep", back: name === "findprevious" });
        break;
      case "findback":
        findBack();
        break;
      case "next":
        requestChapter(pdf ? chapter + 1 : headAfter(chapter));
        break;
      case "previous":
        requestChapter(pdf ? chapter - 1 : headOf(headOf(chapter) - 1));
        break;
      case "bigger":
      case "smaller":
        post({ action: "adjustsize", steps: name === "bigger" ? 1 : -1 });
        break;
      case "themes":
        post({ action: "themes" });
        break;
      case "copy": {
        const range = marked ? locations.get(marked) : null;
        const copied = range
          ? plainText(range)
          : marked
            ? notes.find((n) => n.id === marked)?.exact
            : getSelection().toString();
        if (copied) post({ action: "copy", text: copied });
        hideTools();
        break;
      }
      case "copysource": {
        if (marked) post({ action: "copysource", note: marked });
        else {
          const range = getSelection().rangeCount ? getSelection().getRangeAt(0) : null;
          const words = range && !range.collapsed ? plainText(range) : "";
          const at = range && partOf(range.startContainer);
          if (words) post({ action: "copysource", exact: words, chapter: at ? at.index : chapter });
        }
        hideTools();
        break;
      }
      case "card": {
        // The card's other choices take the place of the menu, for the same note or words.
        const id = marked;
        cardFrom = cardSource() || cardFrom;
        const box = tools.getBoundingClientRect();
        showTools(
          [
            ["cardsave", "Save card…"],
            ["cardshape", cardTall ? "✓ Portrait" : "Portrait"],
            ["cardnote", cardNote ? "✓ My note" : "My note"],
            ...(bookCover ? [["cardcover", cardCover ? "✓ Book cover" : "Book cover"]] : []),
            ["cardmark", cardMark ? "✓ LeafDesk mark" : "LeafDesk mark"],
          ],
          { left: box.left, top: box.bottom + 8, bottom: box.top - 8 },
        );
        marked = id;
        break;
      }
      case "cardnote": {
        cardNote = !cardNote;
        try {
          localStorage.setItem("leafdesk.cardNote", cardNote ? "1" : "0");
        } catch {}
        const id = marked;
        command("card");
        marked = id;
        break;
      }
      case "cardshape": {
        cardTall = !cardTall;
        try {
          localStorage.setItem("leafdesk.cardTall", cardTall ? "1" : "0");
        } catch {}
        const id = marked;
        command("card");
        marked = id;
        break;
      }
      case "cardcover": {
        cardCover = !cardCover;
        try {
          localStorage.setItem("leafdesk.cardCover", cardCover ? "1" : "0");
        } catch {}
        const id = marked;
        command("card");
        marked = id;
        break;
      }
      case "cardmark": {
        cardMark = !cardMark;
        try {
          localStorage.setItem("leafdesk.cardMark", cardMark ? "1" : "0");
        } catch {}
        const id = marked;
        command("card");
        marked = id;
        break;
      }
      case "cardcopy":
      case "cardsave": {
        const from = (name === "cardsave" && cardFrom) || cardSource();
        cardFrom = null;
        hideTools();
        makeCard(from, name === "cardsave");
        break;
      }
      case "sharelink":
      case "copylink":
      case "unshare":
        if (marked) post({ action: name, note: marked });
        hideTools();
        break;
      case "annotate":
        if (marked) return beginEdit(marked);
        if (selection || anchorSelection()) {
          wantEdit = true;
          send(selection || anchorSelection(), "");
        }
        break;
      case "highlight": {
        const n = selection || anchorSelection();
        if (n && !marked) send(n, "");
        break;
      }
      case "remove": {
        const note = notes.find((n) => n.id === marked);
        if (!note) break;
        const button = tools.querySelector('[data-command="remove"]');
        if (note.body && button && button.dataset.sure !== "1") {
          button.dataset.sure = "1";
          button.textContent = "Remove the note too";
          break;
        }
        post({ action: "remove", id: note.id });
        hideTools();
        break;
      }
    }
  }
  document.addEventListener("click", (e) => {
    if (drew) {
      drew = false;
      return;
    }
    const cmd = e.target.closest("[data-command]");
    if (cmd && !text.contains(cmd)) {
      command(cmd.dataset.command);
      return;
    }
    const theme = e.target.closest("[data-theme-id]");
    if (theme && $("aa").contains(theme))
      return post({ action: "look", theme: theme.dataset.themeId });
    if (!footnote.hidden && !footnote.contains(e.target) && e.target.closest("a") !== footnoteFor)
      hideFootnote();
    const inNote = e.target.closest("a");
    if (inNote && footnote.contains(inNote)) {
      e.preventDefault();
      const href = inNote.getAttribute("href") || "";
      if (/^https?:\/\//i.test(href)) {
        if (e.isTrusted) post({ action: "external", url: href });
        return;
      }
      const idx = inNote.dataset.chapter ? ids.indexOf(inNote.dataset.chapter) : footnoteIn;
      hideFootnote();
      if (idx !== -1) requestChapter(idx, { fragment: inNote.dataset.fragment || "" });
      return;
    }
    const a = e.target.closest("a");
    if (a && text.contains(a) && maybeNote(a)) {
      e.preventDefault();
      if (a === footnoteFor && footnotePinned) return hideFootnote();
      footnotePinned = true;
      showFootnote(a, true).then((shown) => {
        if (shown) return;
        footnotePinned = false;
        const idx = a.dataset.chapter
          ? ids.indexOf(a.dataset.chapter)
          : (partOf(a)?.index ?? chapter);
        if (idx !== -1) requestChapter(idx, { fragment: a.dataset.fragment });
      });
      return;
    }
    if (a && text.contains(a)) {
      e.preventDefault();
      const href = a.getAttribute("href") || "";
      if (/^https?:\/\//i.test(href)) {
        if (e.isTrusted) post({ action: "external", url: href });
        return;
      }
      const id = a.dataset.chapter;
      const idx = id ? ids.indexOf(id) : (partOf(a)?.index ?? chapter);
      if (idx !== -1 && (id || a.hash))
        requestChapter(idx, {
          fragment: a.dataset.fragment || a.hash.slice(1),
        });
      else status("This link points outside the current book.");
      return;
    }
    if (
      !text.contains(e.target) ||
      !getSelection().isCollapsed ||
      !document.caretRangeFromPoint
    )
      return;
    if (isPicture(e.target)) {
      const part = partOf(e.target);
      for (const [id, r] of locations) {
        const note = notes.find((n) => n.id === id);
        if (
          partOf(r.startContainer) === part &&
          r.intersectsNode(e.target) &&
          note?.pictures?.some((p) => p.src === e.target.dataset.src)
        )
          return offer(id, { left: e.clientX - 40, top: e.clientY - 14, bottom: e.clientY + 14 });
      }
      return pickPicture(e.target);
    }
    // A click on a highlight offers what can be done with it.
    const caret = document.caretRangeFromPoint(e.clientX, e.clientY);
    if (!caret) return;
    for (const [id, r] of locations)
      if (r.isPointInRange(caret.startContainer, caret.startOffset)) {
        return offer(id, { left: e.clientX - 40, top: e.clientY - 14, bottom: e.clientY + 14 });
      }
    // In the box of a marked figure, the smallest when one is inside another.
    let inside = null;
    for (const [id, r] of locations) {
      if (!notes.find((n) => n.id === id)?.area) continue;
      const box = r.getBoundingClientRect(),
        size = box.width * box.height;
      if (e.clientX < box.left || e.clientX > box.right || e.clientY < box.top || e.clientY > box.bottom)
        continue;
      if (!inside || size < inside.size) inside = { id, size };
    }
    if (inside)
      offer(inside.id, { left: e.clientX - 40, top: e.clientY - 14, bottom: e.clientY + 14 });
  });
  // What can be done with a highlight. One of a picture alone has no words to copy or set.
  function offer(id, box) {
    const note = notes.find((n) => n.id === id),
      words = !!note?.exact;
    showTools(
      [
        ["annotate", note?.body ? "Edit note" : "Note", "N"],
        ["remove", "Remove", "⌫"],
        ...(words ? [["copy", "Copy"]] : []),
        ["copysource", "Copy with source"],
        ...(words ? [["cardcopy", "Copy card"]] : []),
        ...(shared[id]
          ? [
              ["copylink", "Copy link"],
              ["unshare", "Unshare"],
            ]
          : [["sharelink", "Share link"]]),
        ...(words ? [["card", "⋯"]] : []),
      ],
      box,
    );
    marked = id;
  }
  reading.addEventListener("scroll", () => {
    if (held && held.top !== reading.scrollTop) held = null;
    if (steady && steady.scroll !== reading.scrollTop) steady = null;
    fill();
    if (!footnote.hidden && footnoteFor) {
      const box = footnoteFor.getBoundingClientRect();
      if (box.bottom < 0 || box.top > innerHeight) hideFootnote();
      else placeFootnote(footnoteFor);
    }
    if (!marked && !picked) tools.hidden = true;
    else hideTools();
    clearTimeout(saveTimer);
    const passing = glancing();
    saveTimer = setTimeout(() => {
      record(passing);
      rememberLine();
    }, 120);
    if (find.drawn !== null && Math.abs(reading.scrollTop - find.drawn) > innerHeight) drawFinds();
  });
  let lastStir = 0;
  for (const kind of ["mousemove"])
    addEventListener(
      kind,
      () => {
        const now = Date.now();
        if (now - lastStir < 400) return;
        lastStir = now;
        post({ action: "activity" });
      },
      { passive: true },
    );
  // A range's own text runs paragraphs together. Read it as a selection, which keeps the
  // breaks between paragraphs, then put back what the reader had selected.
  function plainText(range) {
    const selection = getSelection();
    const kept = Array.from({ length: selection.rangeCount }, (_, i) => selection.getRangeAt(i));
    selection.removeAllRanges();
    selection.addRange(range);
    const words = selection.toString();
    selection.removeAllRanges();
    for (const r of kept) selection.addRange(r);
    return words;
  }
  // Tell the window when a note or the find bar has the caret, so it hands the page the
  // keyboard, ⌘V and ⌘C included.
  const typingIn = (node) => !!node?.matches?.("textarea,input");
  document.addEventListener("focusin", (e) => {
    if (typingIn(e.target)) post({ action: "typing", on: true });
  });
  document.addEventListener("focusout", (e) => {
    if (typingIn(e.target) && !typingIn(e.relatedTarget)) post({ action: "typing", on: false });
  });
  // AppKit gives arrow and other function keys characters from U+F700 to U+F8FF. They must
  // never be typed into a note as text.
  document.addEventListener("beforeinput", (e) => {
    if (e.data && /[\uF700-\uF8FF]/.test(e.data)) e.preventDefault();
  });
  document.addEventListener("keydown", (e) => {
    const typing = e.target.closest?.("textarea,input");
    if ((e.metaKey || e.ctrlKey) && ["=", "+", "-"].includes(e.key)) {
      e.preventDefault();
      command(e.key === "-" ? "smaller" : "bigger");
      return;
    }
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      endEdit();
      post({ action: "find" });
      return;
    }
    if ((e.metaKey || e.ctrlKey) && !e.altKey && e.key.toLowerCase() === "f") {
      e.preventDefault();
      return openFind();
    }
    if ((e.metaKey || e.ctrlKey) && !e.altKey && e.key.toLowerCase() === "g") {
      e.preventDefault();
      return command(e.shiftKey ? "findprevious" : "findnext");
    }
    // The Mac window sees its shortcuts before the page does. Elsewhere the page has the
    // keyboard to itself and passes on the ones it does not answer.
    if (beside && e.ctrlKey && !e.altKey && !e.metaKey) {
      const name = e.key.toLowerCase();
      if ((e.shiftKey ? "ohtd" : "omlqw\\0").includes(name) && name.length === 1) {
        e.preventDefault();
        endEdit();
        return post({ action: "shortcut", keys: `ctrl-${e.shiftKey ? "shift-" : ""}${name}` });
      }
    }
    if (e.target === $("findText")) {
      // An input method uses Return and Escape itself while it is composing.
      if (e.isComposing) return;
      if (e.key === "Enter") {
        e.preventDefault();
        command(e.shiftKey ? "findprevious" : "findnext");
      } else if (e.key === "Escape") {
        e.preventDefault();
        closeFind();
      }
      return;
    }
    if (typing) {
      if (e.key === "Escape" || ((e.metaKey || e.ctrlKey) && e.key === "Enter")) {
        e.preventDefault();
        e.target.blur();
        reading.focus({ preventScroll: true });
      }
      return;
    }
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    const key = e.key.toLowerCase();
    if (key === "escape") {
      if (footnote.hidden && !openPanel() && tools.hidden && !$("find").hidden) return closeFind();
      hideFootnote();
      if (openPanel()) showPanel(null);
      hideTools();
      getSelection().removeAllRanges();
      return;
    }
    if (marked && (key === "backspace" || key === "delete")) {
      e.preventDefault();
      return command("remove");
    }
    const action = {
      arrowleft: "previous",
      arrowright: "next",
      h: "highlight",
      n: "annotate",
      "[": "toc",
      "]": "notes",
    }[key];
    if (action) {
      e.preventDefault();
      command(action);
    }
  });

  // ---- look: the theme's tokens, light or dark, and the size of the type ----
  // Keep the first visible line in place while the new typeface reflows the page.
  let appearanceRevision = 0;
  function reflow(change) {
    const revision = ++appearanceRevision;
    const content = stack;
    const probe = firstCaret();
    const anchor = probe && text.contains(probe.startContainer) ? probe : null;
    const oldY = anchor?.getBoundingClientRect().top;
    const was = parts.length ? place() : null;
    change();
    if (!parts.length) return;
    const restore = () => {
      if (revision !== appearanceRevision || stack !== content || restoring) return;
      arrange();
      if (anchor) reading.scrollTop += anchor.getBoundingClientRect().top - oldY;
      else if (reading.scrollTop && partAt(was.chapter)) goOffset(partAt(was.chapter), was.offset);
    };
    restore();
    const adjusted = reading.scrollTop;
    document.fonts.ready.then(() => {
      if (Math.abs(adjusted - reading.scrollTop) < 2) restore();
    });
  }
  function applyLook(look) {
    for (const [name, value] of Object.entries(look.vars)) root.style.setProperty(name, value);
    root.classList.toggle("dark", !!look.dark);
    root.dataset.theme = look.theme;
    // The theme's own CSS, after the page's, so it can restyle the book text.
    let style = document.getElementById("themeCss");
    if (!style) {
      style = document.createElement("style");
      style.id = "themeCss";
      document.head.appendChild(style);
    }
    if (style.textContent !== (look.css || "")) style.textContent = look.css || "";
    // Each theme is a small "Aa" tile in its own paper, ink and typeface.
    $("themeChoice").replaceChildren(
      ...look.themes.map((theme) => {
        const button = element("button");
        const aa = element("span", "Aa");
        aa.className = "tile-aa";
        const name = element("span", theme.name);
        name.className = "tile-name";
        button.append(aa, name);
        button.title = theme.name;
        button.dataset.themeId = theme.id;
        if (theme.paper) button.style.setProperty("--tile-paper", theme.paper);
        if (theme.print) button.style.setProperty("--tile-print", theme.print);
        if (theme.read) aa.style.fontFamily = theme.read;
        button.setAttribute("aria-pressed", String(theme.id === look.theme));
        return button;
      }),
    );
  }
  const setLook = (look) => reflow(() => applyLook(look));
  function applySize(size) {
    fontSize = size;
    root.style.setProperty("--type", size + "px");
    $("sizeValue").textContent = size;
  }
  function setFontSize(size) {
    if (Number.isInteger(size) && size >= 15 && size <= 24 && size !== fontSize)
      reflow(() => applySize(size));
  }
  window.leafdesk = {
    setLook, setFontSize,
    // The book's cover for quote cards, sent after the book opens when it has a good one.
    cover(url) {
      const img = new Image();
      img.onload = () => (bookCover = img);
      img.src = url;
    },
    init(data) {
      applyLook(data.look);
      applySize(data.size || 18);
      ids = data.ids;
      titles = data.titles;
      continued = data.continued || [];
      contents = data.contents || [];
      notes = data.notes;
      book = data.book || {};
      bookCover = null;
      copy = !!data.copy;
      savedLine = data.savedLine || "";
      savedWhere = data.savedWhere || "";
      chapterPage(data.page);
      if (data.error) status(data.error);
    },
    // Used by the packaged-app smoke test after init. Check the first rendered text
    // range in the viewport, including hit testing, before reporting its contents.
    probe() {
      const probe = () => {
        const paragraph = text.querySelector("p");
        if (!paragraph) return;
        const range = document.createRange();
        range.selectNodeContents(paragraph);
        const box = range.getClientRects()[0];
        const at = box && document.elementFromPoint(box.left + 1, box.top + box.height / 2);
        if (!at || !paragraph.contains(at)) {
          requestAnimationFrame(probe);
          return;
        }
        post({action: "painted", title: partAt(chapter).title.textContent, text: paragraph.innerText});
      };
      document.fonts.ready.then(() => requestAnimationFrame(probe));
    },
    page: chapterPage,
    peeked,
    found: setFound,
    foundin: setFoundIn,
    command,
    saved(data) {
      // Notes are saved as they are typed, so a save must never disturb the caret.
      const typed = editing ? noteNodes.get(editing)?.querySelector("textarea")?.value : null;
      notes = data.notes;
      if (editing && typed !== null) {
        const mine = notes.find((n) => n.id === editing);
        if (mine && mine.body && savedLine) savedShown = true;
      }
      if (wantEdit && data.id) {
        wantEdit = false;
        selection = null;
        getSelection().removeAllRanges();
        hideTools();
        repaint();
        beginEdit(data.id);
      } else if (!editing) {
        if (data.id && selection) {
          selection = null;
          getSelection().removeAllRanges();
          hideTools();
        }
        repaint();
      } else repaint();
      updateList();
    },
    error(message) {
      wantEdit = false;
      status(message);
    },
    status,
    picture({ file, data }) {
      if (!data) return;
      kept.set(file, data);
      for (const img of $("notesList").querySelectorAll("img.thumb"))
        if (img.dataset.file === file) img.src = data;
    },
    publishing(message) {
      toast(message, [], true);
    },
    shares(map) {
      shared = map || {};
      updateList();
    },
    linked({ url, note, said }) {
      toast(said, [
        ["Open", () => post({ action: "external", url })],
        ["Unshare", () => post({ action: "unshare", note })],
      ]);
    },
  };
  post({ action: "ready" });
})();
