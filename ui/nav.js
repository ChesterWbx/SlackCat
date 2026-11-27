(function () {
  const api = window.__TAURI__;

  const nav = document.getElementById("nav");
  const pages = {
    story: document.getElementById("page-story"),
    words: document.getElementById("page-words"),
    zhihu: document.getElementById("page-zhihu"),
    settings: document.getElementById("page-settings"),
    situation: document.getElementById("page-situation"),
    fonts: document.getElementById("page-fonts")
  };
  const buttons = Array.from(nav.querySelectorAll("[data-page]"));

  let current = "story";

  function show(page) {
    const target = pages[page];
    if (!target) return;

    const previous = current;
    current = page;

    for (const key of Object.keys(pages)) {
      pages[key].hidden = key !== page;
    }

    const activePage =
      page === "fonts" ? "settings" : page === "situation" ? "story" : page;
    for (const button of buttons) {
      button.classList.toggle("is-active", button.dataset.page === activePage);
    }

    if (previous !== page) {
      window.dispatchEvent(new CustomEvent("pagechange", { detail: { page, previous } }));
    }

    const hook = window.__slackcat && window.__slackcat[page];
    if (typeof hook === "function") hook();
  }

  nav.addEventListener("click", (event) => {
    const button = event.target.closest("[data-page]");
    if (button) show(button.dataset.page);
  });

  const win = api && api.window ? api.window.getCurrentWindow() : null;
  const minimizeBtn = document.getElementById("winMinimize");
  const closeBtn = document.getElementById("winClose");

  minimizeBtn.addEventListener("click", () => {
    if (win) win.minimize().catch(() => {});
  });

  closeBtn.addEventListener("click", () => {
    if (win) win.close().catch(() => {});
  });

  window.__nav = {
    show,
    get current() {
      return current;
    }
  };
})();
