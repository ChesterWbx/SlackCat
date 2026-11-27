(function () {
  const api = window.__TAURI__ && window.__TAURI__.core;

  const shelf = document.getElementById("booksShelf");
  const reader = document.getElementById("booksReader");
  const titleEl = document.getElementById("booksTitle");
  const metaEl = document.getElementById("booksMeta");
  const statusEl = document.getElementById("booksStatus");
  const backBtn = document.getElementById("booksBack");
  const langEl = document.getElementById("booksLang");
  const pop = document.getElementById("wordPop");

  const libraryShelf = document.getElementById("libraryShelf");

  const store = {
    books: [],
    current: null,
    lang: "both",
    glossary: {},
    favorites: new Set(),
    popWord: null
  };

  function setStatus(el, message, isError) {
    if (!el) return;
    el.textContent = message || "";
    el.classList.toggle("is-error", Boolean(isError));
  }

  /* ---------- 书目列表 ---------- */

  async function loadBooks() {
    if (!api) {
      setStatus(statusEl, "当前不在 Tauri 环境中，无法读取图书", true);
      return [];
    }

    try {
      const list = await api.invoke("books_list");
      store.books = Array.isArray(list) ? list : [];
      renderShelf(shelf, store.books, "books");
      renderShelf(libraryShelf, store.books, "library");
      return store.books;
    } catch (error) {
      setStatus(statusEl, String(error), true);
      return [];
    }
  }

  function renderShelf(container, books, mode) {
    if (!container) return;
    container.replaceChildren();

    if (!books.length) {
      const empty = document.createElement("p");
      empty.className = "stat-empty";
      empty.textContent = "还没有图书，检查 data/books 目录下的 json 文件。";
      container.appendChild(empty);
      return;
    }

    for (const book of books) {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "shelf-item";

      const stage = document.createElement("span");
      stage.className = "shelf-stage";
      stage.textContent = book.stage || "—";

      const main = document.createElement("span");
      main.className = "shelf-main";

      const title = document.createElement("span");
      title.className = "shelf-title";
      title.textContent = book.titleZh ? `${book.titleZh} · ${book.title}` : book.title;

      const sub = document.createElement("span");
      sub.className = "shelf-sub";
      sub.textContent = `${book.chapters} 章 · ${book.wordCount} 词 · ${book.level || ""}`;

      main.append(title, sub);

      const meta = document.createElement("span");
      meta.className = "shelf-meta";
      meta.textContent = "开始阅读";

      button.append(stage, main, meta);
      button.addEventListener("click", () => openBook(book.id));
      container.appendChild(button);
    }

    if (mode === "library") {
      const hint = document.createElement("p");
      hint.className = "reader-note";
      hint.textContent = "点任意一本会在「故事」标签中打开阅读，两处书目一致。";
      container.appendChild(hint);
    }
  }

  /* ---------- 阅读 ---------- */

  async function openBook(id) {
    if (!api) return;

    const showTab = window.__slackcat && window.__slackcat.wordsTab;
    if (typeof showTab === "function") showTab("books");

    setStatus(statusEl, "正在加载…");

    try {
      const book = await api.invoke("book_load", { id });
      if (!book) {
        setStatus(statusEl, "没有找到这本书", true);
        return;
      }

      store.current = book;
      store.glossary = book.glossary || {};

      const favorites = await api.invoke("books_story_favorites");
      store.favorites = new Set(
        (Array.isArray(favorites) ? favorites : []).map((item) =>
          entryKey(book.id, item.word)
        )
      );

      setStatus(statusEl, "");
      renderReader();
    } catch (error) {
      setStatus(statusEl, String(error), true);
    }
  }

  function renderReader() {
    const book = store.current;
    if (!book) return;

    hidePop();
    shelf.hidden = true;
    reader.hidden = false;
    backBtn.hidden = false;
    langEl.hidden = false;

    titleEl.textContent = book.titleZh
      ? `${book.titleZh} · ${book.title}`
      : book.title;

    metaEl.textContent = `${book.stage} · ${book.level} · 共 ${book.wordCount} 词`;

    reader.replaceChildren();

    const head = document.createElement("div");
    head.className = "reader-head";

    const sub = document.createElement("span");
    sub.className = "reader-sub";
    sub.textContent = book.source || "";
    head.appendChild(sub);

    const note = document.createElement("p");
    note.className = "reader-note";
    note.textContent = `${book.adaptation || ""}${store.lang === "en" ? " · 纯英模式：点任意单词看释义，可收藏" : ""}`;
    head.appendChild(note);

    reader.appendChild(head);

    for (const chapter of book.chapters || []) {
      reader.appendChild(renderChapter(chapter));
    }
  }

  function renderChapter(chapter) {
    const wrap = document.createElement("section");
    wrap.className = "reader-chapter";

    const heading = document.createElement("h3");
    heading.className = "reader-chapter-title";
    heading.textContent = chapter.title || "";
    wrap.appendChild(heading);

    if (chapter.titleZh) {
      const sub = document.createElement("p");
      sub.className = "reader-chapter-sub";
      sub.textContent = chapter.titleZh;
      sub.hidden = store.lang === "en";
      wrap.appendChild(sub);
    }

    for (const paragraph of chapter.paragraphs || []) {
      const en = document.createElement("p");
      en.className = "reader-para";
      en.appendChild(buildTokens(paragraph.en || ""));

      const zh = document.createElement("p");
      zh.className = "reader-zh";
      zh.textContent = paragraph.zh || "";
      zh.hidden = store.lang === "en";

      wrap.append(en, zh);
    }

    return wrap;
  }

  /** 把英文段落切成可点击的词块，标点和空格保持原样。 */
  function buildTokens(text) {
    const fragment = document.createDocumentFragment();
    const pattern = /[A-Za-z][A-Za-z'’-]*/g;
    let last = 0;
    let match;

    while ((match = pattern.exec(text)) !== null) {
      if (match.index > last) {
        fragment.appendChild(document.createTextNode(text.slice(last, match.index)));
      }

      const raw = match[0];
      const word = normalize(raw);
      const span = document.createElement("span");
      span.className = "story-word";
      span.textContent = raw;
      span.dataset.word = word;

      if (store.current && store.favorites.has(entryKey(store.current.id, word))) {
        span.classList.add("is-saved");
      }

      span.addEventListener("click", (event) => {
        event.stopPropagation();
        showPop(span, word, raw);
      });

      fragment.appendChild(span);
      last = match.index + raw.length;
    }

    if (last < text.length) {
      fragment.appendChild(document.createTextNode(text.slice(last)));
    }

    return fragment;
  }

  function normalize(raw) {
    return raw
      .toLowerCase()
      .replace(/[’']s$/, "")
      .replace(/[’']$/, "");
  }

  function entryKey(bookId, word) {
    return `${bookId}::${word}`;
  }

  /* ---------- 释义浮层 ---------- */

  function showPop(anchor, word, raw) {
    const book = store.current;
    if (!book) return;

    const entry = lookup(word);
    store.popWord = { word, raw, sentence: sentenceOf(anchor) };

    pop.replaceChildren();
    pop.classList.toggle("is-below", false);

    const head = document.createElement("div");
    head.className = "pop-head";

    const name = document.createElement("span");
    name.className = "pop-word";
    name.textContent = raw;

    const phon = document.createElement("span");
    phon.className = "pop-phon";
    phon.textContent = entry ? entry.phonetic || "" : "";

    const star = document.createElement("button");
    star.type = "button";
    star.className = `pop-star${isFavorite(word) ? " is-on" : " star-off"}`;
    star.textContent = isFavorite(word) ? "★" : "☆";
    star.title = isFavorite(word) ? "取消收藏" : "收藏到收藏本";
    star.addEventListener("click", () => toggleFavorite(word, raw, entry, star));

    head.append(name, phon, star);
    pop.appendChild(head);

    if (entry) {
      const line = document.createElement("p");
      line.className = "pop-line";

      if (entry.pos) {
        const pos = document.createElement("span");
        pos.className = "pop-pos";
        pos.textContent = entry.pos;
        line.appendChild(pos);
      }

      line.appendChild(document.createTextNode(entry.meaning || ""));
      pop.appendChild(line);

      if (entry.explain) {
        const explain = document.createElement("p");
        explain.className = "pop-explain";
        explain.textContent = entry.explain;
        pop.appendChild(explain);
      }
    } else {
      const empty = document.createElement("p");
      empty.className = "pop-empty";
      empty.textContent = "这本故事的生词表里没有收录该词。";
      pop.appendChild(empty);
    }

    pop.hidden = false;
    positionPop(anchor);
  }

  function lookup(word) {
    const table = store.glossary || {};
    for (const candidate of candidates(word)) {
      if (table[candidate]) return table[candidate];
    }
    return null;
  }

  /** 生成可能的原形候选（只做规则变形，不做模糊前缀匹配）。 */
  function candidates(word) {
    const list = [word];
    const push = (value) => {
      if (value && value.length > 1 && !list.includes(value)) list.push(value);
    };

    if (word.endsWith("ies")) push(`${word.slice(0, -3)}y`);
    if (word.endsWith("es")) push(word.slice(0, -2));
    if (word.endsWith("s")) push(word.slice(0, -1));
    if (word.endsWith("ing")) {
      const stem = word.slice(0, -3);
      push(stem);
      push(`${stem}e`);
      if (stem.length > 2 && stem.at(-1) === stem.at(-2)) push(stem.slice(0, -1));
    }
    if (word.endsWith("ed")) {
      const stem = word.slice(0, -2);
      push(stem);
      push(`${stem}e`);
      if (stem.length > 2 && stem.at(-1) === stem.at(-2)) push(stem.slice(0, -1));
    }
    if (word.endsWith("d")) push(word.slice(0, -1));

    return list;
  }

  function isFavorite(word) {
    const book = store.current;
    return Boolean(book && store.favorites.has(entryKey(book.id, word)));
  }

  function toggleFavorite(word, raw, entry, star) {
    const book = store.current;
    if (!api || !book) return;

    const active = isFavorite(word);
    const payload = {
      book: book.id,
      word,
      pos: entry ? entry.pos || "" : "",
      phonetic: entry ? entry.phonetic || "" : "",
      meaning: entry ? entry.meaning || "" : "",
      sentence: (store.popWord && store.popWord.sentence) || raw
    };

    if (active) {
      api.invoke("books_story_unfavorite", { book: book.id, word }).catch(() => {});
      store.favorites.delete(entryKey(book.id, word));
    } else {
      api.invoke("books_story_favorite", payload).catch(() => {});
      store.favorites.add(entryKey(book.id, word));
    }

    star.classList.toggle("is-on", !active);
    star.title = active ? "收藏到收藏本" : "取消收藏";
    star.textContent = active ? "☆" : "★";

    for (const span of reader.querySelectorAll(`.story-word[data-word="${cssEscape(word)}"]`)) {
      span.classList.toggle("is-saved", !active);
    }
  }

  function cssEscape(value) {
    return String(value).replace(/["\\]/g, "\\$&");
  }

  function sentenceOf(anchor) {
    const paragraph = anchor.closest(".reader-para");
    if (!paragraph) return anchor.textContent || "";
    return (paragraph.textContent || "").slice(0, 240);
  }

  function positionPop(anchor) {
    const rect = anchor.getBoundingClientRect();
    pop.style.visibility = "hidden";
    pop.hidden = false;

    const margin = 8;
    const width = pop.offsetWidth;
    const height = pop.offsetHeight;

    let left = rect.left + rect.width / 2 - width / 2;
    left = Math.max(margin, Math.min(left, window.innerWidth - width - margin));

    let top = rect.top - height - 10;
    let below = false;

    if (top < margin) {
      top = rect.bottom + 10;
      below = true;
    }

    pop.style.left = `${Math.round(left)}px`;
    pop.style.top = `${Math.round(top)}px`;
    pop.style.setProperty(
      "--arrow-left",
      `${Math.max(10, Math.min(rect.left + rect.width / 2 - left - 4, width - 20))}px`
    );
    pop.classList.toggle("is-below", below);
    pop.style.visibility = "";
  }

  function hidePop() {
    pop.hidden = true;
    store.popWord = null;
  }

  /* ---------- 交互 ---------- */

  function setLang(lang) {
    store.lang = lang === "en" ? "en" : "both";

    for (const button of langEl.querySelectorAll("[data-lang]")) {
      button.classList.toggle("is-active", button.dataset.lang === store.lang);
    }

    if (store.current) renderReader();
  }

  function backToShelf() {
    hidePop();
    store.current = null;
    reader.hidden = true;
    reader.replaceChildren();
    shelf.hidden = false;
    backBtn.hidden = true;
    langEl.hidden = true;

    titleEl.textContent = "故事";
    metaEl.textContent = `${store.books.length} 本分级读物 · 按 Stage 排序`;
    setStatus(statusEl, "");
  }

  langEl.addEventListener("click", (event) => {
    const button = event.target.closest("[data-lang]");
    if (button) setLang(button.dataset.lang);
  });

  backBtn.addEventListener("click", backToShelf);

  document.addEventListener("click", (event) => {
    if (pop.hidden) return;
    if (pop.contains(event.target)) return;
    hidePop();
  });

  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape") hidePop();
  });

  window.addEventListener("resize", hidePop);
  document.addEventListener("scroll", hidePop, true);

  let pending = null;

  async function open() {
    if (!store.books.length && !pending) {
      pending = loadBooks().finally(() => {
        pending = null;
      });
      await pending;
      metaEl.textContent = `${store.books.length} 本分级读物 · 按 Stage 排序`;
    } else if (pending) {
      await pending;
    }
  }

  window.__slackcat = window.__slackcat || {};
  window.__slackcat.books = {
    open,
    openBook,
    backToShelf,
    reload: loadBooks
  };
})();