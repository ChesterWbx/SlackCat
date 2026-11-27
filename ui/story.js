(function () {
  const api = window.__TAURI__ && window.__TAURI__.core;

  const BATCH_SIZE = 5;
  const UNREAD_TARGET = 50;

  const pageEl = document.getElementById("page-story");
  const mainEl = document.getElementById("storyMain");
  const homeEl = document.getElementById("storyHome");
  const viewEl = document.getElementById("storyView");
  const promptEl = document.getElementById("storyPrompt");
  const situationToggle = document.getElementById("storySituationToggle");
  const situationBack = document.getElementById("situationBack");
  const situationInput = document.getElementById("situationInput");
  const situationSubmit = document.getElementById("situationSubmit");
  const situationStatus = document.getElementById("situationStatus");
  const candidatesEl = document.getElementById("storyCandidates");
  const shuffleBtn = document.getElementById("storyShuffle");
  const storyStatus = document.getElementById("storyStatus");
  const viewStatus = document.getElementById("storyViewStatus");
  const bodyEl = document.getElementById("storyBody");
  const byEl = document.getElementById("storyBy");
  const relatedEl = document.getElementById("storyRelated");
  const relatedBtn = document.getElementById("storyRelatedBtn");
  const deepenBtn = document.getElementById("storyDeepen");
  const backBtn = document.getElementById("storyBack");

  const drawerEl = document.getElementById("chatDrawer");
  const chatResizer = document.getElementById("chatResizer");
  const chatBody = document.getElementById("chatBody");
  const chatInput = document.getElementById("chatInput");
  const chatSend = document.getElementById("chatSend");
  const chatClose = document.getElementById("chatClose");
  const chatStatus = document.getElementById("chatStatus");

  const CHAT_WIDTH_KEY = "slackcat.chatWidth";
  const CHAT_WIDTH_DEFAULT = 322;
  const CHAT_WIDTH_MIN = 240;
  const CHAT_WIDTH_MAX = 720;
  const CHAT_WIDTH_RESERVED = 420;

  function clampChatWidth(width) {
    const room = window.innerWidth - CHAT_WIDTH_RESERVED;
    const max = Math.max(CHAT_WIDTH_MIN, Math.min(CHAT_WIDTH_MAX, room));
    return Math.round(Math.max(CHAT_WIDTH_MIN, Math.min(max, width)));
  }

  function applyChatWidth(width, persist) {
    const next = clampChatWidth(width);
    drawerEl.style.width = `${next}px`;

    if (persist) {
      try {
        localStorage.setItem(CHAT_WIDTH_KEY, String(next));
      } catch (error) {
        /* 忽略本地存储不可用 */
      }
    }

    return next;
  }

  (function initChatWidth() {
    let stored = 0;

    try {
      stored = Number(localStorage.getItem(CHAT_WIDTH_KEY));
    } catch (error) {
      stored = 0;
    }

    applyChatWidth(Number.isFinite(stored) && stored > 0 ? stored : CHAT_WIDTH_DEFAULT, false);
  })();

  let storyText = "";
  let chatMessages = [];
  let busy = false;
  let batch = [];
  let batchLoading = false;
  let stockRequested = false;
  let currentId = null;
  let relatedEntry = null;

  function setStatus(element, message, isError) {
    element.textContent = message || "";
    element.classList.toggle("is-error", Boolean(isError));
  }

  function setBusy(value) {
    busy = value;
    situationSubmit.disabled = value;
    shuffleBtn.disabled = value;
    relatedBtn.disabled = value;
  }

  function setChat(open) {
    drawerEl.hidden = !open;
    pageEl.classList.toggle("is-chatting", open);
    if (open) {
      renderChat();
      chatInput.focus();
    }
  }

  function showHome() {
    viewEl.hidden = true;
    homeEl.hidden = false;
    setChat(false);
    currentId = null;
    setStatus(storyStatus, "");
    setStatus(viewStatus, "");
    promptEl.focus();
    batch = [];
    loadBatch(false);
  }

  function showStory(content, provider) {
    storyText = content;
    byEl.textContent = provider ? `由 ${provider} 讲述` : "";
    bodyEl.innerHTML = parseMarkdown(content);
    homeEl.hidden = true;
    viewEl.hidden = false;
    chatMessages = [];
    renderChat();
    relatedEntry = null;
    relatedEl.hidden = true;
    loadRelated(currentId);
    mainEl.scrollTop = 0;
  }

  async function loadRelated(excludeId) {
    if (!api) return;

    try {
      const related = await api.invoke("story_related", {
        excludeId: excludeId === null ? null : excludeId
      });
      relatedEntry = related || null;
    } catch (error) {
      relatedEntry = null;
    }

    relatedBtn.textContent = relatedEntry ? relatedEntry.title : "";
    relatedEl.hidden = !relatedEntry;
  }

  async function loadBatch(rotate) {
    if (!api) {
      setStatus(storyStatus, "当前不在 Tauri 环境中，无法读取故事库", true);
      return;
    }

    if (batchLoading) return;
    batchLoading = true;

    try {
      const exclude = rotate ? batch.map((item) => item.id) : [];
      const items = await api.invoke("stories_batch", {
        limit: BATCH_SIZE,
        exclude
      });

      batch = Array.isArray(items) ? items : [];
      renderBatch();

      if (!batch.length) {
        if (rotate) setStatus(storyStatus, "暂时没有更多未读故事了");
        ensureStock(true);
      } else {
        setStatus(storyStatus, "");
      }
    } catch (error) {
      setStatus(storyStatus, String(error), true);
    } finally {
      batchLoading = false;
    }
  }

  async function ensureStock(notify) {
    if (!api || stockRequested) return;
    stockRequested = true;

    try {
      const counts = await api.invoke("stories_counts");
      if (counts.unread < UNREAD_TARGET) {
        if (notify && !batch.length) setStatus(storyStatus, "正在补充故事…");
        await api.invoke("stories_replenish");
      }
    } catch (error) {
      if (notify) setStatus(storyStatus, `补充故事失败：${error}`, true);
    } finally {
      stockRequested = false;
    }
  }

  function loadingStatus() {
    if (homeEl.hidden) setStatus(viewStatus, "正在加载故事内容…");
    else setStatus(storyStatus, "正在加载故事内容…");
  }

  function clearLoading() {
    setStatus(storyStatus, "");
    setStatus(viewStatus, "");
  }

  function errorStatus(message) {
    if (homeEl.hidden) setStatus(viewStatus, message, true);
    else setStatus(storyStatus, message, true);
  }

  async function openStory(id) {
    if (!api) {
      setStatus(storyStatus, "当前不在 Tauri 环境中，无法读取故事", true);
      return;
    }

    if (busy) return;
    setBusy(true);
    loadingStatus();

    try {
      const result = await api.invoke("story_load", { id });

      if (result.ok) {
        currentId = result.id;
        clearLoading();
        showStory(result.content, result.provider);
        ensureStock(false);
      } else {
        errorStatus(result.error || "加载失败");
      }
    } catch (error) {
      errorStatus(String(error));
    } finally {
      setBusy(false);
    }
  }

  async function ask(invokeArgs) {
    if (!api) {
      setStatus(storyStatus, "当前不在 Tauri 环境中，无法调用模型", true);
      return null;
    }

    if (busy) return null;
    setBusy(true);
    setStatus(storyStatus, "正在加载故事内容…");

    try {
      const result = await api.invoke(...invokeArgs);

      if (result.ok) {
        currentId = null;
        showStory(result.content, result.provider);
        setStatus(storyStatus, "");
        return result;
      }

      setStatus(storyStatus, result.error || "生成失败", true);
      return null;
    } catch (error) {
      setStatus(storyStatus, String(error), true);
      return null;
    } finally {
      setBusy(false);
    }
  }

  function startStory() {
    const text = promptEl.value.trim();
    ask(["llm_tell_story", { prompt: text || "随便讲一个你想起的故事。" }]);
  }

  function tellFromList(index) {
    const item = batch[index];
    if (!item) return;
    openStory(item.id);
  }

  function situationStory() {
    const text = situationInput.value.trim();

    if (!text) {
      setStatus(situationStatus, "先写下你正面对的那件事", true);
      situationInput.focus();
      return;
    }

    setStatus(situationStatus, "正在加载故事内容…");

    ask(["llm_story", { prompt: text }]).then((result) => {
      if (result) {
        setStatus(situationStatus, "");
        window.__nav.show("story");
      } else {
        setStatus(situationStatus, storyStatus.textContent, true);
      }
    });
  }

  function renderBatch() {
    candidatesEl.replaceChildren();

    batch.forEach((item, index) => {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "story-candidate";

      const title = document.createElement("span");
      title.className = "candidate-title";
      title.textContent = item.title;

      const blurb = document.createElement("span");
      blurb.className = "candidate-blurb";
      blurb.textContent = item.blurb || "";

      button.append(title, blurb);
      button.addEventListener("click", () => tellFromList(index));
      candidatesEl.appendChild(button);
    });
  }

  function bubble(role, content) {
    const node = document.createElement("div");
    node.className = `story-msg story-${role}`;
    node.textContent = content;
    return node;
  }

  function renderChat() {
    chatBody.replaceChildren();

    if (chatMessages.length === 0) {
      const hint = document.createElement("p");
      hint.className = "story-hint";
      hint.textContent = "想深一点的地方，可以在这里继续问。";
      chatBody.appendChild(hint);
      return;
    }

    for (const message of chatMessages) {
      chatBody.appendChild(bubble(message.role, message.content));
    }

    chatBody.scrollTop = chatBody.scrollHeight;
  }

  async function sendChat() {
    const text = chatInput.value.trim();
    if (!text || busy) return;

    if (!api) {
      setStatus(chatStatus, "当前不在 Tauri 环境中，无法调用模型", true);
      return;
    }

    chatMessages.push({ role: "user", content: text });
    chatInput.value = "";
    renderChat();

    const pending = bubble("assistant", "思考中…");
    pending.classList.add("is-pending", "is-streaming");
    chatBody.appendChild(pending);
    chatBody.scrollTop = chatBody.scrollHeight;

    chatSend.disabled = true;
    setStatus(chatStatus, "");

    const streamId = `chat-${Date.now()}-${Math.random().toString(16).slice(2, 8)}`;
    let streamed = "";
    let unlisten = null;

    if (window.__TAURI__ && window.__TAURI__.event) {
      try {
        unlisten = await window.__TAURI__.event.listen("chat-delta", (event) => {
          const data = event.payload || {};
          if (data.id !== streamId) return;

          if (!streamed) {
            pending.textContent = "";
            pending.classList.remove("is-pending");
          }

          streamed += data.delta || "";
          pending.textContent = streamed;
          chatBody.scrollTop = chatBody.scrollHeight;
        });
      } catch (error) {
        unlisten = null;
      }
    }

    try {
      const result = await api.invoke("llm_chat_stream", {
        streamId,
        messages: chatMessages,
        context: storyText,
      });

      if (result.ok) {
        chatMessages.push({ role: "assistant", content: result.content || streamed });
      } else if (streamed) {
        chatMessages.push({ role: "assistant", content: streamed });
        setStatus(chatStatus, result.error || "调用中断", true);
      } else {
        setStatus(chatStatus, result.error || "调用失败", true);
      }
    } catch (error) {
      if (streamed) {
        chatMessages.push({ role: "assistant", content: streamed });
        setStatus(chatStatus, String(error), true);
      } else {
        setStatus(chatStatus, String(error), true);
      }
    } finally {
      if (unlisten) {
        try {
          unlisten();
        } catch (error) {
          /* 忽略取消订阅失败 */
        }
      }

      chatSend.disabled = false;
      renderChat();
      chatInput.focus();
    }
  }

  situationToggle.addEventListener("click", () => {
    if (window.__nav) window.__nav.show("situation");
  });

  if (situationBack) {
    situationBack.addEventListener("click", () => {
      if (window.__nav) window.__nav.show("story");
    });
  }

  situationSubmit.addEventListener("click", situationStory);
  shuffleBtn.addEventListener("click", () => loadBatch(true));

  relatedBtn.addEventListener("click", () => {
    if (!relatedEntry) return;
    openStory(relatedEntry.id);
  });

  promptEl.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      startStory();
    }
  });

  deepenBtn.addEventListener("click", () => {
    setChat(drawerEl.hidden);
  });

  backBtn.addEventListener("click", showHome);
  chatSend.addEventListener("click", sendChat);

  chatInput.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      sendChat();
    }
  });

  chatClose.addEventListener("click", () => {
    setChat(false);
  });

  if (chatResizer) {
    chatResizer.addEventListener("pointerdown", (event) => {
      if (event.button !== undefined && event.button !== 0) return;

      event.preventDefault();

      const startX = event.clientX;
      const startWidth = drawerEl.getBoundingClientRect().width;
      document.documentElement.classList.add("is-resizing");

      const onMove = (moveEvent) => {
        applyChatWidth(startWidth - (moveEvent.clientX - startX), false);
      };

      const onDone = () => {
        document.documentElement.classList.remove("is-resizing");
        window.removeEventListener("pointermove", onMove);
        window.removeEventListener("pointerup", onDone);
        window.removeEventListener("pointercancel", onDone);
        applyChatWidth(drawerEl.getBoundingClientRect().width, true);
      };

      window.addEventListener("pointermove", onMove);
      window.addEventListener("pointerup", onDone);
      window.addEventListener("pointercancel", onDone);
    });

    chatResizer.addEventListener("dblclick", () => {
      applyChatWidth(CHAT_WIDTH_DEFAULT, true);
    });
  }

  window.addEventListener("resize", () => {
    applyChatWidth(drawerEl.getBoundingClientRect().width || CHAT_WIDTH_DEFAULT, true);
  });

  window.addEventListener("pagechange", (event) => {
    if (event.detail.page !== "story") setChat(false);
  });

  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && !drawerEl.hidden) setChat(false);
  });

  if (window.__TAURI__ && window.__TAURI__.event) {
    window.__TAURI__.event
      .listen("stories-replenished", (event) => {
        const data = event.payload || {};

        if (data.ok) {
          if (!batch.length) loadBatch(false);
        } else if (!batch.length) {
          setStatus(storyStatus, data.error || "补充故事失败", true);
        }
      })
      .catch(() => {});
  }

  renderChat();

  (async () => {
    await loadBatch(false);
    await ensureStock(batch.length === 0);
  })();
})();
