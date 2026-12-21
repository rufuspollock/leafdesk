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
  let cached = { nodes: [], joined: "", astral: [] };
  // Finding words in the book. The matches are worked out in src/reader/find.rs; the page
  // draws this chapter's and knows the way back.
  const find = {
    ranges: [], // this chapter's matches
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
  function indexText() {
    const walker = document.createTreeWalker(text, NodeFilter.SHOW_TEXT);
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
    cached = { nodes, joined, astral };
  }
  function rangeAt(start, end) {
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
    const r = sel.getRangeAt(0);
    if (!text.contains(r.startContainer) || !text.contains(r.endContainer))
      return null;
    const head = document.createRange();
    head.selectNodeContents(text);
    head.setEnd(r.startContainer, r.startOffset);
    const before = head.toString(),
      exact = r.toString(),
      start = [...before].length;
    if (!exact.trim()) return null;
    const after = cached.joined.slice(before.length + exact.length);
    return {
      chapter: ids[chapter],
      exact,
      prefix: [...before].slice(-40).join(""),
      suffix: [...after].slice(0, 40).join(""),
      start,
      end: start + [...exact].length,
    };
  }
  function resolve(note) {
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
      return rangeAt(pos, pos + note.exact.length);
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
      : rangeAt(winner, winner + note.exact.length);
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
    for (const note of notes.filter((n) => n.chapter === ids[chapter])) {
      const range = resolve(note);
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
        title.selectNodeContents($("chapterTitle"));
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
    if (!box.width && !box.height) return reading.scrollTop < innerHeight;
    return box.bottom > -innerHeight && box.top < innerHeight * 2;
  }
  // Where the first line on screen is in the chapter's text.
  function firstShown() {
    const at = document.caretRangeFromPoint?.(
      text.getBoundingClientRect().left + 5,
      reading.getBoundingClientRect().top + 8,
    );
    const entry = at && cached.nodes.find((n) => n.node === at.startContainer);
    return entry && !pdf ? entry.offset + at.startOffset : 0;
  }
  function openFind() {
    clearTimeout(find.leaving);
    endEdit();
    if (openPanel()) showPanel(null);
    hideTools();
    const box = $("find"),
      input = $("findText");
    if (!findOpen()) {
      find.origin = { chapter, offset: scrollFraction() };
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
    find.ranges = [];
    find.now = -1;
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
    if (origin.chapter !== chapter)
      return post({ action: "chapter", index: origin.chapter, offset: origin.offset });
    reading.scrollTop = origin.offset * (reading.scrollHeight - reading.clientHeight);
  }
  // What was found: how it is said, and this chapter's matches as places in its text.
  function setFound(data) {
    find.said = data.said;
    if (find.query === $("findText").value && find.query) $("findCount").textContent = data.said;
    $("findNote").textContent = data.note;
    $("findNote").hidden = !data.note;
    for (const name of ["findprevious", "findnext"])
      $("find").querySelector('[data-command="' + name + '"]').disabled = !data.total;
    find.ranges = data.places
      .filter(([, end]) => end <= cached.joined.length)
      .map(([start, end]) => rangeAt(start, end));
    find.now = data.now ?? -1;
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
    if (!box.width && !box.height) reading.scrollTop = 0;
    // Already in plain sight: leave the page still.
    else if (
      box.top < view.top + 24 ||
      box.bottom > view.bottom - 48 ||
      (box.top < bar.bottom && box.right > bar.left)
    )
      reading.scrollTop += box.top - view.top - reading.clientHeight * 0.28;
    const origin = find.origin;
    $("findBack").hidden =
      origin.chapter === chapter && Math.abs(scrollFraction() - origin.offset) < 1e-4;
  }
  // Nothing is looked for until Return. Return again, on the same words, goes to the next.
  function lookFor() {
    const query = $("findText").value;
    if (query === find.query) return false;
    find.query = query;
    post({ action: "findtext", query, chapter, from: firstShown() });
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
  function blockOf(node) {
    let at = node.nodeType === Node.TEXT_NODE ? node.parentElement : node;
    const block = at?.closest(
      "p,li,blockquote,h1,h2,h3,h4,h5,h6,pre,figure,table,dd,dt,.pdf-sheet",
    );
    if (block && text.contains(block) && block !== text) return block;
    while (at && at.parentElement !== text) at = at.parentElement;
    return at || text.lastElementChild;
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
      const first = lineBoxes(range)[0] || range.getBoundingClientRect();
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
      let floor = -Infinity;
      for (const item of shown) {
        const node = item.node;
        node.style.left = x + "px";
        node.style.width = width + (node.classList.contains("edit") ? 10 : 0) + "px";
        fitArea(node);
        const size = parseFloat(getComputedStyle(node).fontSize) || 14.5;
        // Level means the middles of the two first lines agree.
        const level = (item.top + item.bottom) / 2 - origin.top - (size * 1.45) / 2;
        const y = Math.max(level, floor);
        node.style.top = y + "px";
        // A note pushed down by its neighbour keeps a tick that leans back to its own line.
        const tick = node.querySelector(".tick"),
          drop = y - level;
        if (drop > 0.5) {
          const length = Math.hypot(10, drop);
          tick.style.width = length + "px";
          tick.style.left = -8 - length + "px";
          tick.style.transform = "rotate(" + Math.atan2(drop, 10) + "rad)";
        } else tick.style.cssText = "";
        floor = y + node.offsetHeight + 10;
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
  addEventListener("resize", arrange);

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
      element("h2", notes.length === 1 ? "1 note" : notes.length + " notes"),
      element("div", savedWhere, "where"),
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
        if (idx !== chapter) requestChapter(idx, { note: note.id });
        else visit(note.id);
      };
      list.append(item);
    }
  }
  let savedWhere = "";
  function visit(id) {
    const range = locations.get(id);
    if (!range)
      return status("The original words have changed. Your note is still saved.");
    const r = range.getBoundingClientRect();
    reading.scrollTop +=
      r.top - reading.getBoundingClientRect().top - reading.clientHeight * 0.28;
  }

  // ---- moving through the book ----
  function scrollFraction() {
    return (
      reading.scrollTop /
      Math.max(1, reading.scrollHeight - reading.clientHeight)
    );
  }
  function record(passing = glancing()) {
    if (!ids.length || restoring) return;
    // Reading on with the bar open: this is now the place to come back to.
    if (!passing && findOpen()) {
      find.origin = { chapter, offset: scrollFraction() };
      $("findBack").hidden = true;
    }
    post({
      action: "position",
      passing,
      chapter,
      offset: Math.max(0, Math.min(1, scrollFraction())),
    });
  }
  function requestChapter(index, destination = {}) {
    if (index < 0 || index >= ids.length) return;
    endEdit();
    record();
    post({ action: "chapter", index, ...destination });
  }
  function showSearch(phrase) {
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
    found = rangeAt(starts[at], ends[at + query.length - 1]);
    reading.scrollTop +=
      found.getBoundingClientRect().top -
      reading.getBoundingClientRect().top -
      reading.clientHeight * 0.28;
    drawMarks();
    foundTimer = setTimeout(() => {
      found = null;
      drawMarks();
    }, 12000);
  }

  // ---- the top of a chapter: the book's own heading and its epigraphs ----
  // The leading blocks of the chapter, looking through wrappers such as <section>.
  function leadingBlocks(limit) {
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
    walk(text);
    return blocks;
  }
  function opening(title) {
    const alnum = (s) => s.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "");
    const want = alnum(title || "");
    const blocks = leadingBlocks(14);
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
    footnotePinned = false,
    footnoteTimer;
  function chapterDocument(index) {
    if (index === chapter) return Promise.resolve(text);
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
  function noteNodesFor(a, root) {
    if (!root) return null;
    const fragment = a.dataset.fragment;
    const target = Array.from(root.querySelectorAll("[id]")).find((n) => n.id === fragment);
    if (!target) return null;
    const block = target.closest("p,li,aside,dd,div,blockquote,section,td") || target;
    if (block === root || block.textContent.length > 6000) return null;
    const kind = (block.dataset.type || "") + " " + (target.dataset.type || "");
    const backlink =
      a.id && Array.from(block.querySelectorAll("a[data-fragment]")).some((l) => l.dataset.fragment === a.id);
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
        if (link.dataset.fragment === a.id || /backlink/.test(link.dataset.type || "")) {
          const mark = element("span", link.textContent.trim(), "fn-mark");
          link.replaceWith(mark);
        }
      return copy;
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
    const index = id ? ids.indexOf(id) : chapter;
    if (index < 0) return false;
    const nodes = noteNodesFor(a, await chapterDocument(index));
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
  function chapterPage(data) {
    clearTimeout(saveTimer);
    clearTimeout(foundTimer);
    found = null;
    restoring = true;
    selection = null;
    editing = null;
    hideTools();
    for (const node of noteNodes.values()) node.remove();
    noteNodes.clear();
    folded.clear();
    chapter = data.index;
    $("chapterTitle").textContent = titles[chapter];
    $("chapterNumber").textContent = eyebrow(chapter);
    $("chapterNumber").hidden = !$("chapterNumber").textContent || continued[chapter];
    $("chapterTitle").hidden = !!continued[chapter];
    if (data.error) text.textContent = data.error;
    else text.innerHTML = data.html;
    const sheet = text.querySelector(".pdf-sheet");
    pdf = !!sheet;
    document.body.classList.toggle("pdf", pdf);
    leaf.classList.toggle("sheet", pdf);
    geometry();
    // Fit Poppler word boxes to their printed widths for exact mouse selection.
    if (sheet) {
      const width = sheet.clientWidth;
      sheet.querySelectorAll(".pdf-word[data-width]").forEach(word => {
        const natural = word.getBoundingClientRect().width;
        if (natural > 0) word.style.transform = "scaleX(" + (Number(word.dataset.width) * width / natural) + ")";
      });
    }
    if (!pdf && !continued[chapter]) opening(titles[chapter]);
    for (const a of text.querySelectorAll("a[data-fragment]"))
      if (maybeNote(a)) a.classList.add("note-call");
    hideFootnote();
    $("nextChapter").hidden = chapter >= ids.length - 1;
    $("end").hidden = $("nextChapter").hidden;
    buildToc();
    indexText();
    paint();
    updateList();
    find.ranges = [];
    find.now = -1;
    function restore() {
      if (chapter !== data.index) return;
      if (data.find && findOpen()) setFound(data.find);
      if (data.find?.go) {
        // Finding has already scrolled to its match.
      } else if (data.search) showSearch(data.search);
      else if (data.note) visit(data.note);
      else if (data.fragment) {
        const target = Array.from(text.querySelectorAll("[id]")).find(
          (n) => n.id === data.fragment,
        );
        if (target) target.scrollIntoView();
        else reading.scrollTop = 0;
      } else
        reading.scrollTop =
          (data.offset || 0) * (reading.scrollHeight - reading.clientHeight);
      arrange();
      restoring = false;
      // Turned to by hand with the bar open.
      if (findOpen() && !data.find?.go) record(false);
    }
    // Await font metrics so position restoration survives the first font swap.
    requestAnimationFrame(() => {
      document.fonts.ready.then(restore);
    });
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
        requestChapter(chapter + 1);
        break;
      case "previous":
        requestChapter(chapter - 1);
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
    const mode = e.target.closest("[data-mode]");
    if (mode && $("aa").contains(mode)) return post({ action: "look", mode: mode.dataset.mode });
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
      const idx = inNote.dataset.chapter ? ids.indexOf(inNote.dataset.chapter) : chapter;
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
        const idx = a.dataset.chapter ? ids.indexOf(a.dataset.chapter) : chapter;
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
      const idx = id ? ids.indexOf(id) : chapter;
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
    if (!footnote.hidden && footnoteFor) {
      const box = footnoteFor.getBoundingClientRect();
      if (box.bottom < 0 || box.top > innerHeight) hideFootnote();
      else placeFootnote(footnoteFor);
    }
    if (!marked) tools.hidden = true;
    else hideTools();
    clearTimeout(saveTimer);
    const passing = glancing();
    saveTimer = setTimeout(() => record(passing), 120);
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
    const content = text.firstChild;
    const bounds = text.getBoundingClientRect();
    const top = reading.getBoundingClientRect().top + 8;
    const probe = document.caretRangeFromPoint?.(bounds.left + 5, top);
    const anchor = probe && text.contains(probe.startContainer) ? probe : null;
    const oldY = anchor?.getBoundingClientRect().top;
    const position = scrollFraction();
    const scrollTop = reading.scrollTop;
    change();
    const restore = () => {
      if (revision !== appearanceRevision || text.firstChild !== content) return;
      if (anchor) reading.scrollTop += anchor.getBoundingClientRect().top - oldY;
      else if (scrollTop) reading.scrollTop = position * (reading.scrollHeight - reading.clientHeight);
      arrange();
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
    for (const button of $("modeChoice").querySelectorAll("button"))
      button.setAttribute("aria-pressed", String(button.dataset.mode === look.mode));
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
    reflow(() => applyLook(look));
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
        post({action: "painted", title: $("chapterTitle").textContent, text: paragraph.innerText});
      };
      document.fonts.ready.then(() => requestAnimationFrame(probe));
    },
    page: chapterPage,
    peeked,
    found: setFound,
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
        paint();
        beginEdit(data.id);
      } else if (!editing) {
        if (data.id && selection) {
          selection = null;
          getSelection().removeAllRanges();
          hideTools();
        }
        paint();
      } else paint();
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
