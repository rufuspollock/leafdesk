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
  const text = $("text"),
    reading = $("reading"),
    tools = $("selectionTools");
  let chapter = 0,
    ids = [],
    titles = [],
    notes = [],
    selection = null,
    editing = null,
    active = null;
  let searchMark = null,
    searchTimer;
  let locations = new Map(),
    fontSize = 21,
    saveTimer,
    statusTimer,
    waiting = false,
    restoring = true;
  let cached = { nodes: [], joined: "", astral: [] };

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
    function point(offset) {
      // Prefer the next text node at a boundary; a final end stays in the last.
      let lo = 0,
        hi = cached.nodes.length;
      while (lo < hi) {
        const mid = (lo + hi) >> 1;
        if (cached.nodes[mid].offset <= offset) lo = mid + 1;
        else hi = mid;
      }
      const entry = cached.nodes[Math.max(0, lo - 1)];
      return [entry.node, offset - entry.offset];
    }
    range.setStart(...point(start));
    range.setEnd(...point(end));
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
  function paint() {
    locations.clear();
    for (const note of notes.filter((n) => n.chapter === ids[chapter])) {
      const range = resolve(note);
      if (range) locations.set(note.id, range);
    }
    drawMarks();
  }
  function drawMarks() {
    const layer = $("highlights"),
      origin = layer.getBoundingClientRect(),
      batch = document.createDocumentFragment();
    function draw(range, current) {
      // Draw only text boxes. Whole element boxes can include margins or
      // the unselected ends of lines when a range crosses paragraphs.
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
        part.setStart(
          node,
          node === range.startContainer ? range.startOffset : 0,
        );
        part.setEnd(
          node,
          node === range.endContainer ? range.endOffset : node.length,
        );
        if (!part.collapsed)
          for (const box of part.getClientRects()) {
            if (box.width < 0.1 || box.height < 0.1) continue;
            const mark = document.createElement("i");
            if (current) mark.className = "active";
            mark.style.left = box.left - origin.left + "px";
            mark.style.top = box.top - origin.top + "px";
            mark.style.width = box.width + "px";
            mark.style.height = box.height + "px";
            batch.append(mark);
          }
        node = walker.nextNode();
      }
    }
    const current =
      editing?.chapter === ids[chapter]
        ? resolve(editing)
        : locations.get(active);
    for (const range of locations.values())
      if (range !== current) draw(range, false);
    if (current) draw(current, true);
    if (searchMark) draw(searchMark, true);
    layer.replaceChildren(batch);
  }
  new ResizeObserver(drawMarks).observe($("leaf"));

  function updateNotes() {
    const list = $("notesList");
    list.replaceChildren();
    if (!notes.length && $("editor").hidden)
      list.append(
        element(
          "p",
          "Select a passage to highlight it or add a note.",
          "empty",
        ),
      );
    for (const note of notes) {
      const item = element(
        "div",
        undefined,
        "note-item" + (active === note.id ? " current" : ""),
      );
      const jump = element("button", undefined, "jump");
      const idx = ids.indexOf(note.chapter);
      jump.append(
        element(
          "span",
          titles[idx] || "Original chapter unavailable",
          "note-section",
        ),
        element("div", note.exact, "note-quote"),
        element("div", note.body, "note-body"),
      );
      jump.onclick = () => {
        if (idx === -1)
          return status("This chapter is missing. Your note is still saved.");
        if (idx !== chapter) requestChapter(idx, { note: note.id });
        else visit(note.id);
      };
      const edit = element("button", "Edit note", "note-edit");
      edit.onclick = () => begin(note, note.id);
      item.append(jump, edit);
      list.append(item);
    }
  }
  function visit(id) {
    active = id;
    paint();
    updateNotes();
    const range = locations.get(id);
    if (!range)
      return status(
        "The original words have changed. Your note is still saved.",
      );
    const r = range.getBoundingClientRect();
    reading.scrollTop +=
      r.top - reading.getBoundingClientRect().top - reading.clientHeight * 0.28;
  }
  function showRail(id, open) {
    $(id).hidden = !open;
    if (open && innerWidth < 940)
      $(id === "toc" ? "margin" : "toc").hidden = true;
    post({
      action: "rails",
      toc: !$("toc").hidden,
      margin: !$("margin").hidden,
    });
  }
  function begin(note, id) {
    if (!$("editor").hidden && $("thought").value && editing?.id !== id)
      return status("Save or cancel the current note first.");
    selection = null;
    tools.hidden = true;
    editing = { ...note, id };
    waiting = false;
    $("editor").hidden = false;
    $("quote").textContent = note.exact;
    $("thought").value = note.body || "";
    $("remove").hidden = !id;
    $("remove").textContent = "Delete";
    showRail("margin", true);
    $("margin").scrollTop = 0;
    $("thought").focus();
    paint();
    updateNotes();
  }
  function closeEditor() {
    editing = null;
    waiting = false;
    $("editor").hidden = true;
    paint();
    updateNotes();
  }
  function submit(note, body) {
    if (!note || waiting) return;
    waiting = true;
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
  function scrollFraction() {
    return (
      reading.scrollTop /
      Math.max(1, reading.scrollHeight - reading.clientHeight)
    );
  }
  function record() {
    if (ids.length && !restoring)
      post({
        action: "position",
        chapter,
        offset: Math.max(0, Math.min(1, scrollFraction())),
      });
  }
  function requestChapter(index, destination = {}) {
    if (index < 0 || index >= ids.length) return;
    record();
    post({ action: "chapter", index, ...destination });
  }
  function buildToc() {
    const list = $("tocList");
    list.replaceChildren();
    titles.forEach((title, index) => {
      const b = element("button");
      b.setAttribute("aria-current", String(chapter === index));
      b.append(
        element("span", String(index + 1).padStart(2, "0"), "num"),
        element("span", title),
      );
      b.onclick = () => {
        if (innerWidth < 800) showRail("toc", false);
        requestChapter(index);
      };
      list.append(b);
    });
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
    searchMark = rangeAt(starts[at], ends[at + query.length - 1]);
    reading.scrollTop +=
      searchMark.getBoundingClientRect().top -
      reading.getBoundingClientRect().top -
      reading.clientHeight * 0.28;
    drawMarks();
    searchTimer = setTimeout(() => {
      searchMark = null;
      drawMarks();
    }, 12000);
  }
  function chapterPage(data) {
    clearTimeout(saveTimer);
    clearTimeout(searchTimer);
    searchMark = null;
    restoring = true;
    selection = null;
    tools.hidden = true;
    chapter = data.index;
    $("source").textContent = data.source;
    $("chapterTitle").textContent = titles[chapter];
    if (data.error) text.textContent = data.error;
    else text.innerHTML = data.html;
    // Fit Poppler word boxes to their printed widths for exact mouse selection.
    const sheet = text.querySelector(".pdf-sheet");
    if (sheet) {
      const width = sheet.clientWidth;
      sheet.querySelectorAll(".pdf-word[data-width]").forEach(word => {
        const natural = word.getBoundingClientRect().width;
        if (natural > 0) word.style.transform = "scaleX(" + (Number(word.dataset.width) * width / natural) + ")";
      });
    }
    // Keep the source heading in the selectable text when it already names the chapter.
    const first = text.querySelector("h1,h2,h3");
    const norm = (s) => s.replace(/\s+/g, " ").trim().toLowerCase();
    $("chapterTitle").hidden =
      !!first && norm(first.textContent) === norm(titles[chapter]);
    if ($("chapterTitle").hidden) {
      first.style.cssText =
        "font-size:clamp(31px,4.2vw,52px);font-weight:500;line-height:1.13;letter-spacing:-.043em;margin-top:0";
    }
    $("nextChapter").hidden = chapter >= ids.length - 1;
    $("end").hidden = $("nextChapter").hidden;
    buildToc();
    indexText();
    paint();
    updateNotes();
    function restore() {
      if (chapter !== data.index) return;
      if (data.search) showSearch(data.search);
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
      drawMarks();
      restoring = false;
    }
    // Await font metrics so position restoration survives the first font swap.
    requestAnimationFrame(() => {
      document.fonts.ready.then(restore);
    });
  }
  function command(name) {
    switch (name) {
      case "toc":
        showRail("toc", $("toc").hidden);
        break;
      case "margin":
        showRail("margin", $("margin").hidden);
        break;
      case "next":
        requestChapter(chapter + 1);
        break;
      case "previous":
        requestChapter(chapter - 1);
        break;
      case "bigger":
      case "smaller":
        post({action: "adjustsize", steps: name === "bigger" ? 1 : -1});
        break;
      case "annotate":
        if (selection || anchorSelection())
          begin(selection || anchorSelection(), null);
        break;
      case "highlight": {
        const n = selection || anchorSelection();
        if (n) {
          selection = n;
          submit(n, "");
        }
        break;
      }
    }
  }
  document.addEventListener("selectionchange", () => {
    const n = anchorSelection();
    if (!n) {
      selection = null;
      tools.hidden = true;
      return;
    }
    selection = n;
    const r = getSelection().getRangeAt(0).getBoundingClientRect();
    tools.hidden = false;
    tools.style.left =
      Math.max(5, Math.min(innerWidth - tools.offsetWidth - 5, r.left)) + "px";
    tools.style.top =
      (r.top < 40
        ? Math.min(innerHeight - 35, r.bottom + 6)
        : r.top - tools.offsetHeight - 5) + "px";
  });
  document.addEventListener("pointerdown", (e) => {
    if (tools.contains(e.target)) e.preventDefault();
  });
  document.addEventListener("click", (e) => {
    const cmd = e.target.closest("[data-command]");
    if (cmd && !text.contains(cmd)) {
      command(cmd.dataset.command);
      return;
    }
    const a = e.target.closest("a");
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
    const caret = document.caretRangeFromPoint(e.clientX, e.clientY);
    if (!caret) return;
    for (const [id, r] of locations)
      if (r.isPointInRange(caret.startContainer, caret.startOffset)) {
        showRail("margin", true);
        active = id;
        paint();
        updateNotes();
        $("notesList")
          .querySelector(".current")
          ?.scrollIntoView({ block: "nearest" });
        return;
      }
  });
  $("editor").addEventListener("submit", (e) => {
    e.preventDefault();
    submit(editing, $("thought").value);
  });
  $("remove").onclick = () => {
    if (!editing?.id || waiting) return;
    if ($("remove").textContent !== "Delete note?") {
      $("remove").textContent = "Delete note?";
      return;
    }
    waiting = true;
    post({ action: "remove", id: editing.id });
  };
  $("cancel").onclick = () => {
    closeEditor();
    reading.focus();
  };
  reading.addEventListener("scroll", () => {
    tools.hidden = true;
    clearTimeout(saveTimer);
    saveTimer = setTimeout(record, 120);
  });
  document.addEventListener("keydown", (e) => {
    if ((e.metaKey || e.ctrlKey) && ["=", "+", "-"].includes(e.key)) {
      e.preventDefault();
      command(e.key === "-" ? "smaller" : "bigger");
      return;
    }
    if (e.target.closest("textarea,input")) {
      if ((e.metaKey || e.ctrlKey) && e.key === "Enter") {
        e.preventDefault();
        $("editor").requestSubmit();
      }
      return;
    }
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    const key = e.key.toLowerCase(),
      action = {
        arrowleft: "previous",
        arrowright: "next",
        h: "highlight",
        n: "annotate",
        "[": "toc",
        "]": "margin",
      }[key];
    if (action) {
      e.preventDefault();
      command(action);
    }
    if (key === "escape") {
      tools.hidden = true;
      getSelection().removeAllRanges();
    }
  });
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
      drawMarks();
    };
    restore();
    const adjusted = reading.scrollTop;
    document.fonts.ready.then(() => {
      if (Math.abs(adjusted - reading.scrollTop) < 2) restore();
    });
  }
  function setTheme(theme) {
    if (document.documentElement.dataset.theme !== theme)
      reflow(() => { document.documentElement.dataset.theme = theme; });
  }
  function applySize(size) {
    fontSize = size;
    document.documentElement.style.setProperty("--type", size + "px");
    document.documentElement.style.setProperty("--page-scale", String(size / 21));
  }
  function setFontSize(size) {
    if (Number.isInteger(size) && size >= 15 && size <= 34 && size !== fontSize)
      reflow(() => applySize(size));
  }
  window.leafdesk = {
    setTheme, setFontSize,
    init(data) {
      document.documentElement.dataset.theme = data.theme || "serif";
      applySize(data.size || 21);
      ids = data.ids;
      titles = data.titles;
      notes = data.notes;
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
    command,
    saved(data) {
      waiting = false;
      notes = data.notes;
      active = data.id;
      selection = null;
      tools.hidden = true;
      getSelection().removeAllRanges();
      closeEditor();
      paint();
      updateNotes();
      status(data.id ? "Saved" : "Note deleted");
    },
    error(message) {
      waiting = false;
      status(message);
    },
    status,
  };
  post({ action: "ready" });
})();
