(() => {
  const key = "leafdesk.site.theme";
  function apply(theme) {
    document.documentElement.dataset.readerTheme = theme;
    for (const choice of document.querySelectorAll("[data-choose-theme]")) {
      choice.setAttribute("aria-pressed", String(choice.dataset.chooseTheme === theme));
    }
  }
  let theme = "datadeck";
  try { if (localStorage.getItem(key) === "serif") theme = "serif"; } catch {}
  apply(theme);
  function mount() {
    const nav = document.querySelector(".site-navbar-inner");
    if (!nav || nav.querySelector(".theme-switch")) return;
    const group = document.createElement("div");
    group.className = "theme-switch";
    group.setAttribute("role", "group");
    group.setAttribute("aria-label", "Website theme");
    for (const [value, label] of [["datadeck","DataDeck"], ["serif","Serif"]]) {
      const button = document.createElement("button");
      button.type = "button";
      button.dataset.chooseTheme = value;
      button.textContent = label;
      button.onclick = () => {
        theme = value;
        apply(theme);
        try { localStorage.setItem(key, theme); } catch {}
      };
      group.append(button);
    }
    nav.append(group);
    apply(theme);
  }
  mount();
  new MutationObserver(mount).observe(document.body, {childList:true,subtree:true});
})();
