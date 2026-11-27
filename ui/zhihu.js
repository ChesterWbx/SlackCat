(function () {
  const api = window.__TAURI__ && window.__TAURI__.core;

  const POLL_INTERVAL_MS = 3000;
  const POLL_TIMEOUT_MS = 5 * 60 * 1000;

  const updatedEl = document.getElementById("zhihuUpdated");
  const expiryEl = document.getElementById("zhihuExpiry");
  const statusEl = document.getElementById("zhihuStatus");
  const listEl = document.getElementById("zhihuList");
  const refreshBtn = document.getElementById("zhihuRefresh");

  let loading = false;
  let polling = false;
  let pollTimer = null;
  let pollStartedAt = 0;
  let closed = true;

  function pad(n) {
    return String(n).padStart(2, "0");
  }

  function formatTime(millis) {
    if (!millis) return "";
    const date = new Date(millis);
    return `更新于 ${pad(date.getHours())}:${pad(date.getMinutes())}`;
  }

  function formatExpiry(seconds) {
    if (!seconds) return "";
    const date = new Date(seconds * 1000);
    return `有效期至 ${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
  }

  function setStatus(message, isError) {
    statusEl.textContent = message || "";
    statusEl.classList.toggle("is-error", Boolean(isError));
  }

  async function refreshStatus() {
    if (!api) return;

    try {
      const status = await api.invoke("zhihu_status");
      expiryEl.textContent = formatExpiry(status.expiresAt);
      expiryEl.classList.remove("is-error");
    } catch (error) {
      expiryEl.textContent = "";
    }
  }

  function render(data) {
    if (!data.ok) {
      listEl.replaceChildren();
      updatedEl.textContent = "";
      setStatus(data.error || "获取失败", true);
      return false;
    }

    updatedEl.textContent = formatTime(data.fetchedAt);
    setStatus("");

    listEl.replaceChildren();
    for (const item of data.items) {
      const li = document.createElement("li");
      li.className = "hot-item";
      li.title = "在默认浏览器中打开";
      li.dataset.url = item.url;
      li.addEventListener("click", () => {
        if (!api) return;
        api.invoke("open_url", { url: item.url }).catch((error) => setStatus(String(error), true));
      });

      const rank = document.createElement("span");
      rank.className = "hot-rank";
      rank.textContent = String(item.rank);

      const title = document.createElement("span");
      title.className = "hot-title";
      title.textContent = item.title;

      const heat = document.createElement("span");
      heat.className = "hot-heat";
      heat.textContent = item.heat;

      li.append(rank, title, heat);
      listEl.appendChild(li);
    }

    return true;
  }

  async function hideLogin() {
    try {
      await api.invoke("zhihu_hide_login");
    } catch (error) {
      // 忽略
    }
  }

  async function fetchHot() {
    try {
      return await api.invoke("zhihu_hot");
    } catch (error) {
      return { ok: false, error: String(error) };
    }
  }

  async function readCookieQuietly() {
    try {
      await api.invoke("zhihu_read_cookie");
    } catch (error) {
      // 忽略
    }
  }

  async function renewQuietly() {
    try {
      await api.invoke("zhihu_sync");
    } catch (error) {
      // 忽略
    }
  }

  async function showHotList() {
    const data = await fetchHot();
    if (!render(data)) return false;

    await refreshStatus();
    await hideLogin();
    return true;
  }

  async function tryRestoreSession() {
    if (await showHotList()) return true;

    await readCookieQuietly();
    if (await showHotList()) return true;

    await renewQuietly();
    if (await showHotList()) return true;

    return false;
  }

  function stopPolling() {
    if (pollTimer) clearInterval(pollTimer);
    pollTimer = null;
  }

  function startPolling() {
    stopPolling();
    pollStartedAt = Date.now();

    pollTimer = setInterval(async () => {
      if (polling || closed) return;

      if (Date.now() - pollStartedAt > POLL_TIMEOUT_MS) {
        stopPolling();
        setStatus("登录等待超时，可切换页面后再回来重试", true);
        return;
      }

      polling = true;

      try {
        await readCookieQuietly();

        const data = await fetchHot();
        if (render(data)) {
          stopPolling();
          await refreshStatus();
          await hideLogin();
        }
      } catch (error) {
        // 继续等待登录
      } finally {
        polling = false;
      }
    }, POLL_INTERVAL_MS);
  }

  async function beginLogin() {
    setStatus("请在弹出的窗口里完成知乎登录，登录后会自动显示热榜…");
    try {
      await api.invoke("zhihu_login");
      startPolling();
    } catch (error) {
      setStatus(String(error), true);
    }
  }

  async function openPanel() {
    if (!api) {
      setStatus("当前不在 Tauri 环境中，无法获取热榜", true);
      return;
    }

    closed = false;

    if (loading) return;
    loading = true;
    refreshBtn.disabled = true;
    setStatus("正在读取热榜…");

    try {
      if (await tryRestoreSession()) return;
      beginLogin();
    } finally {
      loading = false;
      refreshBtn.disabled = false;
    }
  }

  function closePanel() {
    closed = true;
    stopPolling();
    hideLogin();
  }

  refreshBtn.addEventListener("click", openPanel);

  window.addEventListener("pagechange", (event) => {
    if (event.detail.page !== "zhihu") closePanel();
  });

  window.__slackcat = window.__slackcat || {};
  window.__slackcat.zhihu = openPanel;
})();
