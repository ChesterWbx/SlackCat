(function () {
  const root = document.documentElement;

  const FONT_NAMES = {
    yahei: "微软雅黑",
    dengxian: "等线",
    sourcehan: "思源黑体",
    heiti: "黑体",
    songti: "宋体"
  };

  const DEFAULT_THEME = "white";
  const DEFAULT_FONT = "yahei";

  const themeButtons = Array.from(document.querySelectorAll(".theme-swatch"));
  const fontButtons = Array.from(document.querySelectorAll(".font-apply"));
  const fontCurrent = document.getElementById("fontCurrent");

  function currentTheme() {
    return root.getAttribute("data-theme") || DEFAULT_THEME;
  }

  function currentFont() {
    return root.getAttribute("data-font") || DEFAULT_FONT;
  }

  function render() {
    for (const button of themeButtons) {
      button.classList.toggle("is-active", button.dataset.theme === currentTheme());
    }

    for (const button of fontButtons) {
      const active = button.dataset.font === currentFont();
      button.classList.toggle("is-active", active);
      button.textContent = active ? "当前使用" : "使用这款";
    }

    if (fontCurrent) {
      fontCurrent.textContent = FONT_NAMES[currentFont()] || FONT_NAMES[DEFAULT_FONT];
    }
  }

  function setTheme(name) {
    root.setAttribute("data-theme", name);
    try {
      localStorage.setItem("slackcat.theme", name);
    } catch (error) {
      // 忽略
    }
    render();
  }

  function setFont(name) {
    if (name === DEFAULT_FONT) root.removeAttribute("data-font");
    else root.setAttribute("data-font", name);

    try {
      localStorage.setItem("slackcat.font", name);
    } catch (error) {
      // 忽略
    }
    render();
  }

  for (const button of themeButtons) {
    button.addEventListener("click", () => setTheme(button.dataset.theme));
  }

  for (const button of fontButtons) {
    button.addEventListener("click", () => setFont(button.dataset.font));
  }

  const fontPreview = document.getElementById("fontPreview");
  if (fontPreview) {
    fontPreview.addEventListener("click", () => {
      if (window.__nav) window.__nav.show("fonts");
    });
  }

  const fontBack = document.getElementById("fontBack");
  if (fontBack) {
    fontBack.addEventListener("click", () => {
      if (window.__nav) window.__nav.show("settings");
    });
  }

  render();
})();
