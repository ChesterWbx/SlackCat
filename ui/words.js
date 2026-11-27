(function () {
  const api = window.__TAURI__ && window.__TAURI__.core;

  const tabsEl = document.getElementById("wordsTabs");
  const panes = {
    today: document.getElementById("pane-today"),
    reading: document.getElementById("pane-reading"),
    books: document.getElementById("pane-books"),
    library: document.getElementById("pane-library"),
    stats: document.getElementById("pane-stats"),
    favorites: document.getElementById("pane-favorites")
  };

  const todayDate = document.getElementById("todayDate");
  const todayProgress = document.getElementById("todayProgress");
  const todayStatus = document.getElementById("todayStatus");
  const todayList = document.getElementById("todayList");
  const todayFlashBtn = document.getElementById("todayFlashBtn");

  const todayFlash = document.getElementById("todayFlash");
  const flashProgress = document.getElementById("flashProgress");
  const flashCard = document.getElementById("flashCard");
  const flashWord = document.getElementById("flashWord");
  const flashPhonetic = document.getElementById("flashPhonetic");
  const flashBack = document.getElementById("flashBack");
  const flashActions = document.getElementById("flashActions");
  const flashUnknownBtn = document.getElementById("flashUnknown");
  const flashFuzzyBtn = document.getElementById("flashFuzzy");
  const flashKnownBtn = document.getElementById("flashKnown");
  const flashDone = document.getElementById("flashDone");
  const flashDoneTitle = document.getElementById("flashDoneTitle");
  const flashDoneSub = document.getElementById("flashDoneSub");
  const flashKnownCount = document.getElementById("flashKnownCount");
  const flashFuzzyCount = document.getElementById("flashFuzzyCount");
  const flashUnknownCount = document.getElementById("flashUnknownCount");
  const flashAgain = document.getElementById("flashAgain");
  const flashExit = document.getElementById("flashExit");
  const flashClose = document.getElementById("flashClose");
  const flashStage = document.getElementById("flashStage");
  const flashPrev = document.getElementById("flashPrev");
  const flashNext = document.getElementById("flashNext");
  const flashTip = document.getElementById("flashTip");
  const flashStar = document.getElementById("flashStar");
  const flashQuiz = document.getElementById("flashQuiz");

  const todayQuizBtn = document.getElementById("todayQuizBtn");
  const todayHead = document.getElementById("todayHead");
  const todayQuiz = document.getElementById("todayQuiz");
  const quizProgress = document.getElementById("quizProgress");
  const quizWord = document.getElementById("quizWord");
  const quizPhonetic = document.getElementById("quizPhonetic");
  const quizOptions = document.getElementById("quizOptions");
  const quizStatus = document.getElementById("quizStatus");
  const quizDone = document.getElementById("quizDone");
  const quizResult = document.getElementById("quizResult");
  const quizExit = document.getElementById("quizExit");
  const quizRestart = document.getElementById("quizRestart");
  const quizFinish = document.getElementById("quizFinish");

  const templateBtn = document.getElementById("templateBtn");
  const importBtn = document.getElementById("importBtn");
  const createBookBtn = document.getElementById("createBookBtn");
  const dailyBookSelect = document.getElementById("dailyBookSelect");
  const bookCreate = document.getElementById("bookCreate");
  const bookTitleInput = document.getElementById("bookTitleInput");
  const bookCreateConfirm = document.getElementById("bookCreateConfirm");
  const bookCreateCancel = document.getElementById("bookCreateCancel");
  const fileInput = document.getElementById("wordFile");
  const importPanel = document.getElementById("importPanel");
  const importInfo = document.getElementById("importInfo");
  const importStatus = document.getElementById("importStatus");
  const replaceEl = document.getElementById("wordReplace");
  const importConfirm = document.getElementById("importConfirm");
  const importCancel = document.getElementById("importCancel");
  const templatePanel = document.getElementById("templatePanel");
  const templateText = document.getElementById("templateText");
  const templateStatus = document.getElementById("templateStatus");
  const templateSave = document.getElementById("templateSave");
  const templateCopy = document.getElementById("templateCopy");
  const templateClose = document.getElementById("templateClose");
  const libraryStatus = document.getElementById("libraryStatus");
  const bookList = document.getElementById("bookList");
  const chapterWords = document.getElementById("chapterWords");

  const statDays = document.getElementById("statDays");
  const statMastered = document.getElementById("statMastered");
  const statHours = document.getElementById("statHours");
  const statDaysCard = document.getElementById("statDaysCard");
  const calendarView = document.getElementById("calendarView");
  const calMonth = document.getElementById("calMonth");
  const calGrid = document.getElementById("calGrid");
  const calPrev = document.getElementById("calPrev");
  const calNext = document.getElementById("calNext");
  const calSummary = document.getElementById("calSummary");
  const calDetail = document.getElementById("calDetail");
  const calDetailWords = document.getElementById("calDetailWords");
  const calDetailTime = document.getElementById("calDetailTime");
  const calDetailDate = document.getElementById("calDetailDate");
  const statBooks = document.getElementById("statBooks");
  const statBooksList = document.getElementById("statBooksList");
  const statDailyList = document.getElementById("statDailyList");

  const favoritesStatus = document.getElementById("favoritesStatus");
  const favoritesList = document.getElementById("favoritesList");

  const statsTitle = document.getElementById("statsTitle");
  const statsMeta = document.getElementById("statsMeta");
  const statsOverview = document.getElementById("statsOverview");
  const masteredView = document.getElementById("masteredView");
  const masteredBack = document.getElementById("masteredBack");
  const masteredList = document.getElementById("masteredList");
  const masteredStatus = document.getElementById("masteredStatus");
  const statMasteredCard = document.getElementById("statMasteredCard");

  const librarySwitch = document.getElementById("librarySwitch");
  const libraryWordsView = document.getElementById("libraryWordsView");
  const libraryBooksView = document.getElementById("libraryBooksView");
  const libraryMeta = document.getElementById("libraryMeta");

  const STATUS_LABELS = { known: "认识", fuzzy: "模糊", unknown: "不认识" };

  let library = [];
  let config = { dailyBook: null };
  let activeTab = "today";
  let libraryView = "words";
  let todayItems = [];
  let todayReviewed = new Set();
  let currentChapter = null;
  let previewText = "";
  let previewName = "";

  let flashItems = [];
  let flashIndex = 0;
  let flashActive = false;
  let flashFinished = false;
  let flashGraded = new Map();
  let flashFlipped = new Set();

  let quizQuestions = [];
  let quizIndex = 0;
  let quizActive = false;
  let quizRight = 0;
  let quizWrong = 0;
  let quizAnswered = false;

  let calCursor = new Date();

  function setStatus(element, message, isError) {
    element.textContent = message || "";
    element.classList.toggle("is-error", Boolean(isError));
  }

  function dateKey() {
    const date = new Date();
    const pad = (value) => String(value).padStart(2, "0");
    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
  }

  function formatDate(key) {
    const parts = key.split("-").map(Number);
    if (parts.length !== 3) return key;

    const date = new Date(parts[0], parts[1] - 1, parts[2]);
    const week = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"][date.getDay()];
    return `${parts[1]}月${parts[2]}日 · ${week}`;
  }

  function switchTab(name) {
    if (!panes[name]) return;
    activeTab = name;

    for (const [key, pane] of Object.entries(panes)) {
      pane.hidden = key !== name;
    }

    // 阅读页自己滚动，避免出现外层+内层两条滚动条
    const body = tabsEl.closest(".words-body");
    if (body) body.classList.toggle("is-reading", name === "reading");

    for (const button of tabsEl.querySelectorAll("[data-word-tab]")) {
      button.classList.toggle("is-active", button.dataset.wordTab === name);
    }

    if (name === "today") loadToday();
    else if (name === "reading") openReading();
    else if (name === "books") openBooks();
    else if (name === "library") loadLibrary();
    else if (name === "stats") loadStats();
    else if (name === "favorites") loadFavorites();
  }

  async function openWords() {
    await loadLibrary();
    await switchTab(activeTab);
    // 首次直接进入单词页时没有 pagechange，这里补一次开启计时。
    studyEnterWordsPage();
  }

  function openBooks() {
    const books = window.__slackcat && window.__slackcat.books;
    if (books && typeof books.open === "function") books.open();
  }

  function switchLibraryView(view) {
    libraryView = view === "books" ? "books" : "words";

    libraryWordsView.hidden = libraryView !== "words";
    libraryBooksView.hidden = libraryView !== "books";
    libraryMeta.textContent =
      libraryView === "words"
        ? "词书导入与牛津书虫图书都在这里"
        : "牛津书虫分级读物 · 公版经典简化改写";

    for (const button of librarySwitch.querySelectorAll("[data-lib]")) {
      button.classList.toggle("is-active", button.dataset.lib === libraryView);
    }

    if (libraryView === "books") openBooks();
  }

  async function loadLibrary() {
    if (!api) {
      setStatus(libraryStatus, "当前不在 Tauri 环境中，无法读取词书", true);
      return;
    }

    try {
      const [books, conf] = await Promise.all([
        api.invoke("words_library"),
        api.invoke("words_config")
      ]);

      library = Array.isArray(books) ? books : [];
      config = conf || { dailyBook: null };
      renderLibrary();
      renderDailySelect();
    } catch (error) {
      setStatus(libraryStatus, String(error), true);
    }
  }

  function renderLibrary() {
    bookList.replaceChildren();

    if (!library.length) {
      const empty = document.createElement("p");
      empty.className = "stat-empty";
      empty.textContent = "还没有词书，点右上角「导入章节」开始。";
      bookList.appendChild(empty);
      return;
    }

    for (const book of library) {
      const row = document.createElement("div");
      row.className = "book-row";

      const total = book.chapters.reduce((sum, chapter) => sum + chapter.total, 0);
      const known = book.chapters.reduce((sum, chapter) => sum + chapter.known, 0);

      const head = document.createElement("div");
      head.className = "book-head";

      const title = document.createElement("span");
      title.className = "book-title";
      title.textContent = book.title;

      const progress = document.createElement("span");
      progress.className = "book-progress";
      progress.textContent = `${known}/${total} 已掌握`;

      head.append(title, progress);
      row.appendChild(head);

      for (const chapter of book.chapters) {
        const chapterRow = document.createElement("div");
        chapterRow.className = "chapter-row";

        const button = document.createElement("button");
        button.type = "button";
        button.className = "chapter-btn";
        button.textContent = chapter.title;
        button.addEventListener("click", () => openChapter(book, chapter));

        const meta = document.createElement("span");
        meta.className = "chapter-meta";
        meta.textContent = `${chapter.known}/${chapter.total}`;

        chapterRow.append(button, meta);
        row.appendChild(chapterRow);
      }

      bookList.appendChild(row);
    }
  }

  function renderDailySelect() {
    dailyBookSelect.replaceChildren();

    const mixed = document.createElement("option");
    mixed.value = "";
    mixed.textContent = "全部词书混合";
    dailyBookSelect.appendChild(mixed);

    for (const book of library) {
      const option = document.createElement("option");
      option.value = String(book.id);
      option.textContent = book.title;
      if (config.dailyBook === book.id) option.selected = true;
      dailyBookSelect.appendChild(option);
    }
  }

  async function openChapter(book, chapter) {
    currentChapter = { id: chapter.id, title: chapter.title, book: book.title };

    chapterWords.hidden = false;
    chapterWords.replaceChildren();

    const heading = document.createElement("h3");
    heading.className = "chapter-words-title";
    heading.textContent = `${book.title} / ${chapter.title}`;
    chapterWords.appendChild(heading);

    const list = document.createElement("div");
    list.className = "word-list";
    chapterWords.appendChild(list);

    const items = await api.invoke("words_list", {
      chapterId: chapter.id,
      bookId: null,
      query: null,
      onlyUnknown: false
    });

    renderWordRows(list, Array.isArray(items) ? items : [], { favorite: true });
  }

  async function loadToday() {
    if (!api) return;

    todayDate.textContent = formatDate(dateKey());

    // 翻卡或测验进行中：只刷新进度，不重建界面，保持上次看到的位置。
    if ((flashActive && !flashFinished) || quizActive) {
      updateFlashProgressLine();
      return;
    }

    try {
      const data = await api.invoke("words_today", { date: dateKey() });
      todayItems = data && Array.isArray(data.items) ? data.items : [];
      todayReviewed = new Set(data && Array.isArray(data.reviewed) ? data.reviewed : []);
      renderToday();
    } catch (error) {
      setStatus(todayStatus, String(error), true);
    }
  }

  function renderToday() {
    todayList.replaceChildren();

    if (!todayItems.length) {
      setStatus(todayStatus, "今天没有待学的新词，去「我的词书」导入一章吧");
      todayProgress.textContent = "";
      todayFlashBtn.disabled = true;
      return;
    }

    todayFlashBtn.disabled = false;
    setStatus(todayStatus, "");
    updateTodayProgress();
    renderWordRows(todayList, todayItems, { mark: true, favorite: true, previewExample: true });

    // 测验进行中：保持测验界面，不要被列表盖住。
    if (quizActive) {
      todayHead.hidden = true;
      todayStatus.hidden = true;
      todayList.hidden = true;
      todayFlashBtn.hidden = true;
      todayQuizBtn.style.display = "none";
      todayQuiz.hidden = false;
    }
  }

  function updateTodayProgress() {
    const done = todayItems.filter((item) => todayReviewed.has(item.id)).length;
    todayProgress.textContent = `已学 ${done} / ${todayItems.length}`;
  }

  // 翻卡进行中切回来时，只刷新顶部进度文字，不动卡片。
  function updateFlashProgressLine() {
    if (quizActive) {
      todayHead.hidden = true;
      todayStatus.hidden = true;
      todayList.hidden = true;
      todayFlashBtn.hidden = true;
      todayQuizBtn.style.display = "none";
      todayFlash.hidden = true;
      todayQuiz.hidden = false;
      return;
    }

    // 已翻完：恢复到「本轮结果」界面，不要退回列表。
    if (flashFinished) {
      todayHead.hidden = false;
      todayStatus.hidden = false;
      todayList.hidden = true;
      todayFlashBtn.hidden = true;
      todayQuizBtn.style.display = "none";
      todayFlash.hidden = false;
      flashStage.hidden = true;
      flashActions.hidden = true;
      flashBack.hidden = true;
      flashStar.hidden = true;
      flashDone.hidden = false;
      return;
    }

    if (!flashActive) return;

    const done = todayItems.filter((item) => todayReviewed.has(item.id)).length;
    todayProgress.textContent = `已学 ${done} / ${todayItems.length}`;
    todayHead.hidden = false;
    todayStatus.hidden = false;
    todayList.hidden = true;
    todayFlashBtn.hidden = true;
    todayQuizBtn.style.display = "none";
    todayFlash.hidden = false;
    flashStage.hidden = false;
    flashActions.hidden = false;
    showCard();
  }

  function renderWordRows(container, items, options) {
    for (const item of items) {
      container.appendChild(buildWordRow(item, options));
    }
  }

  function buildWordRow(item, options) {
    const details = document.createElement("details");
    details.className = "word-item";

    const summary = document.createElement("summary");

    const name = document.createElement("span");
    name.className = "word-name";
    name.textContent = item.word;

    const phonetic = document.createElement("span");
    phonetic.className = "word-phon";
    phonetic.textContent = item.phoneticUk || item.phoneticUs || "";

    const brief = document.createElement("span");
    brief.className = "word-brief";
    brief.textContent = briefMeanings(item.meanings);

    summary.append(name, phonetic, brief);

    if (item.status) {
      summary.appendChild(statusChip(item.status));
    }

    if (options.favorite) {
      const star = document.createElement("button");
      star.type = "button";
      star.className = `favorite-btn${item.favorite ? " is-on" : ""}`;
      star.textContent = item.favorite ? "★" : "☆";
      star.title = item.favorite ? "取消收藏" : "收藏";
      star.addEventListener("click", (event) => {
        event.preventDefault();
        event.stopPropagation();
        toggleFavorite(item);
      });
      summary.appendChild(star);
    }

    details.appendChild(summary);

    const detail = document.createElement("div");
    detail.className = "word-detail";

    if (!options.hideBook) {
      const origin = document.createElement("p");
      origin.className = "word-example-zh";
      origin.textContent = `${item.bookTitle} / ${item.chapterTitle}`;
      detail.appendChild(origin);
    }

    renderMeanings(detail, item.meanings);

    if (!options.previewExample) {
      renderExamples(detail, item.examples);
    }

    if (options.mark) {
      const actions = document.createElement("div");
      actions.className = "word-actions";

      for (const status of ["known", "fuzzy", "unknown"]) {
        const button = document.createElement("button");
        button.type = "button";
        button.className = "plain-btn";
        button.textContent = STATUS_LABELS[status];
        if (item.status === status) button.classList.add("is-on");
        button.addEventListener("click", () => {
          recordMark(item, status);
          refreshCurrentTab();
        });
        actions.appendChild(button);
      }

      detail.appendChild(actions);
    }

    details.appendChild(detail);

    // 今日单词：例句常显，不折叠，方便边看边记。
    if (options.previewExample) {
      const example = Array.isArray(item.examples) ? item.examples[0] : null;
      if (example && example.en) {
        const line = document.createElement("p");
        line.className = "word-inline-example";
        line.textContent = example.en;
        details.appendChild(line);
      }
    }
    return details;
  }

  function statusChip(status) {
    const chip = document.createElement("span");
    chip.className = "word-status";
    chip.dataset.status = status;
    chip.textContent = STATUS_LABELS[status] || "";
    return chip;
  }

  function briefMeanings(meanings) {
    if (!Array.isArray(meanings)) return "";

    return meanings
      .map((entry) => {
        const pos = entry && entry.pos ? `${entry.pos} ` : "";
        const meaning = entry && entry.meaning ? entry.meaning : "";
        return `${pos}${meaning}`.trim();
      })
      .filter(Boolean)
      .join("；");
  }

  function renderMeanings(container, meanings) {
    if (!Array.isArray(meanings) || !meanings.length) return;

    for (const entry of meanings) {
      const line = document.createElement("p");

      if (entry.pos) {
        const pos = document.createElement("span");
        pos.className = "word-pos";
        pos.textContent = entry.pos;
        line.append(pos, document.createTextNode(" "));
      }

      line.append(document.createTextNode(entry.meaning || ""));
      container.appendChild(line);
    }
  }

  function renderExamples(container, examples) {
    if (!Array.isArray(examples)) return;

    for (const example of examples) {
      if (example.en) {
        const en = document.createElement("p");
        en.className = "word-example-en";
        en.textContent = example.en;
        container.appendChild(en);
      }

      if (example.zh) {
        const zh = document.createElement("p");
        zh.className = "word-example-zh";
        zh.textContent = example.zh;
        container.appendChild(zh);
      }
    }
  }

  function recordMark(item, status) {
    item.status = status;
    todayReviewed.add(item.id);

    if (api) {
      api.invoke("words_mark", {
        wordId: item.id,
        status,
        favorite: null,
        date: dateKey()
      }).catch(() => {});
    }
  }

  function toggleFavorite(item) {
    item.favorite = !item.favorite;

    if (api) {
      api.invoke("words_mark", {
        wordId: item.id,
        status: null,
        favorite: item.favorite,
        date: dateKey()
      }).catch(() => {});
    }

    refreshCurrentTab();
  }

  function refreshCurrentTab() {
    // 翻卡进行中不重建今日列表，否则会打断当前卡片。
    if (flashActive && !flashFinished) return;

    if (activeTab === "today") {
      renderToday();
    } else if (activeTab === "favorites") {
      loadFavorites();
    } else if (activeTab === "library" && currentChapter) {
      const book = library.find((entry) =>
        entry.chapters.some((chapter) => chapter.id === currentChapter.id)
      );
      const chapter = book && book.chapters.find((entry) => entry.id === currentChapter.id);
      if (book && chapter) openChapter(book, chapter);
    }
  }

  async function loadFavorites() {
    if (!api) return;

    favoritesList.replaceChildren();

    let items = [];

    try {
      const result = await api.invoke("favorites_all");
      items = Array.isArray(result) ? result : [];
    } catch (error) {
      setStatus(favoritesStatus, String(error), true);
      return;
    }

    if (!items.length) {
      setStatus(favoritesStatus, "还没有收藏，点单词或故事里的星标试试");
      return;
    }

    setStatus(favoritesStatus, `共 ${items.length} 条`);
    renderFavoriteRows(items);
  }

  // 收藏本不区分来源：词书单词和故事生词放在同一个列表里。
  function renderFavoriteRows(items) {
    for (const item of items) {
      const row = document.createElement("details");
      row.className = "word-item";

      const summary = document.createElement("summary");

      const name = document.createElement("span");
      name.className = "word-name";
      name.textContent = item.word;

      const phonetic = document.createElement("span");
      phonetic.className = "word-phon";
      phonetic.textContent = item.phonetic || "";

      const brief = document.createElement("span");
      brief.className = "word-brief";
      brief.textContent = `${item.pos ? `${item.pos} ` : ""}${item.meaning || ""}`;

      const star = document.createElement("button");
      star.type = "button";
      star.className = "favorite-btn is-on";
      star.textContent = "★";
      star.title = "取消收藏";
      star.addEventListener("click", async (event) => {
        event.preventDefault();
        event.stopPropagation();

        try {
          await api.invoke("favorites_remove", { word: item.word });
          row.remove();

          const left = favoritesList.children.length;
          if (!left) {
            setStatus(favoritesStatus, "还没有收藏，点单词或故事里的星标试试");
          } else {
            setStatus(favoritesStatus, `共 ${left} 条`);
          }
        } catch (error) {
          setStatus(favoritesStatus, String(error), true);
        }
      });

      summary.append(name, phonetic, brief, star);

      const detail = document.createElement("div");
      detail.className = "word-detail";

      if (item.origin) {
        const origin = document.createElement("p");
        origin.className = "word-example-zh";
        origin.textContent = `来自：${item.origin}`;
        detail.appendChild(origin);
      }

      if (item.sentence) {
        const sentence = document.createElement("p");
        sentence.className = "word-example-en";
        sentence.textContent = item.sentence;
        detail.appendChild(sentence);
      }

      row.append(summary, detail);
      favoritesList.appendChild(row);
    }
  }

  async function loadStats() {
    if (!api) return;

    showStatsOverview();

    try {
      const data = await api.invoke("words_stats");

      statDays.textContent = String(data.days || 0);
      statMastered.textContent = String(data.mastered || 0);
      statBooks.textContent = String(data.booksStudied || 0);
      statHours.textContent = ((Number(data.studySeconds) || 0) / 3600).toFixed(1);

      statBooksList.replaceChildren();
      if (!data.books || !data.books.length) {
        statBooksList.appendChild(emptyLine("还没有词书数据"));
      } else {
        for (const book of data.books) {
          const row = document.createElement("div");
          row.className = "stat-book";

          const name = document.createElement("span");
          name.className = "stat-book-name";
          name.textContent = book.title;

          const bar = document.createElement("span");
          bar.className = "stat-bar";
          const fill = document.createElement("span");
          fill.style.width = `${book.percent}%`;
          bar.appendChild(fill);

          const num = document.createElement("span");
          num.className = "stat-book-num";
          num.textContent = `${book.known}/${book.total} · ${book.percent}%`;

          row.append(name, bar, num);
          statBooksList.appendChild(row);
        }
      }

      statDailyList.replaceChildren();
      if (!data.daily || !data.daily.length) {
        statDailyList.appendChild(emptyLine("还没有掌握记录"));
      } else {
        for (const day of data.daily) {
          const row = document.createElement("div");
          row.className = "stat-day";

          const date = document.createElement("span");
          date.textContent = day.date;

          const count = document.createElement("span");
          count.textContent = `掌握 ${day.mastered} 个`;

          row.append(date, count);
          statDailyList.appendChild(row);
        }
      }
    } catch (error) {
      statBooksList.replaceChildren(emptyLine(String(error)));
    }
  }

  function emptyLine(message) {
    const node = document.createElement("p");
    node.className = "stat-empty";
    node.textContent = message;
    return node;
  }

  function showStatsOverview() {
    statsOverview.hidden = false;
    calendarView.hidden = true;
    masteredView.hidden = true;
    masteredBack.hidden = true;
    statsTitle.textContent = "学习记录";
    statsMeta.textContent = "首次见面即认识，或不同日期累计 5 次认识，才算掌握";
    setStatus(masteredStatus, "");
  }

  /* ---------- 学习日历 ---------- */

  function pad2(value) {
    return String(value).padStart(2, "0");
  }

  function monthKey(date) {
    return `${date.getFullYear()}-${pad2(date.getMonth() + 1)}`;
  }

  async function openCalendar() {
    statsOverview.hidden = true;
    calendarView.hidden = false;
    masteredView.hidden = true;
    masteredBack.hidden = false;
    statsTitle.textContent = "学习日历";
    statsMeta.textContent = "每个日期下方是该日学过的单词数";

    const now = new Date();
    calCursor = new Date(now.getFullYear(), now.getMonth(), 1);
    await renderCalendar();
  }

  async function renderCalendar() {
    const year = calCursor.getFullYear();
    const month = calCursor.getMonth();

    calMonth.textContent = `${year} 年 ${month + 1} 月`;
    calDetail.hidden = true;

    const first = new Date(year, month, 1);
    const daysInMonth = new Date(year, month + 1, 0).getDate();

    // 日历从周一开始，JS 的 getDay() 周日为 0。
    const leading = (first.getDay() + 6) % 7;

    const from = `${year}-${pad2(month + 1)}-01`;
    const to = `${year}-${pad2(month + 1)}-${pad2(daysInMonth)}`;

    let days = new Map();
    if (api) {
      try {
        const rows = await api.invoke("words_daily_counts", { from, to });
        if (Array.isArray(rows)) {
          days = new Map(rows.map((row) => [row.date, row]));
        }
      } catch (error) {
        calSummary.textContent = String(error);
      }
    }

    calGrid.replaceChildren();

    for (let i = 0; i < leading; i += 1) {
      const blank = document.createElement("div");
      blank.className = "cal-cell is-blank";
      calGrid.appendChild(blank);
    }

    const todayKey = dateKey();
    let monthTotal = 0;
    let activeDays = 0;

    for (let day = 1; day <= daysInMonth; day += 1) {
      const key = `${year}-${pad2(month + 1)}-${pad2(day)}`;
      const record = days.get(key);
      const count = record ? Number(record.count) || 0 : 0;
      const seconds = record ? Number(record.seconds) || 0 : 0;
      const active = count > 0 || seconds > 0;

      const cell = document.createElement("button");
      cell.type = "button";
      cell.className = "cal-cell is-day";
      cell.title = active ? "点击查看当天学习详情" : "";
      if (key === todayKey) cell.classList.add("is-today");

      const num = document.createElement("span");
      num.className = "cal-day";
      num.textContent = String(day);

      const dot = document.createElement("span");
      dot.className = `cal-dot${active ? " is-active" : ""}`;

      cell.append(num, dot);
      cell.addEventListener("click", () => selectCalendarDay(cell, key, count, seconds));
      calGrid.appendChild(cell);

      monthTotal += count;
      if (active) activeDays += 1;
    }

    calSummary.textContent = activeDays
      ? `本月学习 ${activeDays} 天，共 ${monthTotal} 个单词`
      : "本月还没有学习记录";
  }

  function formatStudyTime(seconds) {
    if (!seconds) return "0 分";
    if (seconds < 60) return `${seconds} 秒`;
    const minutes = Math.round(seconds / 60);
    if (minutes < 60) return `${minutes} 分`;
    const hours = Math.floor(minutes / 60);
    const rest = minutes % 60;
    return rest ? `${hours} 小时 ${rest} 分` : `${hours} 小时`;
  }

  function selectCalendarDay(cell, key, count, seconds) {
    for (const node of calGrid.querySelectorAll(".cal-cell")) {
      node.classList.toggle("is-selected", node === cell);
    }

    calDetail.hidden = false;
    calDetailWords.textContent = String(count);
    calDetailTime.textContent = formatStudyTime(seconds);
    calDetailDate.textContent = key;
  }

  function shiftMonth(delta) {
    calCursor = new Date(calCursor.getFullYear(), calCursor.getMonth() + delta, 1);
    renderCalendar();
  }

  async function openMastered() {
    statsOverview.hidden = true;
    calendarView.hidden = true;
    masteredView.hidden = false;
    masteredBack.hidden = false;
    statsTitle.textContent = "已掌握单词";
    statsMeta.textContent = "从这里移除后，该词会回到随机待学习池";
    setStatus(masteredStatus, "正在加载…");

    if (!api) {
      setStatus(masteredStatus, "当前不在 Tauri 环境中", true);
      return;
    }

    let items = [];

    try {
      const result = await api.invoke("words_mastered_list");
      items = Array.isArray(result) ? result : [];
    } catch (error) {
      setStatus(masteredStatus, String(error), true);
      return;
    }

    masteredList.replaceChildren();

    if (!items.length) {
      setStatus(masteredStatus, "还没有彻底掌握的单词");
      return;
    }

    setStatus(masteredStatus, `共 ${items.length} 个`);
    renderMasteredRows(items);
  }

  function renderMasteredRows(items) {
    for (const item of items) {
      const row = document.createElement("div");
      row.className = "mastered-item";

      const word = document.createElement("span");
      word.className = "mastered-word";
      word.textContent = item.word;

      const phon = document.createElement("span");
      phon.className = "mastered-phon";
      phon.textContent = item.phonetic || "";

      const brief = document.createElement("span");
      brief.className = "mastered-brief";
      brief.textContent = item.brief || "";
      brief.title = item.brief || "";

      const badge = document.createElement("span");
      badge.className = "mastered-badge";
      badge.textContent =
        item.source === "first_known"
          ? "首次即认识"
          : `${item.knownDays || 0} 天认识`;

      const remove = document.createElement("button");
      remove.type = "button";
      remove.className = "mastered-remove";
      remove.textContent = "移除";
      remove.title = "移回待学习池";
      remove.addEventListener("click", async () => {
        try {
          await api.invoke("words_unmaster", {
            wordId: item.id,
            date: dateKey()
          });
          row.remove();

          const left = masteredList.children.length;
          setStatus(masteredStatus, left ? `共 ${left} 个` : "还没有彻底掌握的单词");

          if (left === 0) masteredList.appendChild(emptyLine("还没有彻底掌握的单词"));

          const mastered = Number(statMastered.textContent || "0");
          if (mastered > 0) statMastered.textContent = String(mastered - 1);
        } catch (error) {
          setStatus(masteredStatus, String(error), true);
        }
      });

      row.append(word, phon, brief, badge, remove);
      masteredList.appendChild(row);
    }
  }

  function startFlash() {
    if (!todayItems.length) {
      setStatus(todayStatus, "今天还没有单词", true);
      return;
    }

    flashItems = shuffle(todayItems.slice());
    flashIndex = 0;
    flashActive = true;
    flashFinished = false;
    flashGraded = new Map();
    flashFlipped = new Set();

    todayList.hidden = true;
    todayFlashBtn.hidden = true;
    // 翻卡时不体现「测验」入口；pane-actions 是 flex，hidden 会被覆盖。
    todayQuizBtn.style.display = "none";
    todayFlash.hidden = false;
    flashDone.hidden = true;
    flashActions.hidden = false;

    showCard();
  }

  function shuffle(items) {
    for (let i = items.length - 1; i > 0; i -= 1) {
      const j = Math.floor(Math.random() * (i + 1));
      [items[i], items[j]] = [items[j], items[i]];
    }
    return items;
  }

  function showCard() {
    if (flashIndex >= flashItems.length) {
      finishFlash();
      return;
    }

    const item = flashItems[flashIndex];
    flashProgress.textContent = `${flashIndex + 1} / ${flashItems.length}`;
    flashWord.textContent = item.word;
    flashPhonetic.textContent = item.phoneticUk || item.phoneticUs || "";
    flashBack.replaceChildren();
    renderMeanings(flashBack, item.meanings);
    renderExamples(flashBack, item.examples);

    if (!flashBack.children.length) {
      const empty = document.createElement("p");
      empty.className = "word-example-zh";
      empty.textContent = "暂无释义";
      flashBack.appendChild(empty);
    }

    // 收藏星标固定在卡片右上角，只在翻到背面时出现。
    flashStar.hidden = !flippedCurrent();
    flashStar.textContent = item.favorite ? "★" : "☆";
    flashStar.title = item.favorite ? "取消收藏" : "收藏";
    flashStar.classList.toggle("is-on", Boolean(item.favorite));

    flashBack.hidden = !flippedCurrent();
    flashActions.hidden = false;
    flashDone.hidden = true;
    flashStage.hidden = false;
    updateFlashNav();
    updateFlashTip();
  }

  // 记录每张卡是否已翻到背面，切走再回来能回到同一状态。
  function flippedCurrent() {
    const item = flashItems[flashIndex];
    return Boolean(item && flashFlipped.has(item.id));
  }

  function setFlipped(value) {
    const item = flashItems[flashIndex];
    if (!item) return;
    if (value) flashFlipped.add(item.id);
    else flashFlipped.delete(item.id);
  }

  function flipCard() {
    if (!flashActive || flashFinished) return;
    flashBack.hidden = !flashBack.hidden;
    setFlipped(!flashBack.hidden);
    flashStar.hidden = flashBack.hidden;
    updateFlashTip();
  }

  function updateFlashNav() {
    flashPrev.disabled = flashIndex <= 0;
    flashNext.disabled = flashIndex >= flashItems.length - 1;
  }

  function updateFlashTip() {
    flashTip.hidden = !flashBack.hidden;
    flashTip.textContent = flashBack.hidden ? "点击卡片或按空格看释义" : "";
  }

  function gotoFlash(index) {
    if (!flashActive || flashFinished) return;
    if (index < 0 || index >= flashItems.length) return;
    flashIndex = index;
    showCard();
  }

  function markFlash(status) {
    if (!flashActive || flashFinished) return;

    const item = flashItems[flashIndex];
    if (!item) return;

    // 「认识」= 这张已经会了，直接进入下一张；「模糊 / 不认识」先翻到背面看释义。
    if (status !== "known" && flashBack.hidden) {
      flipCard();
      return;
    }

    flashGraded.set(item, status);
    recordMark(item, status);
    flashIndex += 1;
    showCard();
  }

  function finishFlash() {
    flashFinished = true;
    flashActive = false;
    flashActions.hidden = true;
    flashBack.hidden = true;
    flashStage.hidden = true;
    flashDone.hidden = false;
    flashProgress.textContent = "";

    const total = flashItems.length;
    const graded = flashGraded.size;
    const finishedAll = graded >= total;

    // 统计必须按「每个词当前的最新状态」，不能按本轮点击次数累加。
    // 否则第二轮全标「认识」、第三轮改标「不认识」时，仍会显示认识。
    const tally = { known: 0, fuzzy: 0, unknown: 0 };
    for (const item of flashItems) {
      if (tally[item.status] !== undefined) tally[item.status] += 1;
    }

    flashDoneTitle.textContent = finishedAll ? "今日单词已全部过完" : "本轮已结束";
    flashDoneSub.textContent = finishedAll
      ? `共 ${total} 个词，这是今天的第一遍`
      : `本轮 ${total} 个词，还有 ${total - graded} 个没有标记`;

    flashKnownCount.textContent = String(tally.known);
    flashFuzzyCount.textContent = String(tally.fuzzy);
    flashUnknownCount.textContent = String(tally.unknown);

    // 全部过完才提示「今日学习完成」，可以直接进测验。
    flashQuiz.style.display = finishedAll ? "" : "none";
  }

  function closeFlash() {
    todayFlash.hidden = true;
    todayList.hidden = false;
    todayFlashBtn.hidden = false;
    todayQuizBtn.style.display = "";
    flashActive = false;
    flashFinished = false;

    renderToday();
    loadLibrary();
  }

  /* ---------- 阅读 ---------- */

  const readingTitle = document.getElementById("readingTitle");
  const readingMeta = document.getElementById("readingMeta");
  const readingStatus = document.getElementById("readingStatus");
  const readingArticle = document.getElementById("readingArticle");
  const readingSplit = document.getElementById("readingSplit");
  const readingQuestionsList = document.getElementById("readingQuestionsList");
  const readingSubmitBtn = document.getElementById("readingSubmit");
  const readingScore = document.getElementById("readingScore");
  const readingQuestionsBtn = document.getElementById("readingQuestions");
  const readingBackBtn = document.getElementById("readingBack");
  const readingPrevBtn = document.getElementById("readingPrev");
  const readingNextBtn = document.getElementById("readingNext");
  const readingPop = document.getElementById("readingPop");

  let readingPassages = [];
  let readingIndex = 0;
  let readingSplitOn = false;
  let readingLoaded = false;
  let readingAnswers = {};

  // 正文里能在词典中查到的词（词面 → 原形），用于决定哪些词可点
  let readingWordMap = new Map();
  let readingWordMapFor = "";
  let readingResolveToken = 0;

  async function openReading() {
    readingSplitOn = false;
    readingSplit.classList.remove("is-open");
    readingQuestionsBtn.hidden = false;
    readingBackBtn.hidden = true;

    if (readingLoaded) {
      renderReading();
      return;
    }

    setStatus(readingStatus, "正在加载文章…");

    try {
      const data = await api.invoke("reading_list");
      readingPassages = Array.isArray(data) ? data : [];
    } catch (error) {
      setStatus(readingStatus, String(error), true);
      return;
    }

    if (!readingPassages.length) {
      setStatus(readingStatus, "没有可用的阅读文章", true);
      return;
    }

    readingLoaded = true;
    setStatus(readingStatus, "");
    await ensureReadingWords(readingPassages[readingIndex]);
    renderReading();
  }

  function articleSurfaceWords(item) {
    const set = new Set();
    for (const para of item.paragraphs || []) {
      for (const match of para.matchAll(/[A-Za-z][A-Za-z'’\-]*/g)) {
        const word = match[0].toLowerCase().replace(/['’]s$/, "");
        if (word.length > 1) set.add(word);
      }
    }
    return [...set];
  }

  async function ensureReadingWords(item) {
    if (!item || readingWordMapFor === item.id) return;

    const token = ++readingResolveToken;
    let map = null;

    try {
      map = await api.invoke("reading_resolve", { words: articleSurfaceWords(item) });
    } catch (error) {
      map = null;
    }

    if (token !== readingResolveToken) return;
    readingWordMap = new Map(Object.entries(map || {}));
    readingWordMapFor = item.id;
  }

  function renderReading() {
    const item = readingPassages[readingIndex];
    if (!item) return;

    readingTitle.textContent = item.title || "阅读";
    readingMeta.textContent = `Test ${item.test} · Passage ${item.part} ｜ 约 ${item.wordCount} 词 ｜ ${readingIndex + 1} / ${readingPassages.length}`;

    readingPrevBtn.hidden = readingIndex <= 0;
    readingNextBtn.hidden = readingIndex >= readingPassages.length - 1;

    readingArticle.replaceChildren();
    for (const para of item.paragraphs || []) {
      const p = document.createElement("p");
      appendClickableWords(p, para);
      readingArticle.appendChild(p);
    }

    const leftCol = readingSplit.querySelector(".reading-col--passage");
    if (leftCol) leftCol.scrollTop = 0;

    if (readingSplitOn) renderQuestions();
  }

  // 把段落拆成单词：词典里查得到的才做成可点的小块
  function appendClickableWords(container, text) {
    const parts = text.split(/([A-Za-z][A-Za-z'’\-]*)/);
    for (const part of parts) {
      if (!part) continue;

      if (/^[A-Za-z]/.test(part)) {
        const key = part.toLowerCase().replace(/['’]s$/, "");
        if (readingWordMap.has(key)) {
          const span = document.createElement("span");
          span.className = "reading-word";
          span.textContent = part;
          span.addEventListener("click", (event) => {
            event.stopPropagation();
            showWordPop(span, part);
          });
          container.appendChild(span);
          continue;
        }
      }

      container.appendChild(document.createTextNode(part));
    }
  }

  let readingPopRequest = 0;

  async function showWordPop(anchor, rawWord) {
    const word = rawWord.toLowerCase().replace(/[’']s$/, "");
    const rect = anchor.getBoundingClientRect();

    readingPop.hidden = false;
    readingPop.innerHTML = "";

    const head = document.createElement("div");
    head.className = "reading-pop-head";
    const w = document.createElement("span");
    w.className = "reading-pop-word";
    w.textContent = rawWord;
    head.appendChild(w);
    readingPop.appendChild(head);

    const loading = document.createElement("p");
    loading.className = "reading-pop-empty";
    loading.textContent = "查询中…";
    readingPop.appendChild(loading);

    positionPop(rect);

    const token = ++readingPopRequest;
    let entry = null;

    try {
      entry = await api.invoke("reading_lookup", { word });
    } catch (error) {
      entry = null;
    }

    if (token !== readingPopRequest) return;

    readingPop.replaceChildren(head);

    if (!entry) {
      const empty = document.createElement("p");
      empty.className = "reading-pop-empty";
      empty.textContent = "词典未收录该词";
      readingPop.appendChild(empty);
      positionPop(rect);
      return;
    }

    if (entry.phonetic) {
      const ph = document.createElement("span");
      ph.className = "reading-pop-phonetic";
      ph.textContent = entry.phonetic;
      head.appendChild(ph);
    }

    // 复数/时态等变形：标出原形，方便对照记忆
    const base = String(entry.base || "");
    if (base && base.toLowerCase() !== rawWord.toLowerCase().replace(/['’]s$/, "")) {
      const form = document.createElement("p");
      form.className = "reading-pop-ref";
      form.textContent = entry.approx ? `近似匹配：${base}` : `原形：${base}`;
      readingPop.appendChild(form);
    }

    if (entry.pos) {
      const pos = document.createElement("p");
      pos.className = "reading-pop-pos";
      pos.textContent = entry.pos;
      readingPop.appendChild(pos);
    }

    const meaning = document.createElement("p");
    meaning.className = "reading-pop-meaning";
    meaning.textContent = entry.meaning || "（无释义）";
    readingPop.appendChild(meaning);

    for (const ex of entry.examples || []) {
      const p = document.createElement("p");
      p.className = "reading-pop-example";
      p.textContent = ex.en;
      if (ex.zh) {
        const zh = document.createElement("span");
        zh.className = "reading-pop-example-zh";
        zh.textContent = ex.zh;
        p.appendChild(zh);
      }
      readingPop.appendChild(p);
    }

    positionPop(rect);
  }

  function positionPop(rect) {
    const width = 300;
    const margin = 10;
    let left = rect.left + rect.width / 2 - width / 2;
    left = Math.max(margin, Math.min(left, window.innerWidth - width - margin));

    let top = rect.bottom + 8;
    const popHeight = readingPop.offsetHeight || 160;
    if (top + popHeight > window.innerHeight - margin) {
      top = Math.max(margin, rect.top - popHeight - 8);
    }

    readingPop.style.left = `${left}px`;
    readingPop.style.top = `${top}px`;
  }

  function hideWordPop() {
    readingPop.hidden = true;
    readingPopRequest += 1;
  }

  function openReadingQuestions() {
    const item = readingPassages[readingIndex];
    if (!item) return;

    readingSplitOn = true;
    readingSplit.classList.add("is-open");
    readingQuestionsBtn.hidden = true;
    readingBackBtn.hidden = false;

    renderQuestions();
    const questionsCol = readingSplit.querySelector(".reading-col--questions");
    if (questionsCol) questionsCol.scrollTop = 0;
  }

  function closeReadingQuestions() {
    readingSplitOn = false;
    readingSplit.classList.remove("is-open");
    readingQuestionsBtn.hidden = false;
    readingBackBtn.hidden = true;
    hideWordPop();
  }

  /* ---------- 题目作答 ---------- */

  const OPTION_SETS = {
    tfng: ["TRUE", "FALSE", "NOT GIVEN"],
    ynng: ["YES", "NO", "NOT GIVEN"]
  };

  function questionNumbers(section) {
    if (Array.isArray(section.numbers) && section.numbers.length) return section.numbers.slice();

    const parts = String(section.range || "").split("-");
    const start = Number(parts[0]);
    const end = Number(parts.length > 1 ? parts[1] : parts[0]);
    if (!Number.isFinite(start) || !Number.isFinite(end) || end < start) return [];

    const list = [];
    for (let n = start; n <= end; n += 1) list.push(n);
    return list;
  }

  function sectionOptions(section) {
    if (OPTION_SETS[section.type]) return OPTION_SETS[section.type];
    return String(section.letters || "").split("").filter(Boolean);
  }

  function renderQuestions() {
    readingQuestionsList.replaceChildren();
    readingScore.textContent = "";
    readingScore.className = "reading-q-score";

    const item = readingPassages[readingIndex];
    if (!item) return;

    for (const section of item.sections || []) {
      readingQuestionsList.appendChild(buildQuestionSection(section));
    }

    if (readingAnswers.__graded) gradeReading();
  }

  function appendPara(parent, className, text) {
    if (!text) return;
    const p = document.createElement("p");
    p.className = className;
    p.textContent = text;
    parent.appendChild(p);
  }

  function buildQuestionSection(section) {
    const wrap = document.createElement("section");
    wrap.className = "reading-q-section";

    const range = document.createElement("h3");
    range.className = "reading-q-range";
    range.textContent = `Questions ${section.range || ""}`;
    wrap.appendChild(range);

    appendPara(wrap, "reading-q-instruction", section.instruction);
    appendPara(wrap, "reading-q-hint", section.hint);
    for (const ref of section.refs || []) appendPara(wrap, "reading-q-ref", ref);

    if ((section.notes || []).length) {
      const notes = document.createElement("div");
      notes.className = "reading-q-notes";
      for (const line of section.notes) {
        const p = document.createElement("p");
        p.textContent = line;
        notes.appendChild(p);
      }
      wrap.appendChild(notes);
    }

    const options = sectionOptions(section);
    const numbers = questionNumbers(section);
    const items = section.items || [];
    const covered = new Set();

    for (const item of items) {
      wrap.appendChild(buildQuestionItem(section, item, options, numbers));
      covered.add(item.n);
    }

    if ((section.endings || []).length) {
      const box = document.createElement("div");
      box.className = "reading-q-endings";
      for (const line of section.endings) {
        const p = document.createElement("p");
        p.textContent = line;
        box.appendChild(p);
      }
      wrap.appendChild(box);
    }

    const missing = numbers.filter((n) => !covered.has(n));
    if (missing.length) {
      const rows = document.createElement("div");
      rows.className = "reading-q-rows";
      for (const n of missing) rows.appendChild(buildAnswerRow(n, section, options));
      wrap.appendChild(rows);
    }

    return wrap;
  }

  function buildQuestionItem(section, item, options, numbers) {
    const wrap = document.createElement("div");
    wrap.className = "reading-q-item";
    wrap.dataset.q = String(item.n);

    const stem = document.createElement("p");
    stem.className = "reading-q-stem";
    const no = document.createElement("span");
    no.className = "reading-q-no";
    no.textContent = String(item.n);
    stem.appendChild(no);
    const text = document.createElement("span");
    text.textContent = item.text || "";
    stem.appendChild(text);
    wrap.appendChild(stem);

    if ((item.options || []).length) {
      const list = document.createElement("div");
      const multi = (section.items || []).length < numbers.length;
      for (const opt of item.options) {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "reading-q-option";
        btn.dataset.value = opt.letter;
        const selected = multi
          ? pickedValues(numbers).includes(opt.letter)
          : readingAnswers[item.n] === opt.letter;
        if (selected) btn.classList.add("is-selected");

        const letter = document.createElement("span");
        letter.className = "reading-q-option-letter";
        letter.textContent = opt.letter;
        btn.appendChild(letter);

        const label = document.createElement("span");
        label.textContent = opt.text;
        btn.appendChild(label);

        btn.addEventListener("click", () => {
          pickOption(section, numbers, multi, item.n, opt.letter);
          syncSectionControls(section, numbers);
          clearFeedback(item.n);
        });
        list.appendChild(btn);
      }
      wrap.appendChild(list);
    } else if (options.length) {
      const chips = document.createElement("div");
      chips.className = "reading-q-chips";
      for (const value of options) {
        chips.appendChild(buildChip(value, options, item.n));
      }
      wrap.appendChild(chips);
    }

    const feedback = document.createElement("span");
    feedback.className = "reading-q-feedback";
    wrap.appendChild(feedback);

    return wrap;
  }

  function buildChip(value, options, n) {
    const chip = document.createElement("button");
    chip.type = "button";
    chip.className = "reading-q-chip";
    chip.textContent = value;
    chip.dataset.value = value;
    if (readingAnswers[n] === value) chip.classList.add("is-selected");

    chip.addEventListener("click", () => {
      readingAnswers[n] = readingAnswers[n] === value ? "" : value;
      for (const sibling of chip.parentElement.children) {
        sibling.classList.toggle("is-selected", sibling.dataset.value === readingAnswers[n]);
      }
      clearFeedback(n);
    });

    return chip;
  }

  function buildAnswerRow(n, section, options) {
    const row = document.createElement("div");
    row.className = "reading-q-row";
    row.dataset.q = String(n);

    const no = document.createElement("span");
    no.className = "reading-q-no";
    no.textContent = String(n);
    row.appendChild(no);

    const feedback = document.createElement("span");
    feedback.className = "reading-q-feedback";

    if (section.control === "input" || !options.length) {
      const input = document.createElement("input");
      input.type = "text";
      input.className = "reading-q-input";
      input.spellcheck = false;
      input.value = readingAnswers[n] || "";
      input.addEventListener("input", () => {
        readingAnswers[n] = input.value;
        clearFeedback(n);
      });
      row.appendChild(input);
    } else {
      for (const value of options) row.appendChild(buildChip(value, options, n));
    }

    row.appendChild(feedback);
    return row;
  }

  function pickedValues(numbers) {
    return numbers.map((n) => readingAnswers[n]).filter(Boolean);
  }

  function pickOption(section, numbers, multi, n, letter) {
    if (multi) {
      const picked = pickedValues(numbers);
      const next = picked.includes(letter)
        ? picked.filter((x) => x !== letter)
        : [...picked, letter].slice(0, numbers.length);
      for (const key of numbers) delete readingAnswers[key];
      next.forEach((value, index) => {
        readingAnswers[numbers[index]] = value;
      });
      return;
    }

    readingAnswers[n] = readingAnswers[n] === letter ? "" : letter;
  }

  function syncSectionControls(section, numbers) {
    const items = section.items || [];
    const multi = items.length < numbers.length;
    const picked = multi ? pickedValues(numbers) : [];

    for (const item of items) {
      const el = readingQuestionsList.querySelector(`.reading-q-item[data-q="${item.n}"]`);
      if (!el) continue;
      for (const opt of el.querySelectorAll(".reading-q-option")) {
        const on = multi ? picked.includes(opt.dataset.value) : readingAnswers[item.n] === opt.dataset.value;
        opt.classList.toggle("is-selected", on);
      }
      for (const chip of el.querySelectorAll(".reading-q-chip")) {
        chip.classList.toggle("is-selected", readingAnswers[item.n] === chip.dataset.value);
      }
    }
  }

  function clearFeedback(n) {
    const el = readingQuestionsList.querySelector(`[data-q="${n}"]`);
    if (el) {
      el.classList.remove("is-right", "is-wrong");
      const feedback = el.querySelector(".reading-q-feedback");
      if (feedback) feedback.textContent = "";
      for (const marked of el.querySelectorAll(".is-answer")) marked.classList.remove("is-answer");
    }
    delete readingAnswers.__graded;
    readingScore.textContent = "";
    readingScore.className = "reading-q-score";
  }

  function normalizeAnswer(value) {
    return String(value == null ? "" : value)
      .toLowerCase()
      .replace(/[’‘]/g, "'")
      .replace(/\s+/g, " ")
      .replace(/^[\s"'.,;:!?]+|[\s"'.,;:!?]+$/g, "")
      .trim();
  }

  function gradeReading() {
    const item = readingPassages[readingIndex];
    const answers = (item && item.answers) || {};
    const alts = (item && item.answerAlternatives) || {};

    const acceptable = (n) => {
      const list = [answers[String(n)]];
      if (Array.isArray(alts[String(n)])) list.push(...alts[String(n)]);
      return list.map(normalizeAnswer).filter(Boolean);
    };

    const groups = new Map();
    for (const group of item.eitherOrder || []) {
      for (const n of group) groups.set(n, group);
    }

    let total = 0;
    let right = 0;
    const done = new Set();

    const numbers = Object.keys(answers)
      .map(Number)
      .sort((a, b) => a - b);

    for (const n of numbers) {
      if (done.has(n)) continue;

      const group = groups.get(n);

      if (group) {
        const mine = group.map((g) => normalizeAnswer(readingAnswers[g])).sort().join("|");
        const key = group.map((g) => normalizeAnswer(answers[String(g)])).sort().join("|");
        const correct = mine === key && group.every((g) => normalizeAnswer(readingAnswers[g]));
        const expected = group.map((g) => answers[String(g)]).join(", ");
        for (const g of group) {
          done.add(g);
          total += 1;
          if (correct) right += 1;
        }
        paintRow(group[0], correct, expected, group.map((g) => answers[String(g)]));
        continue;
      }

      const correct = acceptable(n).includes(normalizeAnswer(readingAnswers[n]));
      done.add(n);
      total += 1;
      if (correct) right += 1;
      paintRow(n, correct, answers[String(n)], [answers[String(n)]]);
    }

    readingAnswers.__graded = true;
    readingScore.textContent = `答对 ${right} / ${total}`;
    readingScore.className = `reading-q-score ${right === total ? "is-pass" : "is-fail"}`;
  }

  function paintRow(n, correct, correctText, correctLetters) {
    const el = readingQuestionsList.querySelector(`[data-q="${n}"]`);
    if (!el) return;

    el.classList.toggle("is-right", correct);
    el.classList.toggle("is-wrong", !correct);

    const feedback = el.querySelector(".reading-q-feedback");
    if (feedback) feedback.textContent = correct ? "✓ 正确" : `✗ 正确答案：${correctText}`;

    if (correct) return;

    const wanted = (correctLetters || []).map((x) => String(x).toUpperCase());
    for (const chip of el.querySelectorAll(".reading-q-chip, .reading-q-option")) {
      if (wanted.includes(String(chip.dataset.value).toUpperCase())) {
        chip.classList.add("is-answer");
      }
    }
  }

  async function gotoReading(delta) {
    const next = readingIndex + delta;
    if (next < 0 || next >= readingPassages.length) return;
    readingIndex = next;
    readingAnswers = {};
    hideWordPop();
    await ensureReadingWords(readingPassages[readingIndex]);
    renderReading();
  }

  readingSubmitBtn.addEventListener("click", gradeReading);

  readingQuestionsBtn.addEventListener("click", openReadingQuestions);
  readingBackBtn.addEventListener("click", closeReadingQuestions);
  readingPrevBtn.addEventListener("click", () => gotoReading(-1));
  readingNextBtn.addEventListener("click", () => gotoReading(1));

  document.addEventListener("click", (event) => {
    if (readingPop.hidden) return;
    if (readingPop.contains(event.target)) return;
    if (event.target.closest && event.target.closest(".reading-word")) return;
    hideWordPop();
  });

  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && !readingPop.hidden) hideWordPop();
  });

  /* ---------- 测验 ---------- */

  function leaveFlashForQuiz() {
    todayFlash.hidden = true;
    flashActive = false;
    flashFinished = false;
    startQuiz();
  }

  async function startQuiz() {
    if (!api) return;

    // 测验界面保持简洁：隐藏页头（标题/日期/已学进度）和状态行。
    todayHead.hidden = true;
    todayStatus.hidden = true;
    todayList.hidden = true;
    todayFlashBtn.hidden = true;
    todayFlash.hidden = true;
    todayQuiz.hidden = false;
    quizDone.hidden = true;
    quizStatus.textContent = "正在准备题目…";
    quizOptions.replaceChildren();

    let data = null;

    try {
      data = await api.invoke("words_quiz", { date: dateKey() });
    } catch (error) {
      quizStatus.textContent = String(error);
      return;
    }

    quizQuestions = data && Array.isArray(data.questions) ? data.questions : [];
    quizIndex = 0;
    quizRight = 0;
    quizWrong = 0;
    quizActive = true;

    if (!quizQuestions.length) {
      // 池子已清空（或题目都不足 4 个选项）
      quizWord.textContent = "";
      quizPhonetic.textContent = "";
      quizOptions.replaceChildren();
      quizProgress.textContent = "";
      quizStatus.textContent = "今天的测验池已经清空了，没有需要再测的词。";
      quizDone.hidden = false;
      quizResult.textContent = "今日测验全部通过";
      quizRestart.hidden = true;
      return;
    }

    quizRestart.hidden = false;
    quizStatus.textContent = "";
    showQuestion();
  }

  function showQuestion() {
    if (quizIndex >= quizQuestions.length) {
      finishQuiz();
      return;
    }

    const item = quizQuestions[quizIndex];
    quizAnswered = false;

    quizProgress.textContent = `${quizIndex + 1} / ${quizQuestions.length}`;
    quizWord.textContent = item.word;
    quizPhonetic.textContent = item.phonetic || "";
    quizStatus.textContent = "";

    quizOptions.replaceChildren();

    for (const option of item.options || []) {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "quiz-option";
      button.textContent = option;
      button.addEventListener("click", () => answerQuestion(option));
      quizOptions.appendChild(button);
    }
  }

  async function answerQuestion(choice) {
    if (!quizActive || quizAnswered) return;
    quizAnswered = true;

    const item = quizQuestions[quizIndex];
    const correct = choice === item.answer;

    for (const button of quizOptions.querySelectorAll(".quiz-option")) {
      button.disabled = true;
      if (button.textContent === item.answer) button.classList.add("is-right");
      else if (button.textContent === choice) button.classList.add("is-wrong");
    }

    if (correct) quizRight += 1;
    else quizWrong += 1;

    try {
      await api.invoke("words_quiz_answer", {
        date: dateKey(),
        wordId: item.id,
        correct
      });
    } catch (error) {
      quizStatus.textContent = String(error);
    }

    setTimeout(() => {
      if (!quizActive) return;
      quizIndex += 1;
      showQuestion();
    }, correct ? 320 : 1200);
  }

  function finishQuiz() {
    quizActive = false;
    quizIndex = 0;
    quizWord.textContent = "";
    quizPhonetic.textContent = "";
    quizOptions.replaceChildren();
    quizProgress.textContent = "";
    quizDone.hidden = false;

    if (quizWrong === 0) {
      quizResult.textContent = `全部答对：${quizRight} 个，今日测验池已清空。`;
    } else {
      quizResult.textContent = `答对 ${quizRight} 个，答错 ${quizWrong} 个。答错的词会留在今日测验池，可再测一次。`;
    }
  }

  function closeQuiz() {
    quizActive = false;
    todayQuiz.hidden = true;
    quizOptions.replaceChildren();
    quizDone.hidden = true;
    quizStatus.textContent = "";
    todayHead.hidden = false;
    todayStatus.hidden = false;
    todayList.hidden = false;
    todayFlashBtn.hidden = false;
    todayQuizBtn.style.display = "";
    renderToday();
  }

  tabsEl.addEventListener("click", (event) => {
    const button = event.target.closest("[data-word-tab]");
    if (button) switchTab(button.dataset.wordTab);
  });

  librarySwitch.addEventListener("click", (event) => {
    const button = event.target.closest("[data-lib]");
    if (button) switchLibraryView(button.dataset.lib);
  });

  statMasteredCard.addEventListener("click", openMastered);
  statMasteredCard.addEventListener("keydown", (event) => {
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      openMastered();
    }
  });

  masteredBack.addEventListener("click", showStatsOverview);

  statDaysCard.addEventListener("click", openCalendar);
  statDaysCard.addEventListener("keydown", (event) => {
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      openCalendar();
    }
  });
  calPrev.addEventListener("click", () => shiftMonth(-1));
  calNext.addEventListener("click", () => shiftMonth(1));

  todayFlashBtn.addEventListener("click", startFlash);
  flashCard.addEventListener("click", flipCard);
  flashStar.addEventListener("click", (event) => {
    // 星标在卡片内部，点它不能顺带翻卡。
    event.stopPropagation();
    const item = flashItems[flashIndex];
    if (!item) return;
    toggleFavorite(item);
    flashStar.textContent = item.favorite ? "★" : "☆";
    flashStar.title = item.favorite ? "取消收藏" : "收藏";
    flashStar.classList.toggle("is-on", Boolean(item.favorite));
  });
  flashPrev.addEventListener("click", (event) => {
    event.currentTarget.blur();
    gotoFlash(flashIndex - 1);
  });
  flashNext.addEventListener("click", (event) => {
    event.currentTarget.blur();
    gotoFlash(flashIndex + 1);
  });
  flashUnknownBtn.addEventListener("click", (event) => {
    event.currentTarget.blur();
    markFlash("unknown");
  });
  flashFuzzyBtn.addEventListener("click", (event) => {
    event.currentTarget.blur();
    markFlash("fuzzy");
  });
  flashKnownBtn.addEventListener("click", (event) => {
    event.currentTarget.blur();
    markFlash("known");
  });
  flashExit.addEventListener("click", closeFlash);
  flashClose.addEventListener("click", closeFlash);
  flashQuiz.addEventListener("click", leaveFlashForQuiz);

  todayQuizBtn.addEventListener("click", startQuiz);
  quizExit.addEventListener("click", closeQuiz);
  quizFinish.addEventListener("click", closeQuiz);
  quizRestart.addEventListener("click", startQuiz);

  flashAgain.addEventListener("click", () => {
    startFlash();
  });

  document.addEventListener("keydown", (event) => {
    if (!flashActive || flashFinished) return;

    // 焦点停在按钮上时，空格会被浏览器当成「点击该按钮」，
    // 这里先移走焦点，避免按钮画出焦点框、又触发一次多余操作。
    const active = document.activeElement;
    if (active && active !== document.body && typeof active.blur === "function") {
      active.blur();
    }

    if (event.key === " ") {
      event.preventDefault();
      flipCard();
    } else if (event.key === "ArrowLeft") {
      event.preventDefault();
      gotoFlash(flashIndex - 1);
    } else if (event.key === "ArrowRight") {
      event.preventDefault();
      gotoFlash(flashIndex + 1);
    }
  });

  dailyBookSelect.addEventListener("change", async () => {
    const value = dailyBookSelect.value;
    const bookId = value ? Number(value) : null;

    try {
      await api.invoke("words_set_daily_book", { bookId });
      config.dailyBook = bookId;
      setStatus(libraryStatus, "已保存，从下一次生成每日计划开始生效");
    } catch (error) {
      setStatus(libraryStatus, String(error), true);
    }
  });

  createBookBtn.addEventListener("click", () => {
    bookCreate.hidden = !bookCreate.hidden;
    if (!bookCreate.hidden) bookTitleInput.focus();
  });

  bookCreateCancel.addEventListener("click", () => {
    bookCreate.hidden = true;
    bookTitleInput.value = "";
  });

  async function confirmCreateBook() {
    const title = bookTitleInput.value.trim();
    if (!title) {
      bookTitleInput.focus();
      return;
    }

    try {
      const id = await api.invoke("words_create_book", { title });
      if (id) {
        bookCreate.hidden = true;
        bookTitleInput.value = "";
        await loadLibrary();
        setStatus(libraryStatus, `已创建词书「${title}」`);
      }
    } catch (error) {
      setStatus(libraryStatus, String(error), true);
    }
  }

  bookCreateConfirm.addEventListener("click", confirmCreateBook);
  bookTitleInput.addEventListener("keydown", (event) => {
    if (event.key === "Enter") confirmCreateBook();
  });

  importBtn.addEventListener("click", () => fileInput.click());

  fileInput.addEventListener("change", async () => {
    const file = fileInput.files && fileInput.files[0];
    fileInput.value = "";
    if (!file) return;

    previewName = file.name;

    try {
      previewText = await file.text();
    } catch (error) {
      setStatus(libraryStatus, `读取文件失败：${error}`, true);
      return;
    }

    if (!api) return;

    setStatus(importStatus, "");
    importConfirm.disabled = false;

    try {
      const preview = await api.invoke("words_preview", { text: previewText });

      if (!preview.ok) {
        importPanel.hidden = true;
        setStatus(libraryStatus, preview.error || "解析失败", true);
        return;
      }

      let info = `《${preview.book}》 / ${preview.chapter}\n共 ${preview.words} 个单词`;
      if (preview.duplicates) info += `，重复 ${preview.duplicates} 个（保留最后一个）`;
      if (preview.warnings && preview.warnings.length) {
        info += `\n${preview.warnings.join("\n")}`;
      }

      importInfo.textContent = info;
      importPanel.hidden = false;
    } catch (error) {
      importPanel.hidden = true;
      setStatus(libraryStatus, String(error), true);
    }
  });

  importCancel.addEventListener("click", () => {
    importPanel.hidden = true;
    previewText = "";
  });

  importConfirm.addEventListener("click", async () => {
    if (!api || !previewText) return;

    importConfirm.disabled = true;
    setStatus(importStatus, "正在导入…");

    try {
      const result = await api.invoke("words_import", {
        text: previewText,
        replace: replaceEl.checked,
        fileName: previewName
      });

      if (!result.ok) {
        setStatus(importStatus, result.error || "导入失败", true);
        importConfirm.disabled = false;
        return;
      }

      importPanel.hidden = true;
      previewText = "";

      await loadLibrary();

      const book = library.find((entry) => entry.id === result.bookId);
      const chapter = book && book.chapters.find((entry) => entry.id === result.chapterId);

      if (book && chapter) openChapter(book, chapter);

      setStatus(
        libraryStatus,
        `导入完成：新增 ${result.added}，更新 ${result.updated}，删除 ${result.removed}`
      );
    } catch (error) {
      setStatus(importStatus, String(error), true);
      importConfirm.disabled = false;
    }
  });

  templateBtn.addEventListener("click", async () => {
    if (!api) return;

    templatePanel.hidden = false;
    templateStatus.textContent = "";

    try {
      templateText.textContent = await api.invoke("words_template");
    } catch (error) {
      setStatus(templateStatus, String(error), true);
    }
  });

  templateClose.addEventListener("click", () => {
    templatePanel.hidden = true;
  });

  templateSave.addEventListener("click", async () => {
    try {
      const path = await api.invoke("words_save_template");
      setStatus(templateStatus, `已保存到 ${path}`);
    } catch (error) {
      setStatus(templateStatus, String(error), true);
    }
  });

  templateCopy.addEventListener("click", async () => {
    const text = templateText.textContent || "";

    try {
      await navigator.clipboard.writeText(text);
      setStatus(templateStatus, "模板已复制");
    } catch (error) {
      const area = document.createElement("textarea");
      area.value = text;
      document.body.appendChild(area);
      area.select();
      document.execCommand("copy");
      document.body.removeChild(area);
      setStatus(templateStatus, "模板已复制");
    }
  });

  /* ---------- 累计学时 ----------
     只在「单词页 + 有交互」时计时：
     - 点认识/模糊/不认识、翻卡、答题等单词页内的操作会刷新活跃时间
     - 切到故事/热榜等其它页面、最小化、收到托盘 → 立即停止
     - 超过 1 分钟没有任何单词页操作 → 视为离开，停止
  */

  const STUDY_IDLE_MS = 60 * 1000;
  const STUDY_TICK_MS = 1000;

  let studyTimer = null;
  let studyLastTick = 0;
  let studyLastActive = 0;
  let studyPendingSeconds = 0;
  let studyOnWordsPage = false;

  function studyFlush() {
    const seconds = Math.floor(studyPendingSeconds);
    if (seconds <= 0) return;
    studyPendingSeconds -= seconds;
    if (api) api.invoke("words_add_study_seconds", { seconds, date: dateKey() }).catch(() => {});
  }

  function studyStop() {
    // 结算已累计的整秒，避免每次切换丢小数尾巴。
    studyFlush();
    if (studyTimer) {
      clearInterval(studyTimer);
      studyTimer = null;
    }
    studyLastTick = 0;
  }

  function studyTick() {
    const now = Date.now();
    const elapsed = studyLastTick ? now - studyLastTick : 0;
    studyLastTick = now;

    if (!studyOnWordsPage || now - studyLastActive > STUDY_IDLE_MS) {
      studyStop();
      return;
    }

    // 单次 tick 最多按 2 秒计，防止休眠唤醒后一次性灌入大量时间。
    studyPendingSeconds += Math.min(elapsed, 2000) / 1000;

    if (studyPendingSeconds >= 30) studyFlush();
  }

  function studyTouch() {
    if (!studyOnWordsPage) return;
    studyLastActive = Date.now();
    if (!studyTimer) {
      studyLastTick = Date.now();
      studyTimer = setInterval(studyTick, STUDY_TICK_MS);
    }
  }

  function studyEnterWordsPage() {
    studyOnWordsPage = true;
    studyLastActive = Date.now();
    if (!studyTimer) {
      studyLastTick = Date.now();
      studyTimer = setInterval(studyTick, STUDY_TICK_MS);
    }
  }

  function studyLeaveWordsPage() {
    studyOnWordsPage = false;
    studyStop();
  }

  // 单词页内的有效交互统一在这里登记。
  const STUDY_TOUCH_SELECTOR = [
    "#pane-today",
    "#pane-library",
    "#pane-books",
    "#pane-stats",
    "#pane-favorites"
  ].join(",");

  document.addEventListener("click", (event) => {
    if (!event.target.closest(STUDY_TOUCH_SELECTOR)) return;
    studyTouch();
  }, true);

  document.addEventListener("keydown", (event) => {
    if (!studyOnWordsPage) return;
    // 翻卡快捷键（空格/方向键）也算有效学习行为。
    if (event.key === " " || event.key === "ArrowLeft" || event.key === "ArrowRight") {
      studyTouch();
    }
  });

  window.addEventListener("pagechange", (event) => {
    const page = event.detail && event.detail.page;
    if (page === "words") studyEnterWordsPage();
    else studyLeaveWordsPage();
  });

  document.addEventListener("visibilitychange", () => {
    if (document.hidden) studyLeaveWordsPage();
  });

  // 最小化 / 收进托盘：Tauri 窗口事件比 visibilitychange 更可靠。
  try {
    const tauriWindow =
      window.__TAURI__ && window.__TAURI__.window
        ? window.__TAURI__.window.getCurrentWindow()
        : null;

    if (tauriWindow && typeof tauriWindow.listen === "function") {
      tauriWindow.listen("tauri://focus", () => {
        if (window.__nav && window.__nav.current === "words") studyTouch();
      });
      tauriWindow.listen("tauri://blur", studyStop);
    }
  } catch (error) {
    // 非 Tauri 环境（浏览器里预览）直接忽略。
  }

  window.addEventListener("beforeunload", studyFlush);

  window.__slackcat = window.__slackcat || {};
  window.__slackcat.words = openWords;
  window.__slackcat.wordsTab = switchTab;
})();
