(function () {
  const api = window.__TAURI__ && window.__TAURI__.core;


  const dataDirInput = document.getElementById("dataDirInput");
  const dataDirHint = document.getElementById("dataDirHint");
  const dataDirApply = document.getElementById("dataDirApply");
  const dataDirOpen = document.getElementById("dataDirOpen");
  const dataDirReset = document.getElementById("dataDirReset");

  const providersEl = document.getElementById("llmProviders");
  const llmAdd = document.getElementById("llmAdd");
  const llmSave = document.getElementById("llmSave");
  const llmStatus = document.getElementById("llmStatus");

  function note(message, isError) {
    llmStatus.textContent = message || "";
    llmStatus.classList.toggle("is-error", Boolean(isError));
  }

  function applyPaths(info) {
    dataDirInput.value = info.dataDir;
    dataDirHint.textContent = info.isCustom
      ? `当前目录：${info.dataDir}（默认：${info.defaultDir}）`
      : `当前目录：${info.dataDir}`;
  }

  async function loadPaths() {
    if (!api) return;
    try {
      applyPaths(await api.invoke("paths_info"));
    } catch (error) {
      dataDirHint.textContent = String(error);
    }
  }

  async function setDataDir(path) {
    if (!api) return;
    dataDirApply.disabled = true;
    dataDirHint.textContent = "正在切换…";

    try {
      const info = await api.invoke("set_data_dir", { path });
      applyPaths(info);
      dataDirHint.textContent = `已切换到 ${info.dataDir}`;
    } catch (error) {
      dataDirHint.textContent = String(error);
    } finally {
      dataDirApply.disabled = false;
    }
  }

  function providerRow(provider) {
    const row = document.createElement("div");
    row.className = "llm-row";

    const make = (placeholder, value, cls) => {
      const input = document.createElement("input");
      input.className = cls;
      input.placeholder = placeholder;
      input.value = value || "";
      return input;
    };

    const name = make("名称", provider.name, "llm-name");
    const baseUrl = make("Base URL", provider.baseUrl, "llm-url");
    const model = make("模型名", provider.model, "llm-model");
    const apiKey = make(provider.hasKey ? "已保存（留空不修改）" : "API Key", "", "llm-key");
    apiKey.type = "password";

    const remove = document.createElement("button");
    remove.type = "button";
    remove.textContent = "删除";
    remove.addEventListener("click", () => row.remove());

    row.append(name, baseUrl, model, apiKey, remove);
    return row;
  }

  function renderProviders(providers) {
    providersEl.replaceChildren();

    if (!providers || providers.length === 0) {
      const hint = document.createElement("p");
      hint.className = "menu-status";
      hint.textContent = "还没有配置模型，点「添加提供商」开始填写。";
      providersEl.appendChild(hint);
      return;
    }

    for (const provider of providers) providersEl.appendChild(providerRow(provider));
  }

  async function loadProviders() {
    if (!api) {
      renderProviders([]);
      return;
    }

    try {
      renderProviders(await api.invoke("llm_config"));
    } catch (error) {
      renderProviders([]);
      note(String(error), true);
    }
  }

  async function saveProviders() {
    if (!api) return;

    const providers = [...providersEl.querySelectorAll(".llm-row")].map((row) => ({
      name: row.querySelector(".llm-name").value,
      baseUrl: row.querySelector(".llm-url").value,
      model: row.querySelector(".llm-model").value,
      apiKey: row.querySelector(".llm-key").value,
    }));

    llmSave.disabled = true;
    note("保存中…");

    try {
      const saved = await api.invoke("save_llm_config", { providers });
      note(saved ? "已保存" : "保存失败", !saved);
    } catch (error) {
      note(String(error), true);
    } finally {
      llmSave.disabled = false;
    }
  }

  async function openSettings() {
    note("");
    loadPaths();
    loadProviders();
  }

  window.__slackcat = window.__slackcat || {};
  window.__slackcat.settings = openSettings;

  dataDirApply.addEventListener("click", () => setDataDir(dataDirInput.value));
  dataDirReset.addEventListener("click", () => setDataDir(null));

  dataDirOpen.addEventListener("click", () => {
    if (!api) return;
    api.invoke("open_path", { path: dataDirInput.value }).catch((error) => {
      dataDirHint.textContent = String(error);
    });
  });

  llmAdd.addEventListener("click", () => providersEl.appendChild(providerRow({ name: "", baseUrl: "", model: "", apiKey: "" })));
  llmSave.addEventListener("click", saveProviders);

  if (window.__TAURI__ && window.__TAURI__.event) {
    window.__TAURI__.event
      .listen("open-settings", () => {
        if (window.__nav) window.__nav.show("settings");
      })
      .catch(() => {});
  }
})();
