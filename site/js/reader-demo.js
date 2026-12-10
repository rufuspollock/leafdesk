(() => {
  function mount() {
    const home = document.querySelector(".ld-home");
    if (!home || home.dataset.mounted) return;
    home.dataset.mounted = "true";
    const stage = home.querySelector(".ld-stage");
    const panel = home.querySelector(".ld-search-panel");
    const controls = [...home.querySelectorAll(".ld-controls button")];
    const query = home.querySelector("#ld-query");
    const results = home.querySelector("#ld-results");
    const caption = home.querySelector(".ld-caption");
    const prose = home.querySelector(".ld-prose");
    const paragraphs = prose.querySelectorAll("p");
    const notes = [
      { book: "A Commonplace Book", file: "Markdown", chapter: "The pencilled margin", first: paragraphs[0].textContent, quote: prose.querySelector("mark").textContent, last: paragraphs[1].textContent, note: home.querySelector(".ld-note p").textContent },
      { book: "A Small Garden", file: "EPUB", chapter: "First light", first: "At dawn the garden held its breath. Water shone on the tips of the leaves.", quote: "The soil gives little away until you kneel beside it.", last: "Later, I opened the gate. Beneath the café sign, a swallow turned.", note: "The view changes when the observer moves." }
    ];
    const captions = { read: "An open book, with room to read.", margin: "A note stays beside the words that prompted it.", find: "Search the two sample books and open a matching passage." };

    function show(view) {
      stage.dataset.view = view;
      for (const button of controls) button.setAttribute("aria-pressed", String(button.dataset.view === view));
      panel.hidden = view !== "find";
      caption.textContent = captions[view];
    }

    function openExample(note) {
      home.querySelector(".ld-imprint span").textContent = note.book;
      prose.querySelector("h3").textContent = note.chapter;
      paragraphs[0].textContent = note.first;
      prose.querySelector("mark").textContent = note.quote;
      paragraphs[1].textContent = note.last;
      home.querySelector(".ld-note p").textContent = note.note;
      show("margin");
      controls[1].focus({ preventScroll: true });
    }

    function search() {
      const term = query.value.trim().toLocaleLowerCase();
      results.replaceChildren();
      for (const note of notes) {
        const match = [note.quote, note.first, note.last, note.chapter, note.book].find(s => s.toLocaleLowerCase().includes(term));
        if (!match) continue;
        const row = document.createElement("button");
        row.type = "button";
        const label = document.createElement("small");
        label.textContent = note.file + " · " + note.book;
        row.append(label, document.createTextNode(match));
        row.addEventListener("click", () => openExample(note));
        results.append(row);
      }
      if (!results.childElementCount) {
        const empty = document.createElement("p");
        empty.textContent = "No matching passage. Try “margin” or “garden”.";
        results.append(empty);
      }
    }

    for (const button of controls) {
      button.addEventListener("click", () => {
        show(button.dataset.view);
        if (button.dataset.view === "find") {
          query.focus({ preventScroll: true });
          query.select();
        }
      });
    }
    query.addEventListener("input", search);
    query.addEventListener("keydown", event => {
      if (event.key === "Enter") results.querySelector("button")?.click();
    });
    search();

    // On wide screens the pinned demonstration follows the section being read.
    // On small screens its three controls stay independent of the scrolling copy.
    const sections = [...home.querySelectorAll("[data-scene]")];
    let last = "", frame = 0;
    function followReading() {
      frame = 0;
      if (!window.matchMedia("(min-width: 980px)").matches) return;
      const line = window.innerHeight * .48;
      const section = sections.find(s => s.getBoundingClientRect().bottom > line) || sections[sections.length - 1];
      if (section.dataset.scene !== last) {
        last = section.dataset.scene;
        show(last);
      }
    }
    function onScroll() {
      if (!frame) frame = requestAnimationFrame(followReading);
    }
    window.addEventListener("scroll", onScroll, { passive: true });
    window.addEventListener("resize", onScroll);
    followReading();
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", mount, { once: true });
  else mount();
})();
