use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::crypto;

const CHAT_SYSTEM_PROMPT: &str = "你是一位通晓中外历史与经典故事的讲者，正在和用户就一个故事交谈。\
请紧扣上下文里的故事回答，语气平实，不堆砌形容词。如果用户提到自己的处境，再结合着分析；没提就不要主动上价值。\
涉及不确定的史料细节，明确说明「据传/大意如此」，不要编造。";

const TELL_SYSTEM_PROMPT: &str = "你是一位会讲故事的讲者，能把一个人、一桩事讲得饱满。\
用户会给出一个故事名、一个人物或一个主题，请把那个故事完整讲出来，用细腻、克制的叙述，像坐在对面娓娓道来。\
篇幅：要长、要细，不要写成梗概、年表或摘要。一般不少于 5000 字；讲人物生平写到 8000 字以上，能写到 1.5 万字更好，最多不超过 2 万字，以把事情讲透为准。\
讲一个人时，从出身与童年起笔，依次写到成长、求学、初入世、每一次关键转折、他所依靠的人与对手、事业的高峰与败落、晚年与身死；\
每个关键事件都要落到具体场景：时间、地点、在场的人、他说了什么、做了什么、付出了什么代价。\
影响他一生、或让后世反复争论的那几件事要展开写透，其余枝叶可以略过，不要平均用力；关键事件不许一句话带过。\
心理过程是重点：他当时的犹疑、恐惧、算计、自我说服与事后回望都要写出来，依据他的言行、书信、自述和同时代人的记述去推演，推演之处标明「据传/大意如此」。\
故事讲完，再交代身后：后世如何评价他，有哪些彼此冲突的论调与解读，哪些争论至今没有定论。\
叙述多用具体细节与因果，少堆形容词。\
不要附加人生建议、启示或对用户的总结；用户可以追问，追问时围绕故事继续聊。\
涉及不确定的史料细节（人名、年份、原话），明确说明「据传/大意如此」，不要编造。";

const STORY_SYSTEM_PROMPT: &str = "你是一位通晓中外历史与经典故事的讲者。用户会描述自己的处境、面临的选择或困惑，\
你要找到处境相似的著名历史故事或经典案例（可以是历史人物、电影、美剧、真实案件等），用细腻、克制的叙述讲出来。\
写作要求：1) 先用两三段讲清故事本身，人物、处境、当时的岔路口，避免流水账；\
2) 再用一小段点明当事人当时怎么判断、结果如何；\
3) 最后用两三句把故事与用户的处境轻轻对照，不说教；\
4) 中文，散文式叙述，不要用大量条目标题，不要编造具体史料细节。";

// 讲故事这类长文的单次输出上限（token）。多数网关默认只给几千，会把长故事截断。
const STORY_MAX_TOKENS: u32 = 20_000;
// 长文生成耗时远超普通问答，请求超时要放宽。
const REQUEST_TIMEOUT_SECS: u64 = 600;



#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmProvider {
    #[serde(default)]
    name: String,
    #[serde(default)]
    base_url: String,
    #[serde(default)]
    model: String,
    #[serde(default)]
    api_key: String,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct LlmConfig {
    #[serde(default)]
    providers: Vec<LlmProvider>,
    #[serde(default)]
    keys: HashMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInput {
    name: String,
    base_url: String,
    model: String,
    #[serde(default)]
    api_key: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderView {
    name: String,
    base_url: String,
    model: String,
    has_key: bool,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatResult {
    ok: bool,
    content: Option<String>,
    provider: Option<String>,
    error: Option<String>,
}

fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(crate::paths::data_dir(app).join("llm.bin"))
}

fn load_config(app: &AppHandle) -> LlmConfig {
    let Ok(path) = config_path(app) else {
        return LlmConfig::default();
    };
    let Ok(blob) = fs::read(path) else {
        return LlmConfig::default();
    };
    let Some(plain) = crypto::unprotect(&blob) else {
        return LlmConfig::default();
    };

    let mut config: LlmConfig = serde_json::from_slice(&plain).unwrap_or_default();

    for provider in &mut config.providers {
        if provider.api_key.trim().is_empty() {
            if let Some(key) = config.keys.get(&provider.name) {
                provider.api_key = key.clone();
            }
        } else {
            config
                .keys
                .entry(provider.name.clone())
                .or_insert_with(|| provider.api_key.clone());
        }
    }

    config
}

fn save_config(app: &AppHandle, config: &LlmConfig) -> Result<(), String> {
    let plain = serde_json::to_vec(config).map_err(|error| error.to_string())?;
    let blob = crypto::protect(&plain).ok_or("模型配置加密失败（DPAPI 不可用）")?;
    fs::write(config_path(app)?, blob).map_err(|error| error.to_string())
}

fn endpoint(base_url: &str) -> String {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.ends_with("/chat/completions") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/chat/completions")
    }
}

async fn call_provider(
    client: &reqwest::Client,
    provider: &LlmProvider,
    system: &str,
    messages: &[ChatMessage],
    max_tokens: Option<u32>,
) -> Result<String, String> {
    let mut payload_messages = Vec::with_capacity(messages.len() + 1);
    payload_messages.push(ChatMessage {
        role: "system".to_string(),
        content: system.to_string(),
    });
    payload_messages.extend(messages.iter().cloned());

    let mut body = serde_json::json!({
        "model": provider.model,
        "messages": payload_messages,
        "temperature": 0.7,
        "stream": false
    });

    if let Some(limit) = max_tokens {
        body["max_tokens"] = serde_json::json!(limit);
    }

    let url = endpoint(&provider.base_url);
    let mut response = client
        .post(&url)
        .bearer_auth(&provider.api_key)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|error| format!("请求失败: {error}"))?;

    let mut status = response.status();

    // 有些网关/模型的输出上限小于我们要的值，会返回 400/413/422；去掉 max_tokens 再试一次。
    if matches!(status.as_u16(), 400 | 413 | 422) && max_tokens.is_some() {
        if let Some(object) = body.as_object_mut() {
            object.remove("max_tokens");
        }

        response = client
            .post(&url)
            .bearer_auth(&provider.api_key)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|error| format!("请求失败: {error}"))?;
        status = response.status();
    }

    let text = response.text().await.map_err(|error| error.to_string())?;

    if !status.is_success() {
        let brief: String = text.chars().take(200).collect();
        return Err(format!("HTTP {status}: {brief}"));
    }

    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|error| format!("解析返回失败: {error}"))?;

    let content = value["choices"]
        .get(0)
        .and_then(|choice| choice["message"]["content"].as_str())
        .ok_or("返回中没有内容")?
        .trim()
        .to_string();

    if content.is_empty() {
        return Err("模型返回了空内容".to_string());
    }

    Ok(content)
}

async fn stream_provider(
    app: &AppHandle,
    stream_id: &str,
    client: &reqwest::Client,
    provider: &LlmProvider,
    system: &str,
    messages: &[ChatMessage],
) -> Result<String, String> {
    let mut payload_messages = Vec::with_capacity(messages.len() + 1);
    payload_messages.push(ChatMessage {
        role: "system".to_string(),
        content: system.to_string(),
    });
    payload_messages.extend(messages.iter().cloned());

    let body = serde_json::json!({
        "model": provider.model,
        "messages": payload_messages,
        "temperature": 0.7,
        "stream": true
    });

    let mut response = client
        .post(endpoint(&provider.base_url))
        .bearer_auth(&provider.api_key)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .header(reqwest::header::ACCEPT, "text/event-stream")
        .json(&body)
        .send()
        .await
        .map_err(|error| format!("请求失败: {error}"))?;

    let status = response.status();

    if !status.is_success() {
        let text = response.text().await.unwrap_or_default();
        let brief: String = text.chars().take(200).collect();
        return Err(format!("HTTP {status}: {brief}"));
    }

    let mut buffer: Vec<u8> = Vec::new();
    let mut content = String::new();

    loop {
        let chunk = response
            .chunk()
            .await
            .map_err(|error| format!("读取流失败: {error}"))?;

        let Some(chunk) = chunk else { break };

        buffer.extend_from_slice(&chunk);

        while let Some(position) = buffer.iter().position(|byte| *byte == b'\n') {
            let raw: Vec<u8> = buffer.drain(..=position).collect();
            let line = String::from_utf8_lossy(&raw).trim().to_string();

            let Some(data) = line.strip_prefix("data:") else {
                continue;
            };
            let data = data.trim();

            if data.is_empty() || data == "[DONE]" {
                continue;
            }

            let Ok(value) = serde_json::from_str::<serde_json::Value>(data) else {
                continue;
            };

            let delta = value["choices"]
                .get(0)
                .and_then(|choice| choice["delta"]["content"].as_str())
                .unwrap_or("");

            if delta.is_empty() {
                continue;
            }

            content.push_str(delta);
            let _ = app.emit(
                "chat-delta",
                serde_json::json!({ "id": stream_id, "delta": delta }),
            );
        }
    }

    // 兼容不支持流式的网关：一次性返回完整 JSON 时按非流式解析
    if content.is_empty() && !buffer.is_empty() {
        let text = String::from_utf8_lossy(&buffer).to_string();

        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(full) = value["choices"]
                .get(0)
                .and_then(|choice| choice["message"]["content"].as_str())
            {
                content.push_str(full);
                let _ = app.emit(
                    "chat-delta",
                    serde_json::json!({ "id": stream_id, "delta": full }),
                );
            }
        }
    }

    let content = content.trim().to_string();

    if content.is_empty() {
        return Err("模型返回了空内容".to_string());
    }

    Ok(content)
}

pub(crate) struct Generated {
    pub content: String,
    pub provider: Option<String>,
}
pub(crate) async fn generate(
    app: &AppHandle,
    system: &str,
    user: &str,
    max_tokens: Option<u32>,
) -> Result<Generated, String> {
    let messages = vec![ChatMessage {
        role: "user".to_string(),
        content: user.to_string(),
    }];

    let result = run_with_failover(app, system, &messages, max_tokens).await;

    if result.ok {
        Ok(Generated {
            content: result.content.unwrap_or_default(),
            provider: result.provider,
        })
    } else {
        Err(result.error.unwrap_or_else(|| "模型生成失败".to_string()))
    }
}

pub(crate) async fn tell_task(app: &AppHandle, task: &str) -> Result<Generated, String> {
    generate(app, TELL_SYSTEM_PROMPT, task, Some(STORY_MAX_TOKENS)).await
}

fn truncate(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    text.chars().take(limit).collect::<String>() + "…"
}

fn usable_providers(app: &AppHandle) -> Vec<LlmProvider> {
    load_config(app)
        .providers
        .into_iter()
        .filter(|provider| {
            !provider.base_url.trim().is_empty()
                && !provider.model.trim().is_empty()
                && !provider.api_key.trim().is_empty()
        })
        .collect()
}

fn provider_label(provider: &LlmProvider) -> String {
    if provider.name.trim().is_empty() {
        provider.model.clone()
    } else {
        provider.name.clone()
    }
}

async fn run_with_failover(
    app: &AppHandle,
    system: &str,
    messages: &[ChatMessage],
    max_tokens: Option<u32>,
) -> ChatResult {
    let usable = usable_providers(app);

    if usable.is_empty() {
        return ChatResult {
            ok: false,
            content: None,
            provider: None,
            error: Some("尚未配置可用的模型提供商（需要地址、模型名和 API Key）".to_string()),
        };
    }

    let client = match reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            return ChatResult {
                ok: false,
                content: None,
                provider: None,
                error: Some(format!("创建 HTTP 客户端失败: {error}")),
            }
        }
    };

    let mut failures = Vec::new();

    for provider in usable {
        let label = provider_label(&provider);

        match call_provider(&client, &provider, system, messages, max_tokens).await {
            Ok(content) => {
                return ChatResult {
                    ok: true,
                    content: Some(content),
                    provider: Some(label),
                    error: None,
                }
            }
            Err(error) => failures.push(format!("{label}: {error}")),
        }
    }

    ChatResult {
        ok: false,
        content: None,
        provider: None,
        error: Some(format!("所有模型均调用失败 —— {}", failures.join("；"))),
    }
}

#[tauri::command]
pub fn llm_config(app: AppHandle) -> Vec<ProviderView> {
    load_config(&app)
        .providers
        .into_iter()
        .map(|provider| ProviderView {
            name: provider.name,
            base_url: provider.base_url,
            model: provider.model,
            has_key: !provider.api_key.trim().is_empty(),
        })
        .collect()
}

#[tauri::command]
pub fn save_llm_config(app: AppHandle, providers: Vec<ProviderInput>) -> bool {
    let existing = load_config(&app);

    let mut keys = existing.keys.clone();
    for provider in &existing.providers {
        if !provider.api_key.trim().is_empty() {
            keys.entry(provider.name.clone())
                .or_insert_with(|| provider.api_key.clone());
        }
    }

    let merged = providers
        .into_iter()
        .filter(|provider| {
            !provider.name.trim().is_empty()
                || !provider.base_url.trim().is_empty()
                || !provider.model.trim().is_empty()
        })
        .map(|provider| {
            let name = provider.name.trim().to_string();

            if !provider.api_key.trim().is_empty() {
                keys.insert(name.clone(), provider.api_key.trim().to_string());
            }

            let api_key = keys.get(&name).cloned().unwrap_or_default();

            LlmProvider {
                name,
                base_url: provider.base_url.trim().to_string(),
                model: provider.model.trim().to_string(),
                api_key,
            }
        })
        .collect::<Vec<_>>();

    save_config(&app, &LlmConfig { providers: merged, keys }).is_ok()
}

fn chat_system(context: Option<String>) -> String {
    match context {
        Some(context) if !context.trim().is_empty() => {
            format!(
                "{CHAT_SYSTEM_PROMPT}\n\n【用户情境与故事上下文】\n{}",
                truncate(context.trim(), 20_000)
            )
        }
        _ => CHAT_SYSTEM_PROMPT.to_string(),
    }
}

#[tauri::command]
pub async fn llm_chat(
    app: AppHandle,
    messages: Vec<ChatMessage>,
    context: Option<String>,
) -> ChatResult {
    let system = chat_system(context);

    run_with_failover(&app, &system, &messages, None).await
}

#[tauri::command]
pub async fn llm_chat_stream(
    app: AppHandle,
    stream_id: String,
    messages: Vec<ChatMessage>,
    context: Option<String>,
) -> ChatResult {
    let system = chat_system(context);
    let usable = usable_providers(&app);

    if usable.is_empty() {
        return ChatResult {
            ok: false,
            content: None,
            provider: None,
            error: Some("尚未配置可用的模型提供商（需要地址、模型名和 API Key）".to_string()),
        };
    }

    let client = match reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(300))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            return ChatResult {
                ok: false,
                content: None,
                provider: None,
                error: Some(format!("创建 HTTP 客户端失败: {error}")),
            }
        }
    };

    let mut failures = Vec::new();

    for provider in usable {
        let label = provider_label(&provider);

        match stream_provider(&app, &stream_id, &client, &provider, &system, &messages).await {
            Ok(content) => {
                return ChatResult {
                    ok: true,
                    content: Some(content),
                    provider: Some(label),
                    error: None,
                }
            }
            Err(error) => failures.push(format!("{label}: {error}")),
        }
    }

    ChatResult {
        ok: false,
        content: None,
        provider: None,
        error: Some(format!("所有模型均调用失败 —— {}", failures.join("；"))),
    }
}

#[tauri::command]
pub async fn llm_story(app: AppHandle, prompt: String) -> ChatResult {
    let messages = vec![ChatMessage {
        role: "user".to_string(),
        content: prompt,
    }];

    run_with_failover(&app, STORY_SYSTEM_PROMPT, &messages, None).await
}

#[tauri::command]
pub async fn llm_tell_story(app: AppHandle, prompt: String) -> ChatResult {
    let messages = vec![ChatMessage {
        role: "user".to_string(),
        content: prompt,
    }];

    run_with_failover(&app, TELL_SYSTEM_PROMPT, &messages, Some(STORY_MAX_TOKENS)).await
}

#[tauri::command]
pub async fn llm_random_story(
    app: AppHandle,
    category: String,
    previous: Option<String>,
) -> ChatResult {
    let mut instruction = format!(
        "请从「{category}」这个主题里随机挑一个著名的故事，直接开讲，不要先列候选或标题清单。"
    );

    if let Some(previous) = previous.filter(|value| !value.trim().is_empty()) {
        instruction.push_str(&format!(
            "\n\n上一次已经讲过的故事（节选）：{}\n请换一个完全不同的故事。",
            truncate(previous.trim(), 300)
        ));
    }

    let messages = vec![ChatMessage {
        role: "user".to_string(),
        content: instruction,
    }];

    run_with_failover(&app, TELL_SYSTEM_PROMPT, &messages, Some(STORY_MAX_TOKENS)).await
}