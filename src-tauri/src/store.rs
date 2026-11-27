use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::llm;
use crate::paths;

const UNREAD_TARGET: i64 = 50;
const BATCH_SIZE: usize = 10;
const MAX_ROUNDS: usize = 8;

const TITLE_SYSTEM_PROMPT: &str = "你是一位历史与影视故事的选题编辑。\
只输出 JSON 数组，不要解释，不要代码块。";

static REPLENISHING: AtomicBool = AtomicBool::new(false);

const SEEDS: [(&str, &str, &str); 20] = [
    (
        "苏轼 · 乌台诗案之后",
        "从黄州的那场雨说起",
        "讲苏轼因乌台诗案被贬黄州之后的经历，从黄州的那场雨写起，聚焦他在绝境中的选择与心境。",
    ),
    (
        "王阳明 · 龙场之夜",
        "贬到绝地，人能想通什么",
        "讲王阳明被贬贵州龙场驿的那段日子，聚焦他在绝境中的思考与龙场悟道。",
    ),
    (
        "曾国藩 · 靖港兵败",
        "投水之后，他怎么收拾残局",
        "讲曾国藩靖港兵败后投水自尽未遂，随后如何收拾残局、重整湘军。",
    ),
    (
        "张居正 · 一条鞭法",
        "一场得罪半个朝堂的改革",
        "讲张居正推行一条鞭法的过程，聚焦他面对的阻力与抉择。",
    ),
    (
        "林肯 · 内战前夜",
        "一个忧郁的人怎么做决定",
        "讲林肯在美国内战前夜的关键抉择，聚焦他的犹豫、判断与承担。",
    ),
    (
        "丘吉尔 · 1940年5月",
        "孤身面对和谈的压力",
        "讲1940年5月丘吉尔面对内阁和谈压力时的抉择与演讲。",
    ),
    (
        "《大明王朝1566》· 改稻为桑",
        "一道国策如何逼疯一省",
        "从《大明王朝1566》的改稻为桑讲起，讲清一道国策如何层层压到地方。",
    ),
    (
        "《绝命毒师》· 确诊之后",
        "一个老实人的第一次越界",
        "讲《绝命毒师》开局沃尔特确诊癌症后的选择，讲他第一次越界的过程。",
    ),
    (
        "《黑镜》· 白色圣诞",
        "科技把人困在同一天里",
        "讲《黑镜：白色圣诞》里科技与惩罚的故事，聚焦人被困境反复折磨。",
    ),
    (
        "图灵 · 最后两年",
        "天才与他的时代",
        "讲图灵生命最后两年的遭遇，聚焦他的工作、审判与时代。",
    ),
    (
        "沈从文 · 转行",
        "写不下去之后，去做什么",
        "讲沈从文在时代变动中停止写作、转向文物研究的经历。",
    ),
    (
        "白居易 · 浔阳江头",
        "被贬之后遇见琵琶女",
        "讲白居易被贬江州、浔阳江头遇见琵琶女并写下《琵琶行》的经历。",
    ),
    (
        "辛普森案 · 十二个陪审员",
        "证据之外，人心怎么动摇",
        "讲辛普森案陪审团审议的过程，聚焦证据之外的人心与判断。",
    ),
    (
        "白银案 · 追凶二十八年",
        "一个人如何熬过漫长的等待",
        "讲白银案追凶二十八年的过程，聚焦办案者与家属如何熬过漫长的等待。",
    ),
    (
        "海瑞 · 抬棺上疏",
        "把命押上去的那封奏疏",
        "讲海瑞抬棺上疏《治安疏》的经过，聚焦他把命押上去的选择。",
    ),
    (
        "玄武门 · 那一夜",
        "兄弟之间没有退路",
        "讲玄武门之变前夜李世民的抉择，聚焦兄弟之间没有退路的处境。",
    ),
    (
        "丘处机 · 万里西行",
        "一句话能劝住多少杀戮",
        "讲丘处机万里西行面见成吉思汗、劝其止杀的经历。",
    ),
    (
        "《权力的游戏》· 血色婚礼",
        "信任是怎么变成刀子的",
        "讲《权力的游戏》血色婚礼的前因后果，聚焦信任如何变成刀子。",
    ),
    (
        "文天祥 · 惶恐滩头",
        "兵败被俘之后，他为什么不肯降",
        "讲文天祥兵败被俘后的囚禁与抉择，聚焦他为什么不肯降。",
    ),
    (
        "《教父》· 医院那一夜",
        "一个人如何在暗处翻盘",
        "讲《教父》中迈克尔在医院保护父亲的夜晚，聚焦他如何在暗处翻盘。",
    ),
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoryBrief {
    pub id: i64,
    pub title: String,
    pub blurb: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoryLoad {
    pub ok: bool,
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl StoryLoad {
    fn ok(id: i64, title: String, content: String, provider: Option<String>) -> Self {
        Self {
            ok: true,
            id,
            title: Some(title),
            content: Some(content),
            provider,
            error: None,
        }
    }

    fn fail(id: i64, error: &str) -> Self {
        Self {
            ok: false,
            id,
            title: None,
            content: None,
            provider: None,
            error: Some(error.to_string()),
        }
    }
}

#[derive(Serialize)]
pub struct RelatedStory {
    pub id: i64,
    pub title: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoryCounts {
    pub unread: i64,
    pub total: i64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplenishEvent {
    pub ok: bool,
    pub added: usize,
    pub unread: i64,
    pub error: Option<String>,
}

#[derive(Deserialize)]
struct Suggested {
    #[serde(default)]
    title: String,
    #[serde(default)]
    blurb: String,
    #[serde(default)]
    task: String,
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis() as i64)
        .unwrap_or_default()
}

fn open(app: &AppHandle) -> Result<Connection, String> {
    let dir = paths::data_dir(app);
    std::fs::create_dir_all(&dir).map_err(|error| format!("创建数据目录失败: {error}"))?;

    let conn = Connection::open(dir.join("stories.db"))
        .map_err(|error| format!("打开故事库失败: {error}"))?;

    let _ = conn.busy_timeout(std::time::Duration::from_secs(3));
    let _ = conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;");
    init_schema(&conn)?;

    Ok(conn)
}

fn init_schema(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS stories (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL UNIQUE,
            blurb TEXT NOT NULL DEFAULT '',
            task TEXT NOT NULL,
            content TEXT,
            category TEXT,
            provider TEXT,
            source TEXT NOT NULL DEFAULT 'pool',
            is_read INTEGER NOT NULL DEFAULT 0,
            created_at INTEGER NOT NULL,
            read_at INTEGER
        );
        CREATE INDEX IF NOT EXISTS idx_stories_unread ON stories(is_read, id);",
    )
    .map_err(|error| format!("初始化故事库失败: {error}"))?;

    let total: i64 = conn
        .query_row("SELECT COUNT(*) FROM stories", [], |row| row.get(0))
        .map_err(|error| error.to_string())?;

    if total == 0 {
        let base = now_millis();
        for (index, (title, blurb, task)) in SEEDS.iter().enumerate() {
            let _ = conn.execute(
                "INSERT OR IGNORE INTO stories
                 (title, blurb, task, content, source, is_read, created_at)
                 VALUES (?1, ?2, ?3, NULL, 'pool', 0, ?4)",
                params![title, blurb, task, base + index as i64],
            );
        }
    }

    Ok(())
}

pub fn init(app: &AppHandle) {
    if let Err(error) = open(app) {
        eprintln!("stories db init failed: {error}");
    }
}

#[tauri::command]
pub fn stories_batch(app: AppHandle, limit: u32, exclude: Option<Vec<i64>>) -> Vec<StoryBrief> {
    let Ok(conn) = open(&app) else {
        return Vec::new();
    };

    let limit = limit.clamp(1, 20) as i64;
    let exclude = exclude.unwrap_or_default();

    let mut sql = String::from("SELECT id, title, blurb FROM stories WHERE is_read = 0");
    if !exclude.is_empty() {
        let placeholders = vec!["?"; exclude.len()].join(",");
        sql.push_str(&format!(" AND id NOT IN ({placeholders})"));
    }
    sql.push_str(" ORDER BY id LIMIT ?");

    let mut values = exclude;
    values.push(limit);

    let Ok(mut statement) = conn.prepare(&sql) else {
        return Vec::new();
    };

    let rows = statement.query_map(params_from_iter(values.iter()), |row| {
        Ok(StoryBrief {
            id: row.get(0)?,
            title: row.get(1)?,
            blurb: row.get(2)?,
        })
    });

    match rows {
        Ok(rows) => rows.filter_map(|row| row.ok()).collect(),
        Err(_) => Vec::new(),
    }
}

#[tauri::command]
pub fn stories_counts(app: AppHandle) -> StoryCounts {
    let unread = count_unread(&app);
    let total = open(&app)
        .ok()
        .and_then(|conn| {
            conn.query_row("SELECT COUNT(*) FROM stories", [], |row| row.get::<_, i64>(0))
                .ok()
        })
        .unwrap_or(0);

    StoryCounts { unread, total }
}

#[tauri::command]
pub fn story_related(app: AppHandle, exclude_id: Option<i64>) -> Option<RelatedStory> {
    let conn = open(&app).ok()?;
    let exclude = exclude_id.unwrap_or(-1);

    conn.query_row(
        "SELECT id, title FROM stories
         WHERE id != ?1
         ORDER BY (is_read = 0) DESC, RANDOM()
         LIMIT 1",
        params![exclude],
        |row| {
            Ok(RelatedStory {
                id: row.get(0)?,
                title: row.get(1)?,
            })
        },
    )
    .optional()
    .ok()
    .flatten()
}

#[tauri::command]
pub async fn story_load(app: AppHandle, id: i64) -> StoryLoad {
    let row = {
        let Ok(conn) = open(&app) else {
            return StoryLoad::fail(id, "打开故事库失败");
        };

        conn.query_row(
            "SELECT title, task, content, provider FROM stories WHERE id = ?1",
            params![id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            },
        )
        .optional()
        .ok()
        .flatten()
    };

    let Some((title, task, content, provider)) = row else {
        return StoryLoad::fail(id, "故事不存在");
    };

    if let Some(text) = content
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        mark_read(&app, id);
        return StoryLoad::ok(id, title, text.to_string(), provider);
    }

    match llm::tell_task(&app, &task).await {
        Ok(generated) => {
            if let Ok(conn) = open(&app) {
                let _ = conn.execute(
                    "UPDATE stories SET content = ?1, provider = ?2, is_read = 1, read_at = ?3
                     WHERE id = ?4",
                    params![generated.content, generated.provider.clone(), now_millis(), id],
                );
            }

            StoryLoad::ok(id, title, generated.content, generated.provider)
        }
        Err(error) => StoryLoad::fail(id, &format!("生成失败：{error}")),
    }
}

#[tauri::command]
pub fn stories_replenish(app: AppHandle) -> bool {
    if REPLENISHING.swap(true, Ordering::SeqCst) {
        return false;
    }

    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let outcome = replenish(&handle).await;
        let unread = count_unread(&handle);

        let payload = match outcome {
            Ok(added) => ReplenishEvent {
                ok: true,
                added,
                unread,
                error: None,
            },
            Err(error) => ReplenishEvent {
                ok: false,
                added: 0,
                unread,
                error: Some(error),
            },
        };

        let _ = handle.emit("stories-replenished", payload);
        REPLENISHING.store(false, Ordering::SeqCst);
    });

    true
}

fn count_unread(app: &AppHandle) -> i64 {
    open(app)
        .ok()
        .and_then(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM stories WHERE is_read = 0",
                [],
                |row| row.get::<_, i64>(0),
            )
            .ok()
        })
        .unwrap_or(0)
}

fn mark_read(app: &AppHandle, id: i64) {
    if let Ok(conn) = open(app) {
        let _ = conn.execute(
            "UPDATE stories SET is_read = 1, read_at = ?1 WHERE id = ?2",
            params![now_millis(), id],
        );
    }
}

async fn replenish(app: &AppHandle) -> Result<usize, String> {
    let mut added_total = 0;

    for _ in 0..MAX_ROUNDS {
        if count_unread(app) >= UNREAD_TARGET {
            break;
        }

        let existing = {
            let conn = open(app)?;
            all_titles(&conn)?
        };

        let prompt = suggest_prompt(BATCH_SIZE, &existing);
        let generated = llm::generate(app, TITLE_SYSTEM_PROMPT, &prompt, None).await?;
        let items = parse_suggestions(&generated.content)?;

        if items.is_empty() {
            return Err("模型没有返回可用的选题".to_string());
        }

        let added = insert_suggestions(app, &items)?;
        added_total += added;

        if added == 0 {
            break;
        }
    }

    Ok(added_total)
}

fn all_titles(conn: &Connection) -> Result<Vec<String>, String> {
    let mut statement = conn
        .prepare("SELECT title FROM stories ORDER BY id DESC LIMIT 200")
        .map_err(|error| error.to_string())?;

    let rows = statement
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|error| error.to_string())?;

    Ok(rows.filter_map(|row| row.ok()).collect())
}

fn suggest_prompt(count: usize, existing: &[String]) -> String {
    let known = if existing.is_empty() {
        "（暂无）".to_string()
    } else {
        existing.join("、")
    };

    format!(
        "请生成 {count} 个新的故事选题，每个选题包含：\n\
         - title：标题，格式类似「苏轼 · 乌台诗案之后」，不超过 20 字；\n\
         - blurb：一句引子，不超过 18 字；\n\
         - task：给讲者的完整生成指令，说明讲什么、聚焦什么，60 字以内。\n\
         题材要多样：中国历史、世界史、经典电影、美剧、真实案件、政治抉择、商业与科学人物等。\n\
         不要与下列已有标题重复：{known}\n\
         只输出 JSON 数组，不要解释，不要代码块。格式：\
         [{{\"title\":\"...\",\"blurb\":\"...\",\"task\":\"...\"}}]"
    )
}

fn parse_suggestions(text: &str) -> Result<Vec<Suggested>, String> {
    let trimmed = text.trim();
    let start = trimmed
        .find('[')
        .ok_or_else(|| "模型返回中没有 JSON 数组".to_string())?;
    let end = trimmed
        .rfind(']')
        .ok_or_else(|| "模型返回的 JSON 不完整".to_string())?;

    let items: Vec<Suggested> = serde_json::from_str(&trimmed[start..=end])
        .map_err(|error| format!("解析选题失败: {error}"))?;

    Ok(items
        .into_iter()
        .filter(|item| !item.title.trim().is_empty())
        .collect())
}

fn insert_suggestions(app: &AppHandle, items: &[Suggested]) -> Result<usize, String> {
    let conn = open(app)?;
    let base = now_millis();
    let mut added = 0;

    for (index, item) in items.iter().enumerate() {
        let title = item.title.trim();
        if title.is_empty() {
            continue;
        }

        let blurb = item.blurb.trim();
        let task = if item.task.trim().is_empty() {
            format!("讲一个关于「{title}」的故事：{blurb}")
        } else {
            item.task.trim().to_string()
        };

        let changed = conn
            .execute(
                "INSERT OR IGNORE INTO stories
                 (title, blurb, task, content, source, is_read, created_at)
                 VALUES (?1, ?2, ?3, NULL, 'pool', 0, ?4)",
                params![title, blurb, task, base + index as i64],
            )
            .map_err(|error| error.to_string())?;

        added += changed;
    }

    Ok(added)
}
