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
    selection = null,
    marked = null, // the highlight the tools are open on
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
  // The chapters on the page, in order. Scrolling, more are added as the reader nears an end;
  // in pages, there is one, with the files that carry it on.
  let parts = [],
    stack = 0, // counts the times the page has been filled afresh
    turn = 0, // which page the app last sent, so a late word about an older one is ignored
    stale = false, // the parts were laid out for the other way of reading
    flow = false, // the reader has chosen pages rather than scrolling
    paged = false, // and this book can be read so
    held = null, // a chapter just gone to, which is the current one until the reader scrolls
    keep = null; // a place to go back to when the page is filled again
  // Pages: how many columns, their width and gap, the width of a page, and where we are.
  const sheet = { count: 1, col: 620, gap: 0, x: 0, view: 0, page: 0, pages: 1, at: null };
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
    $("status").textContent = message;
    $("status").hidden = !message;
    clearTimeout(statusTimer);
    statusTimer = setTimeout(() => {
      $("status").hidden = true;
    }, 6500);
  }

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
    if (!exact.trim()) return null;
    const after = part.cached.joined.slice(before.length + exact.length);
    return {
      chapter: ids[part.index],
      exact,
      prefix: [...before].slice(-40).join(""),
      suffix: [...after].slice(0, 40).join(""),
      start,
      end: start + [...exact].length,
    };
  }
  function resolve(note, part) {
    const { cached } = part;
    const content = cached.joined;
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
    return winner < 0 || tied
      ? null
      : rangeAt(part, winner, winner + note.exact.length);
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
  function paint() {
    locations.clear();
    const shown = new Map(parts.map((p) => [ids[p.index], p]));
    for (const note of notes) {
      const part = shown.get(note.chapter);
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
    for (const range of locations.values()) draw(range, "");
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
    if (to > 400 && !paged) {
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
    if (paged) return box.left > -innerWidth && box.left < innerWidth * 2;
    return box.bottom > -innerHeight && box.top < innerHeight * 2;
  }
  function firstCaret() {
    const view = reading.getBoundingClientRect();
    const left = paged ? view.left + sheet.x : text.getBoundingClientRect().left;
    return document.caretRangeFromPoint?.(left + 5, view.top + (paged ? LEAD + 10 : 8));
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
    paged = flow && !pdf;
    document.body.classList.toggle("paged", paged);
    if (paged) return pageGeometry();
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
  // Pages: two columns when there is room for two good ones, else one with its margin.
  function pageGeometry() {
    const two = innerWidth >= 50 * fontSize + 192;
    wide = !two && innerWidth >= MARGIN_FROM;
    sheet.count = two ? 2 : 1;
    if (two) {
      sheet.col = Math.floor(Math.min(620, innerWidth / 2 - 88));
      sheet.gap = Math.floor(Math.min(innerWidth / 2 - sheet.col, 110));
      sheet.x = sheet.gap / 2;
    } else {
      sheet.col = Math.floor(Math.min(620, innerWidth - 48));
      sheet.gap = innerWidth - sheet.col;
      sheet.x = wide ? Math.max(12, (sheet.gap - 280) / 1.6) : sheet.gap / 2;
    }
    sheet.view = sheet.count * (sheet.col + sheet.gap);
    for (const [name, value] of [
      ["--col", sheet.col],
      ["--gap", sheet.gap],
      ["--x", sheet.x],
      ["--view", sheet.view],
      ["--leaf", sheet.count * sheet.col + (sheet.count - 1) * sheet.gap],
      ["--tall", Math.max(120, reading.clientHeight - LEAD - 22)],
    ])
      root.style.setProperty(name, value + "px");
    document.body.classList.toggle("narrow", !wide);
  }
  // Which column a place on screen is in, counted from the first of the chapter.
  const columnAt = (x) =>
    Math.floor((x - text.getBoundingClientRect().left + sheet.gap / 2) / (sheet.col + sheet.gap));
  // The sides of the text column round a place on screen.
  function columnBox(x) {
    const box = text.getBoundingClientRect();
    if (!paged) return box;
    const left = box.left + columnAt(x) * (sheet.col + sheet.gap);
    return { left, right: left + sheet.col, width: sheet.col };
  }
  // How far down the text a place on screen is, as if it were all one column.
  function along(x, y) {
    if (!paged) return y - reading.getBoundingClientRect().top + reading.scrollTop;
    const tall = text.clientHeight;
    return columnAt(x) * tall + Math.max(0, Math.min(tall, y - text.getBoundingClientRect().top));
  }
  // Where a chapter begins and ends, measured the same way.
  function span(part) {
    const boxes = part.node.getClientRects(),
      first = boxes[0],
      last = boxes[boxes.length - 1];
    if (!first) return { start: 0, end: 1 };
    const start = along(first.left + 1, first.top);
    return { start, end: Math.max(start + 1, along(last.left + 1, last.bottom)) };
  }
  const here = () =>
    paged ? sheet.page * sheet.count * text.clientHeight : reading.scrollTop + LEAD;
  function goAlong(pos, room = 0) {
    if (paged) turnTo(Math.floor((pos + 2) / (sheet.count * text.clientHeight)));
    else reading.scrollTop = pos - LEAD - room;
  }
  // Brings a passage or an element into view, a little way down the window.
  function goTo(what, share = 0.28) {
    const box = what.getClientRects()[0] || what.getBoundingClientRect();
    goAlong(along(box.left + 1, box.top), share ? reading.clientHeight * share - LEAD : 0);
  }
  function goOffset(part, offset) {
    const { start, end } = span(part);
    goAlong(offset > 0 ? Math.min(start + offset * (end - start), end - 4) : start);
  }
  function countPages() {
    const last = parts[parts.length - 1];
    if (!paged || !last) return;
    sheet.pages = Math.max(
      1,
      Math.ceil((span(last).end - 2) / (sheet.count * text.clientHeight)),
    );
    // The last page is as wide as the others, so it can be turned to in full.
    $("tail").style.left = (sheet.pages - 1) * sheet.view + "px";
  }
  function turnTo(page) {
    countPages();
    const was = sheet.page;
    sheet.page = Math.max(0, Math.min(sheet.pages - 1, page));
    if (sheet.page !== was) held = null;
    reading.scrollLeft = sheet.page * sheet.view;
    reading.scrollTop = 0;
    const at = firstCaret();
    sheet.at = at && text.contains(at.startContainer) ? at : null;
  }
  // The window or the type changed: back to the page with the line that was first.
  function returnToPage() {
    const at = sheet.at;
    if (at && text.contains(at.startContainer)) {
      const box = at.getClientRects()[0] || at.getBoundingClientRect();
      goAlong(along(box.left + 1, box.top));
      sheet.at = at;
    } else turnTo(sheet.page);
  }
  // A page on or back; past the end, the next chapter.
  function turnPage(by) {
    if (restoring) return;
    const to = sheet.page + by;
    hideFootnote();
    if (to >= sheet.pages) return requestChapter(headAfter(parts[parts.length - 1].index));
    if (to < 0) return requestChapter(parts[0].index - 1, { offset: 1 });
    endEdit();
    held = null;
    turnTo(to);
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => record(), 120);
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
  // The open note sits under its passage, or above it when there is no room below, on the
  // page being read when the passage runs over from another.
  function placeOpenNote({ range, node }, origin) {
    const view = reading.getBoundingClientRect(),
      lines = lineBoxes(range),
      seen = lines.filter((b) => b.left >= view.left && b.left < view.right),
      first = seen[0] || lines[0] || range.getBoundingClientRect(),
      column = columnBox(first.left + 1),
      same = (seen.length ? seen : lines).filter((b) => b.left >= column.left - 1 && b.left < column.right),
      last = same[same.length - 1] || first,
      page = text.getBoundingClientRect();
    node.style.left = column.left - origin.left + "px";
    node.style.width = column.width + "px";
    fitArea(node);
    const tall = node.offsetHeight;
    let y = last.bottom + 8;
    if (y + tall > page.bottom) y = first.top - 8 - tall;
    if (y < page.top) y = page.bottom - tall;
    node.style.top = y - origin.top + "px";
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
      const first = lineBoxes(range)[0] || range.getBoundingClientRect();
      shown.push({ note, range, at: along(first.left + 1, first.top), top: first.top, bottom: first.bottom, left: first.left });
    }
    shown.sort((a, b) => a.at - b.at || a.left - b.left);
    const keep = new Set(shown.map((s) => s.note.id));
    for (const [id, node] of noteNodes)
      if (!keep.has(id)) {
        node.remove();
        noteNodes.delete(id);
      }
    for (const item of shown) {
      item.node = noteNode(item.note);
      // Pages with no margin: the note is a mark, and opens over the page when clicked.
      const open = item.node.dataset.edit === "1";
      item.node.classList.toggle("fold", !wide && !paged);
      item.node.classList.toggle("mark", !wide && paged && !open);
      item.node.classList.toggle("pop", !wide && paged && open);
      if (!item.node.isConnected) layer.append(item.node);
    }
    const origin = layer.getBoundingClientRect(),
      column = leaf.getBoundingClientRect();
    if (wide) {
      const side = column.right - origin.left + 32,
        x = side,
        width = Math.max(160, Math.min(240, (paged ? innerWidth : origin.right - origin.left) - x - 12));
      let floor = -Infinity,
        page = 0;
      for (const item of shown) {
        const node = item.node;
        const on = paged ? columnAt(item.left + 1) : 0;
        if (on !== page) floor = -Infinity;
        page = item.page = on;
        node.style.left = x + page * sheet.view + "px";
        node.style.width = width + (node.classList.contains("edit") ? 10 : 0) + "px";
        fitArea(node);
        const size = parseFloat(getComputedStyle(node).fontSize) || 14.5;
        // Level means the middles of the two first lines agree.
        item.level = (item.top + item.bottom) / 2 - origin.top - (size * 1.45) / 2;
        item.y = Math.max(item.level, floor);
        floor = item.y + node.offsetHeight + 10;
      }
      // A page has a foot, and nothing below it can be scrolled to: notes there move up.
      if (paged) {
        const foot = text.getBoundingClientRect().bottom - origin.top + 12;
        let limit = foot;
        for (let i = shown.length - 1; i >= 0; i--) {
          const item = shown[i];
          if (shown[i + 1]?.page !== item.page) limit = foot;
          item.y = Math.max(4, Math.min(item.y, limit - item.node.offsetHeight));
          limit = item.y - 10;
        }
      }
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
    } else if (paged) {
      let last = null;
      for (const item of shown) {
        const node = item.node;
        node.querySelector(".tick").style.cssText = "";
        if (node.dataset.edit === "1") {
          placeOpenNote(item, origin);
          continue;
        }
        const side = columnBox(item.left + 1).right - origin.left + 2;
        let y = (item.top + item.bottom) / 2 - origin.top - 11;
        // Two notes that start on one line, or nearly, sit one under the other.
        if (last && last.side === side && y < last.y + 16) y = last.y + 16;
        last = { side, y };
        node.style.width = "";
        node.style.left = side + "px";
        node.style.top = y + "px";
      }
    } else {
      // Folded: each note sits under the paragraph its passage ends in, with room made for it.
      const groups = new Map();
      for (const item of shown) {
        const block = blockOf(item.range.endContainer);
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
    const left = leaf.getBoundingClientRect().right + (paged ? reading.scrollLeft : 0) + 32;
    list.style.left = left + "px";
    list.style.width = Math.max(200, Math.min(300, innerWidth - left - 16)) + "px";
  }
  // Everything that depends on where the text has flowed to.
  function arrange() {
    layoutNotes();
    countPages();
    drawMarks();
    placeList();
  }
  new ResizeObserver(arrange).observe(leaf);
  addEventListener("resize", () => {
    arrange();
    if (restoring) return;
    if (paged) returnToPage();
    else holdLine();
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
      body,
    });
  }
  function flush() {
    clearTimeout(typeTimer);
    const node = noteNodes.get(editing),
      note = notes.find((n) => n.id === editing);
    if (!node || !note) return;
    const body = node.querySelector("textarea").value.trim();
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
    // Ready to write on, unless the note is too long for its panel: then from the top, to read.
    const at = area.scrollHeight > area.clientHeight + 1 ? 0 : area.value.length;
    area.setSelectionRange(at, at);
    if (paged) goTo(noteNodes.get(id), 0);
    else noteNodes.get(id).scrollIntoView({ block: "nearest" });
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
    // A note that grows can move to the next page.
    if (paged && noteNodes.has(editing)) goTo(noteNodes.get(editing), 0);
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
      selection = null;
      if (!marked) tools.hidden = true;
      return;
    }
    selection = n;
    marked = null;
    showTools(
      [
        ["highlight", "Highlight", "H"],
        ["annotate", "Note", "N"],
        ["copy", "Copy", "⌘C"],
      ],
      getSelection().getRangeAt(0).getBoundingClientRect(),
    );
  });
  document.addEventListener("pointerdown", (e) => {
    if (tools.contains(e.target)) e.preventDefault();
    else if (marked) hideTools();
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
    list.replaceChildren(
      element("h2", "Highlights & Notes"),
    );
    if (!notes.length)
      list.append(
        element("p", "Select a passage, then press H to highlight it or N to write beside it.", "empty"),
      );
    const order = (n) => [ids.indexOf(n.chapter), n.start];
    const sorted = [...notes].sort((a, b) => {
      const [ca, sa] = order(a),
        [cb, sb] = order(b);
      return ca - cb || sa - sb;
    });
    let under = null;
    for (const note of sorted) {
      const item = element("button", undefined, "item");
      const idx = ids.indexOf(note.chapter);
      // A chapter is named once, above its notes, even when the book cuts it into files.
      const name = titles[idx] || "Chapter no longer in the book";
      if (name !== under) list.append(element("div", name, "chapter"));
      under = name;
      const quote = element("div", undefined, "quote");
      quote.append(element("span", note.exact));
      item.append(quote);
      if (note.body) item.append(element("div", note.body.replace(/\n\s*\n/g, "\n"), "hand"));
      const date = dateLine(note);
      if (date) item.append(date);
      item.onclick = () => {
        if (idx === -1) return status("This chapter is missing. Your note is still saved.");
        if (!wide) showPanel(null);
        requestChapter(idx, { note: note.id });
      };
      list.append(item);
    }
    list.append(element("div", savedWhere, "where"));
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
    }
    else if (
      !paged &&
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
    if (!pdf && !stale && partAt(index)) {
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
      column = columnBox(box.left);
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
    const at = !paged && !pdf && firstCaret();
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
    if (paged) {
      if (!editing) returnToPage();
    } else holdLine();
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
    if (!pdf && !stale && !data.error && partAt(data.index)) {
      // Leave off any filling under way for an earlier request.
      stack++;
      filling = false;
      return arrive(data);
    }
    const mine = ++stack;
    filling = false;
    restoring = true;
    const show = (sources) => {
      if (mine === stack) fillAfresh(data, sources, mine);
    };
    // In pages a chapter comes with the files that carry it on.
    const wanted = [data.index];
    if (flow && !data.error) {
      for (let i = data.index; continued[i] && i > 0; ) wanted.unshift(--i);
      for (let i = data.index + 1; continued[i]; i++) wanted.push(i);
    }
    if (wanted.length === 1) return show([[data.index, data.html]]);
    Promise.all(
      wanted.map(async (index) => [
        index,
        index === data.index ? data.html : (await peek(index))?.source || "",
      ]),
    ).then(show);
  }
  function fillAfresh(data, sources, mine) {
    // A note may have been opened on the old page while the new one was fetched.
    endEdit();
    for (const node of noteNodes.values()) node.remove();
    noteNodes.clear();
    folded.clear();
    stale = false;
    held = null;
    chapter = data.index;
    parts = sources.map(([index, source]) => build(index, source));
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
    if (paged) arrange();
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
    } else if (keep?.chapter === data.index && keep.from) {
      const line = rangeAt(part, keep.from, keep.from + 1);
      go = () => goTo(line, 0);
    } else offset = data.offset || 0;
    if (offset !== undefined) go = () => goOffset(part, offset);
    go?.();
    keep = null;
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
    if (filling || restoring || paged || pdf || stale || !parts.length) return;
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
        const copied = marked
          ? notes.find((n) => n.id === marked)?.exact
          : getSelection().toString();
        if (copied) post({ action: "copy", text: copied });
        hideTools();
        break;
      }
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
    const cmd = e.target.closest("[data-command]");
    if (cmd && !text.contains(cmd)) {
      command(cmd.dataset.command);
      return;
    }
    const way = e.target.closest("[data-flow]");
    if (way && $("aa").contains(way))
      return post({ action: "look", pages: way.dataset.flow === "pages" });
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
    // A click on a highlight offers what can be done with it.
    const caret = document.caretRangeFromPoint(e.clientX, e.clientY);
    if (!caret) return;
    for (const [id, r] of locations)
      if (r.isPointInRange(caret.startContainer, caret.startOffset)) {
        const note = notes.find((n) => n.id === id);
        showTools(
          [
            ["annotate", note?.body ? "Edit note" : "Note", "N"],
            ["remove", "Remove", "⌫"],
            ["copy", "Copy"],
          ],
          { left: e.clientX - 40, top: e.clientY - 14, bottom: e.clientY + 14 },
        );
        marked = id;
        return;
      }
  });
  reading.addEventListener("scroll", () => {
    // In pages only turning moves the page; a selection dragged to the edge does not.
    if (paged && (reading.scrollLeft !== sheet.page * sheet.view || reading.scrollTop)) {
      reading.scrollLeft = sheet.page * sheet.view;
      reading.scrollTop = 0;
      return;
    }
    if (held && held.top !== reading.scrollTop) held = null;
    if (steady && steady.scroll !== reading.scrollTop) steady = null;
    fill();
    if (!footnote.hidden && footnoteFor) {
      const box = footnoteFor.getBoundingClientRect();
      if (box.bottom < 0 || box.top > innerHeight) hideFootnote();
      else placeFootnote(footnoteFor);
    }
    if (!marked) tools.hidden = true;
    else hideTools();
    clearTimeout(saveTimer);
    const passing = glancing();
    saveTimer = setTimeout(() => {
      record(passing);
      rememberLine();
    }, 120);
    if (find.drawn !== null && Math.abs(reading.scrollTop - find.drawn) > innerHeight) drawFinds();
  });
  // Pages turn once for each swipe or notch of the wheel, however long it coasts.
  let swiped = 0,
    lastWheel = 0,
    lastSize = 0,
    resting = true;
  reading.addEventListener(
    "wheel",
    (e) => {
      if (!paged || e.ctrlKey) return;
      // A long note open over the page scrolls itself.
      const area = e.target.closest?.(".mnote.pop textarea");
      if (area && area.scrollHeight > area.clientHeight) return;
      e.preventDefault();
      const by = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY,
        size = Math.abs(by),
        now = performance.now();
      // A new push: after a pause, or one that is stronger than the coasting before it.
      if (now - lastWheel > 140 || (size > 12 && size > lastSize * 1.6)) {
        if (now - lastWheel > 140 || !resting) swiped = 0;
        resting = true;
      }
      lastWheel = now;
      lastSize = size;
      if (!resting) return;
      swiped += by;
      if (Math.abs(swiped) < 24) return;
      resting = false;
      turnPage(swiped > 0 ? 1 : -1);
      swiped = 0;
    },
    { passive: false },
  );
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
    if (paged && !(key === " " && e.target.closest?.("button"))) {
      const by = {
        arrowleft: -1,
        arrowup: -1,
        pageup: -1,
        arrowright: 1,
        arrowdown: 1,
        pagedown: 1,
        " ": e.shiftKey ? -1 : 1,
      }[key];
      if (by) {
        e.preventDefault();
        return turnPage(by);
      }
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
      if (paged) returnToPage();
      else if (anchor) reading.scrollTop += anchor.getBoundingClientRect().top - oldY;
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
    flow = !!look.pages;
    for (const button of $("flowChoice").querySelectorAll("button"))
      button.setAttribute("aria-pressed", String((button.dataset.flow === "pages") === flow));
    $("themeChoice").replaceChildren(
      ...look.themes.map((theme) => {
        const button = element("button", theme.name);
        button.dataset.themeId = theme.id;
        button.setAttribute("aria-pressed", String(theme.id === look.theme));
        return button;
      }),
    );
  }
  function setLook(look) {
    if (!!look.pages === flow || pdf || !parts.length) return reflow(() => applyLook(look));
    // The other way of reading: fill the page again, at the line that is first now.
    endEdit();
    record();
    const first = firstShown();
    keep = first.from ? first : null;
    stale = true;
    applyLook(look);
    const now = place();
    post({ action: "chapter", index: keep ? keep.chapter : now.chapter, offset: now.offset });
  }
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
    init(data) {
      applyLook(data.look);
      applySize(data.size || 18);
      ids = data.ids;
      titles = data.titles;
      continued = data.continued || [];
      contents = data.contents || [];
      notes = data.notes;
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
  };
  post({ action: "ready" });
})();
