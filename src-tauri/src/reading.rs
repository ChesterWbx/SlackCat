use std::collections::{HashMap, HashSet};
use std::fs;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::Value;
use tauri::AppHandle;

use crate::paths;

/// 阅读词典常驻内存；缓存以文件路径为键，切换数据目录后自动重新加载。
static DICT: Mutex<Option<(String, Dict)>> = Mutex::new(None);

struct Dict {
    words: HashMap<String, Value>,
    by_len: HashMap<usize, Vec<String>>,
}

/// 常见不规则变化（屈折形 → 原形）
const IRREGULAR: &[(&str, &str)] = &[
    ("was", "be"), ("were", "be"), ("been", "be"), ("is", "be"), ("are", "be"), ("am", "be"),
    ("has", "have"), ("had", "have"), ("does", "do"), ("did", "do"), ("done", "do"),
    ("went", "go"), ("gone", "go"), ("made", "make"), ("took", "take"), ("taken", "take"),
    ("came", "come"), ("saw", "see"), ("seen", "see"), ("knew", "know"), ("known", "know"),
    ("got", "get"), ("gave", "give"), ("given", "give"), ("found", "find"), ("thought", "think"),
    ("said", "say"), ("told", "tell"), ("became", "become"), ("left", "leave"), ("felt", "feel"),
    ("brought", "bring"), ("began", "begin"), ("begun", "begin"), ("kept", "keep"),
    ("held", "hold"), ("wrote", "write"), ("written", "write"), ("stood", "stand"),
    ("heard", "hear"), ("meant", "mean"), ("met", "meet"), ("ran", "run"), ("paid", "pay"),
    ("sat", "sit"), ("spoke", "speak"), ("spoken", "speak"), ("led", "lead"), ("grew", "grow"),
    ("grown", "grow"), ("lost", "lose"), ("fell", "fall"), ("fallen", "fall"), ("sent", "send"),
    ("built", "build"), ("understood", "understand"), ("drew", "draw"), ("drawn", "draw"),
    ("broke", "break"), ("broken", "break"), ("spent", "spend"), ("rose", "rise"),
    ("risen", "rise"), ("drove", "drive"), ("driven", "drive"), ("bought", "buy"),
    ("wore", "wear"), ("worn", "wear"), ("chose", "choose"), ("chosen", "choose"),
    ("sought", "seek"), ("threw", "throw"), ("thrown", "throw"), ("caught", "catch"),
    ("dealt", "deal"), ("won", "win"), ("forgot", "forget"), ("forgotten", "forget"),
    ("ate", "eat"), ("eaten", "eat"), ("taught", "teach"), ("sold", "sell"), ("fought", "fight"),
    ("shook", "shake"), ("shaken", "shake"), ("rode", "ride"), ("ridden", "ride"),
    ("fed", "feed"), ("sang", "sing"), ("sung", "sing"), ("hid", "hide"), ("hidden", "hide"),
    ("struck", "strike"), ("stuck", "stick"), ("hung", "hang"), ("swam", "swim"),
    ("swum", "swim"), ("flew", "fly"), ("flown", "fly"), ("slept", "sleep"), ("woke", "wake"),
    ("bore", "bear"), ("borne", "bear"), ("beaten", "beat"), ("bent", "bend"), ("bit", "bite"),
    ("blew", "blow"), ("blown", "blow"), ("dug", "dig"), ("froze", "freeze"),
    ("frozen", "freeze"), ("laid", "lay"), ("lent", "lend"), ("lit", "light"), ("rang", "ring"),
    ("shot", "shoot"), ("sank", "sink"), ("slid", "slide"), ("spread", "spread"),
    ("stole", "steal"), ("stolen", "steal"), ("swept", "sweep"), ("tore", "tear"),
    ("torn", "tear"), ("wound", "wind"),
    ("children", "child"), ("men", "man"), ("women", "woman"), ("people", "person"),
    ("feet", "foot"), ("teeth", "tooth"), ("mice", "mouse"), ("geese", "goose"),
    ("phenomena", "phenomenon"), ("criteria", "criterion"), ("analyses", "analysis"),
    ("crises", "crisis"), ("theses", "thesis"), ("media", "medium"), ("bacteria", "bacterium"),
    ("knives", "knife"), ("wolves", "wolf"), ("lives", "life"), ("halves", "half"),
    ("leaves", "leaf"), ("shelves", "shelf"), ("thieves", "thief"),
];

#[derive(Serialize)]
pub struct LookupExample {
    en: String,
    zh: String,
}

#[derive(Serialize)]
pub struct LookupEntry {
    word: String,
    base: String,
    approx: bool,
    phonetic: String,
    pos: String,
    meaning: String,
    examples: Vec<LookupExample>,
}

fn data_file(app: &AppHandle, name: &str) -> std::path::PathBuf {
    paths::data_dir(app).join(name)
}

fn load_dict(path: &std::path::Path) -> Result<Dict, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("读取阅读词典失败（{}）：{error}", path.to_string_lossy()))?;
    let data: Value = serde_json::from_str(&text)
        .map_err(|error| format!("解析阅读词典失败：{error}"))?;

    let mut words = HashMap::new();
    if let Some(Value::Object(map)) = data.get("words") {
        for (key, value) in map {
            words.insert(key.to_lowercase(), value.clone());
        }
    }

    let mut by_len: HashMap<usize, Vec<String>> = HashMap::new();
    for key in words.keys() {
        by_len.entry(key.chars().count()).or_default().push(key.clone());
    }

    Ok(Dict { words, by_len })
}

fn with_dict<T>(app: &AppHandle, f: impl FnOnce(&Dict) -> T) -> Result<T, String> {
    let path = data_file(app, "reading_dict.json");
    let path_key = path.to_string_lossy().to_string();

    let mut guard = DICT.lock().map_err(|error| error.to_string())?;
    let stale = match guard.as_ref() {
        Some((cached, _)) => cached != &path_key,
        None => true,
    };

    if stale {
        let dict = load_dict(&path)?;
        *guard = Some((path_key, dict));
    }

    let (_, dict) = guard.as_ref().expect("dict loaded");
    Ok(f(dict))
}

/// 一步词形还原：不规整表 + 常见后缀。
fn one_step(word: &str) -> Vec<String> {
    let mut out = Vec::new();

    if let Some((_, base)) = IRREGULAR.iter().find(|(inflected, _)| *inflected == word) {
        out.push((*base).to_string());
    }

    for suffix in ["'s", "’s"] {
        if let Some(stem) = word.strip_suffix(suffix) {
            if stem.chars().count() >= 3 {
                out.push(stem.to_string());
            }
        }
    }

    let rules: [(&str, &str); 13] = [
        ("ies", "y"), ("ied", "y"), ("ier", "y"), ("iest", "y"), ("ily", "y"),
        ("ves", "f"), ("ves", "fe"), ("es", ""), ("ed", ""), ("ing", ""),
        ("er", ""), ("est", ""), ("s", ""),
    ];

    for (suffix, replacement) in rules {
        let Some(stem) = word.strip_suffix(suffix) else {
            continue;
        };
        if stem.chars().count() < 3 {
            continue;
        }

        out.push(format!("{stem}{replacement}"));

        let chars: Vec<char> = stem.chars().collect();
        let double = chars.len() >= 2 && chars[chars.len() - 1] == chars[chars.len() - 2];
        if double {
            let short: String = chars[..chars.len() - 1].iter().collect();
            out.push(format!("{short}{replacement}"));
        }

        if matches!(suffix, "ing" | "ed" | "er" | "est") {
            out.push(format!("{stem}e"));
            if double {
                let short: String = chars[..chars.len() - 1].iter().collect();
                out.push(format!("{short}e"));
            }
        }
    }

    let mut seen = HashSet::new();
    out.retain(|item| item.chars().count() >= 2 && seen.insert(item.clone()));
    out
}

/// 逐层展开候选原形（researchers → researcher → research）。
fn base_forms(word: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    let mut queue = vec![word.to_string()];

    for _ in 0..3 {
        let mut next = Vec::new();
        for item in queue {
            if !seen.insert(item.clone()) {
                continue;
            }
            for candidate in one_step(&item) {
                if !seen.contains(&candidate) {
                    next.push(candidate);
                }
            }
            result.push(item);
        }
        if next.is_empty() {
            break;
        }
        queue = next;
    }

    result
}

fn within_one_edit(a: &str, b: &str) -> bool {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();

    if a.len().abs_diff(b.len()) > 1 {
        return false;
    }

    let (mut i, mut j, mut diff) = (0usize, 0usize, 0usize);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            i += 1;
            j += 1;
            continue;
        }
        diff += 1;
        if diff > 1 {
            return false;
        }
        if a.len() > b.len() {
            i += 1;
        } else if a.len() < b.len() {
            j += 1;
        } else {
            i += 1;
            j += 1;
        }
    }

    diff + (a.len() - i) + (b.len() - j) <= 1
}

/// 命中返回 (词典原形, 是否近似匹配)。
fn resolve(dict: &Dict, surface: &str) -> Option<(String, bool)> {
    let word = surface.trim().to_lowercase();
    if word.chars().count() < 2 {
        return None;
    }

    if dict.words.contains_key(&word) {
        return Some((word, false));
    }

    for candidate in base_forms(&word).into_iter().skip(1) {
        if dict.words.contains_key(&candidate) {
            return Some((candidate, false));
        }
    }

    // 词形对不上时再做一次编辑距离 1 的近似匹配，只在唯一候选时采纳
    let len = word.chars().count();
    let mut hits: Vec<String> = Vec::new();
    for probe in [len.saturating_sub(1), len, len + 1] {
        if let Some(list) = dict.by_len.get(&probe) {
            for key in list {
                if within_one_edit(&word, key) {
                    hits.push(key.clone());
                    if hits.len() > 1 {
                        return None;
                    }
                }
            }
        }
    }

    if hits.len() == 1 {
        return Some((hits.remove(0), true));
    }

    None
}

/// 返回 12 篇文章（正文段落 + 分组题目 + 答案）。
#[tauri::command]
pub fn reading_list(app: AppHandle) -> Result<Value, String> {
    let path = data_file(&app, "reading.json");
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("读取阅读数据失败（{}）：{error}", path.to_string_lossy()))?;

    let data: Value =
        serde_json::from_str(&text).map_err(|error| format!("解析阅读数据失败：{error}"))?;

    Ok(data
        .get("passages")
        .cloned()
        .unwrap_or_else(|| Value::Array(Vec::new())))
}

/// 批量解析：正文里哪些词能在词典里查到（返回 词面 → 原形）。
#[tauri::command]
pub fn reading_resolve(app: AppHandle, words: Vec<String>) -> Result<HashMap<String, String>, String> {
    with_dict(&app, |dict| {
        let mut map = HashMap::new();
        for word in words {
            if let Some((base, _)) = resolve(dict, &word) {
                map.insert(word.trim().to_lowercase(), base);
            }
        }
        map
    })
}

fn text_of(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// 点词查询：命中返回释义，未命中返回 null。
#[tauri::command]
pub fn reading_lookup(app: AppHandle, word: String) -> Result<Value, String> {
    let surface = word.trim().to_string();
    if surface.chars().count() < 2 {
        return Ok(Value::Null);
    }

    let found = with_dict(&app, |dict| resolve(dict, &surface))?;
    let Some((base, approx)) = found else {
        return Ok(Value::Null);
    };

    let entry = with_dict(&app, |dict| dict.words.get(&base).cloned())?;
    let Some(entry) = entry else {
        return Ok(Value::Null);
    };

    let mut pos = Vec::new();
    let mut meaning = Vec::new();

    if let Some(Value::Array(meanings)) = entry.get("mean") {
        for item in meanings {
            let part = text_of(item, "pos");
            let cn = text_of(item, "cn");
            if !part.is_empty() && !pos.iter().any(|seen| seen == &part) {
                pos.push(part);
            }
            if !cn.is_empty() && !meaning.contains(&cn) {
                meaning.push(cn);
            }
        }
    }

    let mut examples = Vec::new();
    if let Some(Value::Array(items)) = entry.get("ex") {
        for item in items.iter().take(2) {
            let en = text_of(item, "en");
            if en.is_empty() {
                continue;
            }
            examples.push(LookupExample {
                en,
                zh: text_of(item, "zh"),
            });
        }
    }

    let phonetic = {
        let uk = text_of(&entry, "uk");
        if uk.is_empty() {
            text_of(&entry, "us")
        } else {
            uk
        }
    };

    Ok(serde_json::to_value(LookupEntry {
        word: surface,
        base,
        approx,
        phonetic,
        pos: pos.join(" / "),
        meaning: meaning.join("；"),
        examples,
    })
    .map_err(|error| error.to_string())?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn demo_dict() -> Dict {
        let mut words = HashMap::new();
        for key in ["research", "use", "city", "study", "be", "make"] {
            words.insert(
                key.to_string(),
                json!({ "mean": [{ "pos": "n.", "cn": "测试" }] }),
            );
        }
        let mut by_len: HashMap<usize, Vec<String>> = HashMap::new();
        for key in words.keys() {
            by_len.entry(key.chars().count()).or_default().push(key.clone());
        }
        Dict { words, by_len }
    }

    #[test]
    fn resolves_inflections() {
        let dict = demo_dict();
        assert_eq!(resolve(&dict, "researchers"), Some(("research".to_string(), false)));
        assert_eq!(resolve(&dict, "studying"), Some(("study".to_string(), false)));
        assert_eq!(resolve(&dict, "cities"), Some(("city".to_string(), false)));
        assert_eq!(resolve(&dict, "was"), Some(("be".to_string(), false)));
        assert_eq!(resolve(&dict, "research"), Some(("research".to_string(), false)));
    }

    #[test]
    fn unknown_word_returns_none() {
        let dict = demo_dict();
        assert_eq!(resolve(&dict, "zzzz"), None);
    }

    #[test]
    fn approximate_match_is_flagged() {
        let dict = demo_dict();
        assert_eq!(resolve(&dict, "citi"), Some(("city".to_string(), true)));
    }
}
