use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::crypto;

const HOT_URL: &str = "https://www.zhihu.com/api/v3/feed/topstory/hot-lists/total?limit=20";
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/128.0 Safari/537.36";

#[derive(Serialize, Deserialize)]
struct StoredCookie {
    cookie: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct HotItem {
    rank: usize,
    title: String,
    heat: String,
    url: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HotList {
    ok: bool,
    items: Vec<HotItem>,
    fetched_at: Option<u64>,
    error: Option<String>,
}

fn config_dir(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(crate::paths::data_dir(app))
}

fn cookie_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(config_dir(app)?.join("zhihu.bin"))
}

fn legacy_cookie_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(config_dir(app)?.join("zhihu-cookie.txt"))
}

fn save_cookie(app: &AppHandle, cookie: &str) -> Result<(), String> {
    let plain = serde_json::to_vec(&StoredCookie {
        cookie: cookie.to_string(),
    })
    .map_err(|error| error.to_string())?;
    let blob = crypto::protect(&plain).ok_or("Cookie 加密失败（DPAPI 不可用）")?;
    fs::write(cookie_path(app)?, blob).map_err(|error| error.to_string())
}

fn load_cookie(app: &AppHandle) -> Option<String> {
    let path = cookie_path(app).ok()?;

    if let Ok(blob) = fs::read(&path) {
        if let Some(plain) = crypto::unprotect(&blob) {
            if let Ok(stored) = serde_json::from_slice::<StoredCookie>(&plain) {
                return Some(stored.cookie);
            }
        }
    }

    let legacy = legacy_cookie_path(app).ok()?;
    let text = fs::read_to_string(legacy).ok()?;
    let cookie = text.trim().to_string();

    if cookie.is_empty() {
        return None;
    }

    if save_cookie(app, &cookie).is_ok() {
        if let Ok(path) = legacy_cookie_path(app) {
            let _ = fs::remove_file(path);
        }
    }

    Some(cookie)
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or_default()
}

fn question_url(target_url: &str) -> String {
    let path = target_url
        .split("//")
        .nth(1)
        .and_then(|rest| rest.split_once('/'))
        .map(|(_, path)| path.trim_start_matches('/'))
        .unwrap_or_default();

    if let Some(id) = path.strip_prefix("questions/") {
        return format!("https://www.zhihu.com/question/{id}");
    }

    if path.is_empty() {
        return "https://www.zhihu.com/hot".to_string();
    }

    format!("https://www.zhihu.com/{path}")
}

fn parse_items(body: &str) -> Result<Vec<HotItem>, String> {
    let value: serde_json::Value =
        serde_json::from_str(body).map_err(|error| format!("解析返回失败: {error}"))?;

    let list = value["data"].as_array().ok_or("返回中没有热榜数据")?;

    let items = list
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            let title = entry["target"]["title"].as_str()?;
            Some(HotItem {
                rank: index + 1,
                title: title.to_string(),
                heat: entry["detail_text"].as_str().unwrap_or_default().to_string(),
                url: question_url(entry["target"]["url"].as_str().unwrap_or_default()),
            })
        })
        .collect::<Vec<_>>();

    if items.is_empty() {
        return Err("热榜数据为空".to_string());
    }

    Ok(items)
}

fn normalize_cookie(input: &str) -> String {
    let trimmed = input.trim().trim_matches('"').trim();

    if trimmed.is_empty() {
        return String::new();
    }

    if trimmed.contains('=') {
        return trimmed.to_string();
    }

    format!("z_c0={trimmed}")
}

fn merge_cookie(current: &str, fresh: &[String]) -> String {
    let mut pairs: Vec<(String, String)> = current
        .split(';')
        .filter_map(|part| {
            let (name, value) = part.trim().split_once('=')?;
            Some((name.trim().to_string(), value.trim().to_string()))
        })
        .collect();

    for cookie in fresh {
        let Some((name, value)) = cookie.split_once('=') else {
            continue;
        };
        let name = name.trim().to_string();
        pairs.retain(|(existing, _)| existing != &name);
        pairs.push((name, value.trim().to_string()));
    }

    pairs
        .into_iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join("; ")
}

fn cookie_expiry(cookie: &str) -> Option<u64> {
    let index = cookie.find("z_c0=")?;
    let rest = &cookie[index..];
    let start = rest.find("10:")? + 3;
    let digits: String = rest[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();

    digits.parse::<u64>().ok()
}

async fn fetch_hot(cookie: &str) -> Result<(Vec<HotItem>, Vec<String>), String> {
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|error| format!("创建 HTTP 客户端失败: {error}"))?;

    let response = client
        .get(HOT_URL)
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .header(reqwest::header::REFERER, "https://www.zhihu.com/hot")
        .header(reqwest::header::ACCEPT, "application/json, text/plain, */*")
        .header(reqwest::header::COOKIE, cookie)
        .send()
        .await
        .map_err(|error| format!("请求知乎热榜失败: {error}"))?;

    let status = response.status();
    let fresh = response
        .headers()
        .get_all(reqwest::header::SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .filter_map(|value| value.split(';').next())
        .map(|value| value.trim().to_string())
        .filter(|value| value.contains('='))
        .collect::<Vec<_>>();

    let body = response.text().await.map_err(|error| error.to_string())?;

    if status.as_u16() == 401 || status.as_u16() == 403 {
        return Err("知乎登录态已失效，需要重新登录".to_string());
    }

    if !status.is_success() {
        return Err(format!("知乎返回 {status}: {}", body.chars().take(120).collect::<String>()));
    }

    parse_items(&body).map(|items| (items, fresh))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ZhihuStatus {
    pub(crate) has_cookie: bool,
    pub(crate) expires_at: Option<u64>,
}

pub(crate) fn has_cookie(app: &AppHandle) -> bool {
    load_cookie(app).is_some()
}

pub(crate) fn status_for(app: &AppHandle) -> ZhihuStatus {
    let cookie = load_cookie(app);

    ZhihuStatus {
        has_cookie: cookie.is_some(),
        expires_at: cookie.as_deref().and_then(cookie_expiry),
    }
}

pub(crate) fn cookie_expiry_public(cookie: &str) -> Option<u64> {
    cookie_expiry(cookie)
}

pub(crate) fn store_cookie(app: &AppHandle, cookie: &str) -> Result<(), String> {
    let normalized = normalize_cookie(cookie);
    if normalized.is_empty() {
        return Err("Cookie 为空".to_string());
    }
    save_cookie(app, &normalized)
}

#[tauri::command]
pub fn zhihu_status(app: AppHandle) -> ZhihuStatus {
    let cookie = load_cookie(&app);

    ZhihuStatus {
        has_cookie: cookie.is_some(),
        expires_at: cookie.as_deref().and_then(cookie_expiry),
    }
}

#[tauri::command]
pub fn save_zhihu_cookie(app: AppHandle, cookie: String) -> bool {
    let normalized = normalize_cookie(&cookie);
    if normalized.is_empty() {
        return false;
    }
    save_cookie(&app, &normalized).is_ok()
}

#[tauri::command]
pub async fn zhihu_hot(app: AppHandle) -> HotList {
    let Some(cookie) = load_cookie(&app) else {
        return HotList {
            ok: false,
            items: Vec::new(),
            fetched_at: None,
            error: Some("尚未配置知乎 Cookie".to_string()),
        };
    };

    match fetch_hot(&cookie).await {
        Ok((items, fresh)) => {
            if !fresh.is_empty() {
                let merged = merge_cookie(&cookie, &fresh);
                let _ = save_cookie(&app, &merged);
            }

            HotList {
                ok: true,
                items,
                fetched_at: Some(now_millis()),
                error: None,
            }
        }
        Err(error) => HotList {
            ok: false,
            items: Vec::new(),
            fetched_at: None,
            error: Some(error),
        },
    }
}
