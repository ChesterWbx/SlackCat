use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::types::Value;
use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::paths;

const DAILY_SIZE: i64 = 30;

const WORD_TEMPLATE: &str = "[book] 新概念英语 2
[chapter] Lesson 1

## abandon
英音: /əˈbændən/
美音: /əˈbændən/
词性: v.
释义: 放弃；抛弃
例句: He abandoned his car in the snow.
翻译: 他把车丢在雪地里。

## ability
音标: /əˈbɪləti/
词性: n.
释义: 能力；才能
例句: He has the ability to solve it.
翻译: 他有能力解决它。
";

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Meaning {
    #[serde(default)]
    pub pos: String,
    #[serde(default)]
    pub meaning: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Example {
    #[serde(default)]
    pub en: String,
    #[serde(default)]
    pub zh: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WordView {
    pub id: i64,
    pub word: String,
    pub phonetic_uk: String,
    pub phonetic_us: String,
    pub meanings: serde_json::Value,
    pub examples: serde_json::Value,
    pub status: String,
    pub favorite: bool,
    pub chapter_id: i64,
    pub chapter_title: String,
    pub book_id: i64,
    pub book_title: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterView {
    pub id: i64,
    pub title: String,
    pub seq: i64,
    pub total: i64,
    pub known: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookView {
    pub id: i64,
    pub title: String,
    pub chapters: Vec<ChapterView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub ok: bool,
    pub book: String,
    pub chapter: String,
    pub words: usize,
    pub duplicates: usize,
    pub warnings: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl Preview {
    fn fail(error: String) -> Self {
        Self {
            ok: false,
            book: String::new(),
            chapter: String::new(),
            words: 0,
            duplicates: 0,
            warnings: Vec::new(),
            error: Some(error),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub book_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chapter_id: Option<i64>,
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl ImportResult {
    fn fail(error: String) -> Self {
        Self {
            ok: false,
            book_id: None,
            chapter_id: None,
            added: 0,
            updated: 0,
            removed: 0,
            error: Some(error),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayView {
    pub date: String,
    pub items: Vec<WordView>,
    pub reviewed: Vec<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigView {
    pub daily_book: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookStat {
    pub id: i64,
    pub title: String,
    pub total: i64,
    pub known: i64,
    pub percent: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayStat {
    pub date: String,
    pub mastered: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsView {
    pub days: i64,
    pub mastered: i64,
    pub books_studied: i64,
    pub books: Vec<BookStat>,
    pub daily: Vec<DayStat>,
    pub study_seconds: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayCount {
    pub date: String,
    pub count: i64,
    pub seconds: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StudySeconds {
    pub seconds: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuizQuestion {
    pub id: i64,
    pub word: String,
    pub phonetic: String,
    pub options: Vec<String>,
    pub answer: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuizView {
    pub date: String,
    pub total: i64,
    pub pool: i64,
    pub questions: Vec<QuizQuestion>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MasteredWord {
    pub id: i64,
    pub word: String,
    pub phonetic: String,
    pub brief: String,
    pub source: String,
    pub known_days: i64,
    pub book_title: String,
}

struct ParsedWord {
    word: String,
    phonetic_uk: String,
    phonetic_us: String,
    meanings: Vec<Meaning>,
    examples: Vec<Example>,
}

struct ParsedChapter {
    book: String,
    chapter: String,
    words: Vec<ParsedWord>,
    duplicates: usize,
    warnings: Vec<String>,
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis() as i64)
        .unwrap_or_default()
}

/// 启动时预热词库：确保新表（如 word_mastered）在首次打开「单词」页前就已建立。
pub fn init(app: &AppHandle) {
    let _ = open(app);
}

fn open(app: &AppHandle) -> Result<Connection, String> {
    let dir = paths::data_dir(app);
    std::fs::create_dir_all(&dir).map_err(|error| format!("创建数据目录失败: {error}"))?;

    let conn = Connection::open(dir.join("vocab.db"))
        .map_err(|error| format!("打开单词库失败: {error}"))?;

    let _ = conn.busy_timeout(std::time::Duration::from_secs(3));
    let _ = conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;",
    );
    init_schema(&conn)?;

    Ok(conn)
}

fn column_exists(conn: &Connection, table: &str, column: &str) -> bool {
    let sql = format!("PRAGMA table_info({table})");
    let Ok(mut statement) = conn.prepare(&sql) else {
        return false;
    };
    let Ok(rows) = statement.query_map([], |row| row.get::<_, String>(1)) else {
        return false;
    };

    let names: Vec<String> = rows.filter_map(|row| row.ok()).collect();
    names.iter().any(|name| name == column)
}

fn init_schema(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS books (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL UNIQUE,
            created_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS chapters (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            book_id INTEGER NOT NULL REFERENCES books(id) ON DELETE CASCADE,
            title TEXT NOT NULL,
            seq INTEGER NOT NULL DEFAULT 0,
            UNIQUE(book_id, title)
        );
        CREATE TABLE IF NOT EXISTS words (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            book_id INTEGER NOT NULL REFERENCES books(id) ON DELETE CASCADE,
            chapter_id INTEGER NOT NULL REFERENCES chapters(id) ON DELETE CASCADE,
            word TEXT NOT NULL COLLATE NOCASE,
            phonetic_uk TEXT NOT NULL DEFAULT '',
            phonetic_us TEXT NOT NULL DEFAULT '',
            meanings_json TEXT NOT NULL DEFAULT '[]',
            examples_json TEXT NOT NULL DEFAULT '[]',
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL,
            UNIQUE(book_id, word)
        );
        CREATE TABLE IF NOT EXISTS word_progress (
            word_id INTEGER PRIMARY KEY REFERENCES words(id) ON DELETE CASCADE,
            status TEXT NOT NULL DEFAULT '',
            favorite INTEGER NOT NULL DEFAULT 0,
            reviewed_at INTEGER
        );
        CREATE TABLE IF NOT EXISTS word_reviews (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            word_id INTEGER NOT NULL REFERENCES words(id) ON DELETE CASCADE,
            date TEXT NOT NULL,
            status TEXT NOT NULL,
            reviewed_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS word_mastered (
            word_id INTEGER PRIMARY KEY REFERENCES words(id) ON DELETE CASCADE,
            source TEXT NOT NULL DEFAULT '',
            known_days INTEGER NOT NULL DEFAULT 0,
            mastered_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS quiz_pool (
            date TEXT NOT NULL,
            word_id INTEGER NOT NULL REFERENCES words(id) ON DELETE CASCADE,
            created_at INTEGER NOT NULL,
            PRIMARY KEY (date, word_id)
        );
        CREATE TABLE IF NOT EXISTS daily_plan (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            date TEXT NOT NULL,
            word_id INTEGER NOT NULL REFERENCES words(id) ON DELETE CASCADE,
            UNIQUE(date, word_id)
        );
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL DEFAULT ''
        );
        CREATE TABLE IF NOT EXISTS study_logs (
            date TEXT PRIMARY KEY,
            seconds INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS imports (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            book_id INTEGER NOT NULL,
            chapter_id INTEGER NOT NULL,
            file_name TEXT NOT NULL DEFAULT '',
            word_count INTEGER NOT NULL DEFAULT 0,
            mode TEXT NOT NULL DEFAULT 'merge',
            imported_at INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_words_chapter ON words(chapter_id);
        CREATE INDEX IF NOT EXISTS idx_reviews_date ON word_reviews(date);
        CREATE INDEX IF NOT EXISTS idx_reviews_word ON word_reviews(word_id);
        CREATE INDEX IF NOT EXISTS idx_plan_date ON daily_plan(date);",
    )
    .map_err(|error| format!("初始化单词库失败: {error}"))?;

    if !column_exists(conn, "word_progress", "status") {
        let _ = conn.execute(
            "ALTER TABLE word_progress ADD COLUMN status TEXT NOT NULL DEFAULT ''",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE word_progress ADD COLUMN favorite INTEGER NOT NULL DEFAULT 0",
            [],
        );
    }

    if column_exists(conn, "word_progress", "known") {
        let _ = conn.execute(
            "UPDATE word_progress SET status = 'known' WHERE known = 1 AND status = ''",
            [],
        );
    }

    // 历史库兼容：早期版本没有掌握表，把首次即标记为「认识」的词补进来。
    let _ = conn.execute_batch(
        "INSERT OR IGNORE INTO word_mastered (word_id, source, known_days, mastered_at)
         SELECT r.word_id, 'first_known', 1, MIN(r.reviewed_at)
         FROM word_reviews r
         WHERE r.status = 'known'
           AND NOT EXISTS (
               SELECT 1 FROM word_reviews prev
               WHERE prev.word_id = r.word_id
                 AND prev.status != 'known'
                 AND (prev.reviewed_at < r.reviewed_at
                      OR (prev.reviewed_at = r.reviewed_at AND prev.id < r.id))
           )
         GROUP BY r.word_id;",
    );

    Ok(())
}

#[tauri::command]
pub fn words_preview(text: String) -> Preview {
    match parse_chapter(&text) {
        Ok(parsed) => Preview {
            ok: true,
            book: parsed.book,
            chapter: parsed.chapter,
            words: parsed.words.len(),
            duplicates: parsed.duplicates,
            warnings: parsed.warnings,
            error: None,
        },
        Err(error) => Preview::fail(error),
    }
}

#[tauri::command]
pub fn words_import(
    app: AppHandle,
    text: String,
    replace: bool,
    file_name: Option<String>,
) -> ImportResult {
    let parsed = match parse_chapter(&text) {
        Ok(parsed) => parsed,
        Err(error) => return ImportResult::fail(error),
    };

    match write_chapter(&app, &parsed, replace, file_name.unwrap_or_default()) {
        Ok((book_id, chapter_id, added, updated, removed)) => ImportResult {
            ok: true,
            book_id: Some(book_id),
            chapter_id: Some(chapter_id),
            added,
            updated,
            removed,
            error: None,
        },
        Err(error) => ImportResult::fail(error),
    }
}

#[tauri::command]
pub fn words_create_book(app: AppHandle, title: String) -> Option<i64> {
    let title = title.trim();
    if title.is_empty() {
        return None;
    }

    let conn = open(&app).ok()?;
    conn.execute(
        "INSERT OR IGNORE INTO books (title, created_at) VALUES (?1, ?2)",
        params![title, now_millis()],
    )
    .ok()?;

    conn.query_row("SELECT id FROM books WHERE title = ?1", params![title], |row| {
        row.get(0)
    })
    .ok()
}

#[tauri::command]
pub fn words_template() -> String {
    WORD_TEMPLATE.to_string()
}

#[tauri::command]
pub fn words_save_template(app: AppHandle) -> Result<String, String> {
    let dir = paths::data_dir(&app);
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let path = dir.join("单词导入模板.txt");
    std::fs::write(&path, WORD_TEMPLATE).map_err(|error| error.to_string())?;

    Ok(path.to_string_lossy().to_string())
}

fn write_chapter(
    app: &AppHandle,
    parsed: &ParsedChapter,
    replace: bool,
    file_name: String,
) -> Result<(i64, i64, usize, usize, usize), String> {
    let mut conn = open(app)?;
    let tx = conn.transaction().map_err(|error| error.to_string())?;
    let now = now_millis();

    tx.execute(
        "INSERT OR IGNORE INTO books (title, created_at) VALUES (?1, ?2)",
        params![parsed.book, now],
    )
    .map_err(|error| error.to_string())?;

    let book_id: i64 = tx
        .query_row(
            "SELECT id FROM books WHERE title = ?1",
            params![parsed.book],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;

    let next_seq: i64 = tx
        .query_row(
            "SELECT COALESCE(MAX(seq), 0) + 1 FROM chapters WHERE book_id = ?1",
            params![book_id],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;

    tx.execute(
        "INSERT OR IGNORE INTO chapters (book_id, title, seq) VALUES (?1, ?2, ?3)",
        params![book_id, parsed.chapter, next_seq],
    )
    .map_err(|error| error.to_string())?;

    let chapter_id: i64 = tx
        .query_row(
            "SELECT id FROM chapters WHERE book_id = ?1 AND title = ?2",
            params![book_id, parsed.chapter],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;

    let mut added = 0;
    let mut updated = 0;

    for item in &parsed.words {
        let meanings_json =
            serde_json::to_string(&item.meanings).map_err(|error| error.to_string())?;
        let examples_json =
            serde_json::to_string(&item.examples).map_err(|error| error.to_string())?;

        let existing: Option<i64> = tx
            .query_row(
                "SELECT id FROM words WHERE book_id = ?1 AND word = ?2",
                params![book_id, item.word],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| error.to_string())?;

        match existing {
            Some(id) => {
                tx.execute(
                    "UPDATE words SET chapter_id = ?1, phonetic_uk = ?2, phonetic_us = ?3,
                     meanings_json = ?4, examples_json = ?5, updated_at = ?6 WHERE id = ?7",
                    params![
                        chapter_id,
                        item.phonetic_uk,
                        item.phonetic_us,
                        meanings_json,
                        examples_json,
                        now,
                        id
                    ],
                )
                .map_err(|error| error.to_string())?;
                updated += 1;
            }
            None => {
                tx.execute(
                    "INSERT INTO words (book_id, chapter_id, word, phonetic_uk, phonetic_us,
                     meanings_json, examples_json, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
                    params![
                        book_id,
                        chapter_id,
                        item.word,
                        item.phonetic_uk,
                        item.phonetic_us,
                        meanings_json,
                        examples_json,
                        now
                    ],
                )
                .map_err(|error| error.to_string())?;
                added += 1;
            }
        }
    }

    let mut removed = 0;

    if replace {
        let keep: HashSet<String> = parsed
            .words
            .iter()
            .map(|item| item.word.to_lowercase())
            .collect();

        let existing = {
            let mut statement = tx
                .prepare("SELECT id, word FROM words WHERE chapter_id = ?1")
                .map_err(|error| error.to_string())?;
            let rows = statement
                .query_map(params![chapter_id], |row| {
                    Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
                })
                .map_err(|error| error.to_string())?;
            rows.filter_map(|row| row.ok()).collect::<Vec<_>>()
        };

        for (id, word) in existing {
            if !keep.contains(&word.to_lowercase()) {
                tx.execute("DELETE FROM words WHERE id = ?1", params![id])
                    .map_err(|error| error.to_string())?;
                removed += 1;
            }
        }
    }

    tx.execute(
        "INSERT INTO imports (book_id, chapter_id, file_name, word_count, mode, imported_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            book_id,
            chapter_id,
            file_name,
            parsed.words.len() as i64,
            if replace { "replace" } else { "merge" },
            now
        ],
    )
    .map_err(|error| error.to_string())?;

    tx.commit().map_err(|error| error.to_string())?;

    Ok((book_id, chapter_id, added, updated, removed))
}

#[tauri::command]
pub fn words_library(app: AppHandle) -> Vec<BookView> {
    let Ok(conn) = open(&app) else {
        return Vec::new();
    };

    let books = {
        let Ok(mut statement) = conn.prepare("SELECT id, title FROM books ORDER BY id") else {
            return Vec::new();
        };
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        });
        match rows {
            Ok(rows) => rows.filter_map(|row| row.ok()).collect::<Vec<_>>(),
            Err(_) => return Vec::new(),
        }
    };

    let mut result = Vec::new();

    for (book_id, title) in books {
        let mut chapters = Vec::new();

        if let Ok(mut statement) = conn.prepare(
            "SELECT c.id, c.title, c.seq,
                (SELECT COUNT(*) FROM words w WHERE w.chapter_id = c.id) AS total,
                (SELECT COUNT(*) FROM words w
                    JOIN word_progress p ON p.word_id = w.id
                    WHERE w.chapter_id = c.id AND p.status = 'known') AS known
             FROM chapters c WHERE c.book_id = ?1 ORDER BY c.seq, c.id",
        ) {
            if let Ok(rows) = statement.query_map(params![book_id], |row| {
                Ok(ChapterView {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    seq: row.get(2)?,
                    total: row.get(3)?,
                    known: row.get(4)?,
                })
            }) {
                chapters = rows.filter_map(|row| row.ok()).collect();
            }
        }

        result.push(BookView {
            id: book_id,
            title,
            chapters,
        });
    }

    result
}

const WORD_SELECT: &str = "SELECT w.id, w.word, w.phonetic_uk, w.phonetic_us,
        w.meanings_json, w.examples_json,
        COALESCE(p.status, ''), COALESCE(p.favorite, 0),
        c.id, c.title, b.id, b.title
     FROM words w
     JOIN chapters c ON c.id = w.chapter_id
     JOIN books b ON b.id = w.book_id
     LEFT JOIN word_progress p ON p.word_id = w.id";

fn map_word(row: &rusqlite::Row<'_>) -> rusqlite::Result<WordView> {
    let meanings_json: String = row.get(4)?;
    let examples_json: String = row.get(5)?;

    Ok(WordView {
        id: row.get(0)?,
        word: row.get(1)?,
        phonetic_uk: row.get(2)?,
        phonetic_us: row.get(3)?,
        meanings: serde_json::from_str(&meanings_json)
            .unwrap_or_else(|_| serde_json::Value::Array(Vec::new())),
        examples: serde_json::from_str(&examples_json)
            .unwrap_or_else(|_| serde_json::Value::Array(Vec::new())),
        status: row.get(6)?,
        favorite: row.get::<_, i64>(7)? != 0,
        chapter_id: row.get(8)?,
        chapter_title: row.get(9)?,
        book_id: row.get(10)?,
        book_title: row.get(11)?,
    })
}

fn load_words(
    app: &AppHandle,
    chapter_id: Option<i64>,
    book_id: Option<i64>,
    query: Option<String>,
    only_unknown: bool,
) -> Vec<WordView> {
    let Ok(conn) = open(app) else {
        return Vec::new();
    };

    let mut sql = format!("{WORD_SELECT} WHERE 1 = 1");
    let mut values: Vec<Value> = Vec::new();

    if let Some(id) = chapter_id {
        sql.push_str(" AND w.chapter_id = ?");
        values.push(Value::Integer(id));
    } else if let Some(id) = book_id {
        sql.push_str(" AND w.book_id = ?");
        values.push(Value::Integer(id));
    }

    if let Some(term) = query.filter(|value| !value.trim().is_empty()) {
        sql.push_str(" AND (w.word LIKE ? OR w.meanings_json LIKE ?)");
        let like = format!("%{}%", term.trim());
        values.push(Value::Text(like.clone()));
        values.push(Value::Text(like));
    }

    if only_unknown {
        sql.push_str(" AND COALESCE(p.status, '') != 'known'");
    }

    sql.push_str(" ORDER BY b.title, c.seq, w.word LIMIT 800");

    let Ok(mut statement) = conn.prepare(&sql) else {
        return Vec::new();
    };
    let rows = statement.query_map(params_from_iter(values.iter()), map_word);

    match rows {
        Ok(rows) => rows.filter_map(|row| row.ok()).collect(),
        Err(_) => Vec::new(),
    }
}

#[tauri::command]
pub fn words_list(
    app: AppHandle,
    chapter_id: Option<i64>,
    book_id: Option<i64>,
    query: Option<String>,
    only_unknown: bool,
) -> Vec<WordView> {
    load_words(&app, chapter_id, book_id, query, only_unknown)
}

#[tauri::command]
pub fn words_favorites(app: AppHandle) -> Vec<WordView> {
    let Ok(conn) = open(&app) else {
        return Vec::new();
    };

    let sql = format!(
        "{WORD_SELECT} WHERE COALESCE(p.favorite, 0) = 1 ORDER BY b.title, c.seq, w.word LIMIT 500"
    );

    let Ok(mut statement) = conn.prepare(&sql) else {
        return Vec::new();
    };
    let rows = statement.query_map([], map_word);

    match rows {
        Ok(rows) => rows.filter_map(|row| row.ok()).collect(),
        Err(_) => Vec::new(),
    }
}

fn daily_book(conn: &Connection) -> Option<i64> {
    let value: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'daily_book'",
            [],
            |row| row.get(0),
        )
        .optional()
        .ok()
        .flatten();

    value.and_then(|text| text.trim().parse::<i64>().ok())
}

#[tauri::command]
pub fn words_config(app: AppHandle) -> ConfigView {
    let daily = open(&app)
        .ok()
        .and_then(|conn| daily_book(&conn));

    ConfigView {
        daily_book: daily,
    }
}

#[tauri::command]
pub fn words_set_daily_book(app: AppHandle, book_id: Option<i64>) -> bool {
    let Ok(conn) = open(&app) else {
        return false;
    };

    let value = book_id.map(|id| id.to_string()).unwrap_or_default();

    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('daily_book', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![value],
    )
    .is_ok()
}

fn today_items(conn: &Connection, date: &str) -> Vec<WordView> {
    // 当天计划一旦生成就固定下来：即使某个词在当天被判定掌握，
    // 它仍留在今天的列表里，保证「当天的 30 个词过多少轮都是这 30 个」。
    let sql = format!(
        "{WORD_SELECT}
         JOIN daily_plan d ON d.word_id = w.id
         WHERE d.date = ?1
         ORDER BY d.id"
    );

    let Ok(mut statement) = conn.prepare(&sql) else {
        return Vec::new();
    };
    let rows = statement.query_map(params![date], map_word);

    match rows {
        Ok(rows) => rows.filter_map(|row| row.ok()).collect(),
        Err(_) => Vec::new(),
    }
}

fn reviewed_today(conn: &Connection, date: &str) -> Vec<i64> {
    let Ok(mut statement) =
        conn.prepare("SELECT DISTINCT word_id FROM word_reviews WHERE date = ?1")
    else {
        return Vec::new();
    };
    let rows = statement.query_map(params![date], |row| row.get::<_, i64>(0));

    match rows {
        Ok(rows) => rows.filter_map(|row| row.ok()).collect(),
        Err(_) => Vec::new(),
    }
}

fn ensure_plan(conn: &Connection, date: &str) -> Result<(), String> {
    let exists: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM daily_plan WHERE date = ?1",
            params![date],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;

    // 计划数量不足（含旧版本只生成 5 条的情况）就补齐到今天的配额。
    // 注意：当天已入计划的词不再因为「刚被判定掌握」而剔除，
    // 否则一轮翻卡里点几次「认识」就会不断有新词补进来。
    if exists >= DAILY_SIZE {
        return Ok(());
    }

    let need = DAILY_SIZE - exists;
    let book = daily_book(conn);
    // 只排除彻底掌握的词；当天标记过「认识」但未被判定掌握的，仍留在池子里随机复用。
    let mut sql = String::from(
        "SELECT w.id FROM words w
         WHERE NOT EXISTS (SELECT 1 FROM word_mastered m WHERE m.word_id = w.id)
           AND NOT EXISTS (
             SELECT 1 FROM daily_plan d WHERE d.date = ? AND d.word_id = w.id
           )",
    );
    let mut values: Vec<Value> = vec![Value::Text(date.to_string())];

    if let Some(book_id) = book {
        sql.push_str(" AND w.book_id = ?");
        values.push(Value::Integer(book_id));
    }

    sql.push_str(" ORDER BY RANDOM() LIMIT ?");
    values.push(Value::Integer(need));

    let ids: Vec<i64> = {
        let Ok(mut statement) = conn.prepare(&sql) else {
            return Ok(());
        };
        let Ok(rows) = statement.query_map(params_from_iter(values.iter()), |row| {
            row.get::<_, i64>(0)
        }) else {
            return Ok(());
        };
        rows.filter_map(|row| row.ok()).collect()
    };

    for id in ids {
        let _ = conn.execute(
            "INSERT OR IGNORE INTO daily_plan (date, word_id) VALUES (?1, ?2)",
            params![date, id],
        );
    }

    Ok(())
}

#[tauri::command]
pub fn words_today(app: AppHandle, date: String) -> TodayView {
    let date = date.trim().to_string();

    let Ok(conn) = open(&app) else {
        return TodayView {
            date,
            items: Vec::new(),
            reviewed: Vec::new(),
        };
    };

    let _ = ensure_plan(&conn, &date);

    TodayView {
        items: today_items(&conn, &date),
        reviewed: reviewed_today(&conn, &date),
        date,
    }
}

#[tauri::command]
pub fn words_mark(
    app: AppHandle,
    word_id: i64,
    status: Option<String>,
    favorite: Option<bool>,
    date: String,
) -> bool {
    let status = status.filter(|value| matches!(value.as_str(), "known" | "fuzzy" | "unknown"));
    let favorite = favorite.map(|value| if value { 1 } else { 0 });
    let now = now_millis();
    let date = date.trim().to_string();

    let Ok(conn) = open(&app) else {
        return false;
    };

    let Ok(changed) = conn.execute(
        "INSERT INTO word_progress (word_id, status, favorite, reviewed_at)
         VALUES (?1, COALESCE(?2, ''), COALESCE(?3, 0), ?4)
         ON CONFLICT(word_id) DO UPDATE SET
            status = COALESCE(?2, word_progress.status),
            favorite = COALESCE(?3, word_progress.favorite),
            reviewed_at = ?4",
        params![word_id, status, favorite, now],
    ) else {
        return false;
    };

    if changed == 0 && status.is_none() {
        return false;
    }

    if let Some(value) = status {
        let _ = conn.execute(
            "INSERT INTO word_reviews (word_id, date, status, reviewed_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![word_id, date, value.clone(), now],
        );

        if value == "known" {
            let _ = try_master(&conn, word_id, &date, now);
        }
    }

    true
}

/// 掌握判定：
/// 1) 第一次见到该词就标记为「认识」→ 直接算彻底掌握；
/// 2) 否则需要在 5 个不同日期各标记过一次「认识」。
/// 同一天内反复点「认识」只算 1 天。
fn try_master(conn: &Connection, word_id: i64, date: &str, now: i64) -> Option<String> {
    let already: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM word_mastered WHERE word_id = ?1",
            params![word_id],
            |row| row.get(0),
        )
        .unwrap_or(0);

    if already > 0 {
        return None;
    }

    let prior_not_known: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM word_reviews
             WHERE word_id = ?1 AND status != 'known'",
            params![word_id],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let (source, known_days) = if prior_not_known == 0 {
        let distinct: i64 = conn
            .query_row(
                "SELECT COUNT(DISTINCT date) FROM word_reviews
                 WHERE word_id = ?1 AND status = 'known'",
                params![word_id],
                |row| row.get(0),
            )
            .unwrap_or(1);
        ("first_known", distinct.max(1))
    } else {
        let distinct: i64 = conn
            .query_row(
                "SELECT COUNT(DISTINCT date) FROM word_reviews
                 WHERE word_id = ?1 AND status = 'known' AND date != ?2",
                params![word_id, date],
                |row| row.get(0),
            )
            .unwrap_or(0);

        let total = distinct + 1;
        if distinct < 4 {
            return None;
        }
        ("repeat_known", total)
    };

    conn.execute(
        "INSERT OR REPLACE INTO word_mastered (word_id, source, known_days, mastered_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![word_id, source, known_days, now],
    )
    .ok()?;

    Some(source.to_string())
}

#[tauri::command]
pub fn words_stats(app: AppHandle) -> StatsView {
    let Ok(conn) = open(&app) else {
        return StatsView {
            days: 0,
            mastered: 0,
            books_studied: 0,
            books: Vec::new(),
            daily: Vec::new(),
            study_seconds: 0,
        };
    };

    let days: i64 = conn
        .query_row(
            "SELECT COUNT(DISTINCT date) FROM word_reviews",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let mastered: i64 = conn
        .query_row("SELECT COUNT(*) FROM word_mastered", [], |row| row.get(0))
        .unwrap_or(0);

    let books_studied: i64 = conn
        .query_row(
            "SELECT COUNT(DISTINCT w.book_id) FROM word_reviews r
             JOIN words w ON w.id = r.word_id",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let mut books = Vec::new();
    if let Ok(mut statement) = conn.prepare(
        "SELECT b.id, b.title,
            (SELECT COUNT(*) FROM words w WHERE w.book_id = b.id) AS total,
            (SELECT COUNT(*) FROM words w
                JOIN word_mastered m ON m.word_id = w.id
                WHERE w.book_id = b.id) AS known
         FROM books b ORDER BY b.id",
    ) {
        if let Ok(rows) = statement.query_map([], |row| {
            let total: i64 = row.get(2)?;
            let known: i64 = row.get(3)?;
            Ok(BookStat {
                id: row.get(0)?,
                title: row.get(1)?,
                total,
                known,
                percent: if total > 0 { known * 100 / total } else { 0 },
            })
        }) {
            books = rows.filter_map(|row| row.ok()).collect();
        }
    }

    let mut daily = Vec::new();
    if let Ok(mut statement) = conn.prepare(
        "SELECT date, COUNT(DISTINCT word_id) AS mastered
         FROM word_reviews WHERE status = 'known'
         GROUP BY date ORDER BY date DESC LIMIT 30",
    ) {
        if let Ok(rows) = statement.query_map([], |row| {
            Ok(DayStat {
                date: row.get(0)?,
                mastered: row.get(1)?,
            })
        }) {
            daily = rows.filter_map(|row| row.ok()).collect();
        }
    }

    let study_seconds = setting_i64(&conn, "study_seconds").max(0);

    StatsView {
        days,
        mastered,
        books_studied,
        books,
        daily,
        study_seconds,
    }
}

fn setting_i64(conn: &Connection, key: &str) -> i64 {
    let value: Option<String> = conn
        .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
            row.get(0)
        })
        .optional()
        .ok()
        .flatten();

    value
        .and_then(|text| text.trim().parse::<i64>().ok())
        .unwrap_or(0)
}

/// 累计学时：只增不减，前端按「有效学习」的秒数累加上来。
#[tauri::command]
pub fn words_study_seconds(app: AppHandle) -> StudySeconds {
    let seconds = open(&app)
        .ok()
        .map(|conn| setting_i64(&conn, "study_seconds").max(0))
        .unwrap_or(0);

    StudySeconds { seconds }
}

#[tauri::command]
pub fn words_add_study_seconds(app: AppHandle, seconds: i64, date: Option<String>) -> StudySeconds {
    let Ok(conn) = open(&app) else {
        return StudySeconds { seconds: 0 };
    };

    // 过滤异常输入，避免计时器抖动带来脏数据。
    let delta = seconds.clamp(0, 3600);
    if delta == 0 {
        return StudySeconds {
            seconds: setting_i64(&conn, "study_seconds").max(0),
        };
    }

    let total = setting_i64(&conn, "study_seconds").max(0) + delta;
    let _ = conn.execute(
        "INSERT INTO settings (key, value) VALUES ('study_seconds', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![total.to_string()],
    );

    // 同时记到当天，供日历查看当天时长。
    if let Some(day) = date.filter(|text| !text.trim().is_empty()) {
        let _ = conn.execute(
            "INSERT INTO study_logs (date, seconds) VALUES (?1, ?2)
             ON CONFLICT(date) DO UPDATE SET seconds = seconds + excluded.seconds",
            params![day, delta],
        );
    }

    StudySeconds { seconds: total }
}

/// 日历用：某个日期区间内每天学过的单词数（去重）。
#[tauri::command]
pub fn words_daily_counts(app: AppHandle, from: String, to: String) -> Vec<DayCount> {
    let conn = match open(&app) {
        Ok(conn) => conn,
        Err(_) => return Vec::new(),
    };

    let mut statement = match conn.prepare(
        "SELECT d.date,
                (SELECT COUNT(DISTINCT r.word_id) FROM word_reviews r
                  WHERE r.date = d.date) AS words,
                COALESCE((SELECT s.seconds FROM study_logs s
                  WHERE s.date = d.date), 0) AS seconds
         FROM (SELECT date FROM word_reviews WHERE date >= ?1 AND date <= ?2
               UNION
               SELECT date FROM study_logs WHERE date >= ?1 AND date <= ?2) d
         ORDER BY d.date",
    ) {
        Ok(statement) => statement,
        Err(_) => return Vec::new(),
    };

    let rows = match statement.query_map(params![from, to], |row| {
        Ok(DayCount {
            date: row.get(0)?,
            count: row.get(1)?,
            seconds: row.get(2)?,
        })
    }) {
        Ok(rows) => rows.filter_map(|row| row.ok()).collect(),
        Err(_) => Vec::new(),
    };

    rows
}

#[tauri::command]
pub fn words_mastered_list(app: AppHandle) -> Vec<MasteredWord> {
    let Ok(conn) = open(&app) else {
        return Vec::new();
    };

    let Ok(mut statement) = conn.prepare(
        "SELECT w.id, w.word, w.phonetic_uk, w.phonetic_us, w.meanings_json,
                COALESCE(m.source, ''), COALESCE(m.known_days, 0), b.title
         FROM word_mastered m
         JOIN words w ON w.id = m.word_id
         JOIN books b ON b.id = w.book_id
         ORDER BY m.mastered_at DESC, w.word
         LIMIT 2000",
    ) else {
        return Vec::new();
    };

    let rows = statement.query_map([], |row| {
        let meanings_json: String = row.get(4)?;
        let meanings: Vec<Meaning> = serde_json::from_str(&meanings_json).unwrap_or_default();
        let brief = meanings
            .iter()
            .map(|entry| {
                let pos = if entry.pos.is_empty() {
                    String::new()
                } else {
                    format!("{} ", entry.pos)
                };
                format!("{pos}{}", entry.meaning)
            })
            .filter(|text| !text.trim().is_empty())
            .collect::<Vec<_>>()
            .join("；");

        let uk: String = row.get(2)?;
        let us: String = row.get(3)?;

        Ok(MasteredWord {
            id: row.get(0)?,
            word: row.get(1)?,
            phonetic: if uk.is_empty() { us } else { uk },
            brief,
            source: row.get(5)?,
            known_days: row.get(6)?,
            book_title: row.get(7)?,
        })
    });

    match rows {
        Ok(rows) => rows.filter_map(|row| row.ok()).collect(),
        Err(_) => Vec::new(),
    }
}

/// 把词从「已掌握」退回待学习池；同时清掉它当天的计划，保证能重新推送。
#[tauri::command]
pub fn words_unmaster(app: AppHandle, word_id: i64, date: String) -> bool {
    let Ok(conn) = open(&app) else {
        return false;
    };

    let removed = conn
        .execute(
            "DELETE FROM word_mastered WHERE word_id = ?1",
            params![word_id],
        )
        .is_ok();

    if removed {
        let _ = conn.execute(
            "DELETE FROM daily_plan WHERE word_id = ?1 AND date = ?2",
            params![word_id, date.trim()],
        );
        let _ = conn.execute(
            "UPDATE word_progress SET status = '' WHERE word_id = ?1",
            params![word_id],
        );
    }

    removed
}

/* ---------- 测验 ---------- */

/// 当天测验池：首次进入时把当日计划里的词全部放入池子。
/// 池子按天独立，跨天不会累积。
fn ensure_quiz_pool(conn: &Connection, date: &str) -> Result<(), String> {
    let existing: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM quiz_pool WHERE date = ?1",
            params![date],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;

    if existing > 0 {
        return Ok(());
    }

    conn.execute(
        "INSERT OR IGNORE INTO quiz_pool (date, word_id, created_at)
         SELECT ?1, d.word_id, ?2 FROM daily_plan d WHERE d.date = ?1",
        params![date, now_millis()],
    )
    .map_err(|error| error.to_string())?;

    Ok(())
}

fn quiz_question(conn: &Connection, word_id: i64) -> Option<QuizQuestion> {
    let (word, uk, us, meanings_json): (String, String, String, String) = conn
        .query_row(
            "SELECT word, phonetic_uk, phonetic_us, meanings_json FROM words WHERE id = ?1",
            params![word_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .ok()?;

    let meanings: Vec<Meaning> = serde_json::from_str(&meanings_json).unwrap_or_default();
    let answer = meanings
        .iter()
        .map(|entry| entry.meaning.trim())
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("；");

    if answer.is_empty() {
        return None;
    }

    // 干扰项：从同书其它词里取释义，凑够 4 个选项。
    let mut distractors: Vec<String> = Vec::new();
    if let Ok(mut statement) = conn.prepare(
        "SELECT meanings_json FROM words WHERE id != ?1
         ORDER BY RANDOM() LIMIT 12",
    ) {
        if let Ok(rows) = statement.query_map(params![word_id], |row| {
            row.get::<_, String>(0)
        }) {
            for meanings_json in rows.filter_map(|row| row.ok()) {
                let list: Vec<Meaning> = serde_json::from_str(&meanings_json).unwrap_or_default();
                let text = list
                    .iter()
                    .map(|entry| entry.meaning.trim())
                    .filter(|value| !value.is_empty())
                    .collect::<Vec<_>>()
                    .join("；");

                if !text.is_empty() && text != answer && !distractors.contains(&text) {
                    distractors.push(text);
                }
                if distractors.len() >= 3 {
                    break;
                }
            }
        }
    }

    if distractors.len() < 3 {
        return None;
    }

    let mut options = distractors;
    options.push(answer.clone());

    // 用确定性的伪随机打乱，避免引入额外依赖。
    let mut seed = word_id as u64 * 2654435761;
    for index in (1..options.len()).rev() {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let swap = (seed >> 33) as usize % (index + 1);
        options.swap(index, swap);
    }

    Some(QuizQuestion {
        id: word_id,
        word,
        phonetic: if uk.is_empty() { us } else { uk },
        options,
        answer,
    })
}

#[tauri::command]
pub fn words_quiz(app: AppHandle, date: String) -> QuizView {
    let date = date.trim().to_string();

    let Ok(conn) = open(&app) else {
        return QuizView {
            date,
            total: 0,
            pool: 0,
            questions: Vec::new(),
        };
    };

    let _ = ensure_quiz_pool(&conn, &date);

    let total: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM daily_plan WHERE date = ?1",
            params![date],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let ids: Vec<i64> = {
        let Ok(mut statement) =
            conn.prepare("SELECT word_id FROM quiz_pool WHERE date = ?1 ORDER BY RANDOM()")
        else {
            return QuizView {
                date,
                total,
                pool: 0,
                questions: Vec::new(),
            };
        };
        let collected: Vec<i64> = match statement.query_map(params![date], |row| row.get::<_, i64>(0))
        {
            Ok(rows) => rows.filter_map(|row| row.ok()).collect(),
            Err(_) => Vec::new(),
        };
        collected
    };

    let pool = ids.len() as i64;
    let questions = ids
        .into_iter()
        .filter_map(|id| quiz_question(&conn, id))
        .collect::<Vec<_>>();

    QuizView {
        date,
        total,
        pool,
        questions,
    }
}

/// 提交一题：答对移出当天池子，答错保留。
#[tauri::command]
pub fn words_quiz_answer(app: AppHandle, date: String, word_id: i64, correct: bool) -> i64 {
    let date = date.trim().to_string();

    let Ok(conn) = open(&app) else {
        return -1;
    };

    if correct {
        let _ = conn.execute(
            "DELETE FROM quiz_pool WHERE date = ?1 AND word_id = ?2",
            params![date, word_id],
        );
    }

    conn.query_row(
        "SELECT COUNT(*) FROM quiz_pool WHERE date = ?1",
        params![date],
        |row| row.get::<_, i64>(0),
    )
    .unwrap_or(-1)
}

fn parse_chapter(text: &str) -> Result<ParsedChapter, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut book = String::new();
    let mut chapter = String::new();
    let mut words: Vec<ParsedWord> = Vec::new();
    let mut current: Option<ParsedWord> = None;
    let mut warnings = Vec::new();

    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();

        if line.is_empty() {
            continue;
        }

        let lower = line.to_lowercase();

        if lower.starts_with("[book]") || lower.starts_with("[书名]") {
            let offset = if lower.starts_with("[book]") {
                6
            } else {
                "[书名]".len()
            };
            book = line[offset..]
                .trim()
                .trim_start_matches([':', '：'])
                .trim()
                .to_string();
            continue;
        }

        if lower.starts_with("[chapter]") || lower.starts_with("[章节]") {
            let offset = if lower.starts_with("[chapter]") {
                9
            } else {
                "[章节]".len()
            };
            chapter = line[offset..]
                .trim()
                .trim_start_matches([':', '：'])
                .trim()
                .to_string();
            continue;
        }

        if let Some(title) = line.strip_prefix("##") {
            if let Some(word) = current.take() {
                words.push(word);
            }

            let name = title.trim().trim_start_matches([':', '：']).trim();
            current = Some(ParsedWord {
                word: name.to_string(),
                phonetic_uk: String::new(),
                phonetic_us: String::new(),
                meanings: Vec::new(),
                examples: Vec::new(),
            });
            continue;
        }

        let Some(word) = current.as_mut() else {
            push_warning(
                &mut warnings,
                format!("第 {} 行：无法识别的内容「{}」", index + 1, brief(line)),
            );
            continue;
        };

        let Some((key, value)) = split_field(line) else {
            push_warning(
                &mut warnings,
                format!("第 {} 行：无法识别的内容「{}」", index + 1, brief(line)),
            );
            continue;
        };

        let value = value.trim().to_string();

        match key.as_str() {
            "音标" | "phonetic" => {
                if word.phonetic_uk.is_empty() {
                    word.phonetic_uk = value.clone();
                }
                if word.phonetic_us.is_empty() {
                    word.phonetic_us = value;
                }
            }
            "英音" | "uk" => word.phonetic_uk = value,
            "美音" | "us" => word.phonetic_us = value,
            "词性" | "pos" => word.meanings.push(Meaning {
                pos: value,
                meaning: String::new(),
            }),
            "释义" | "meaning" => match word.meanings.last_mut() {
                Some(last) => {
                    if last.meaning.is_empty() {
                        last.meaning = value;
                    } else {
                        last.meaning.push('；');
                        last.meaning.push_str(&value);
                    }
                }
                None => word.meanings.push(Meaning {
                    pos: String::new(),
                    meaning: value,
                }),
            },
            "例句" | "example" => word.examples.push(Example {
                en: value,
                zh: String::new(),
            }),
            "翻译" | "translation" => match word.examples.last_mut() {
                Some(last) => last.zh = value,
                None => push_warning(
                    &mut warnings,
                    format!("第 {} 行：翻译前面缺少例句", index + 1),
                ),
            },
            _ => push_warning(
                &mut warnings,
                format!("第 {} 行：未知字段「{}」", index + 1, brief(&key)),
            ),
        }
    }

    if let Some(word) = current.take() {
        words.push(word);
    }

    if book.is_empty() {
        return Err("缺少 [book] 书名".to_string());
    }

    if chapter.is_empty() {
        return Err("缺少 [chapter] 章节名".to_string());
    }

    let mut seen = HashSet::new();
    let mut duplicates = 0;
    let mut unique = Vec::new();

    for word in words.into_iter().rev() {
        if word.word.trim().is_empty() {
            continue;
        }

        let key = word.word.to_lowercase();
        if seen.insert(key) {
            unique.push(word);
        } else {
            duplicates += 1;
        }
    }

    unique.reverse();

    if unique.is_empty() {
        return Err("文件中没有找到单词（单词行需以 ## 开头）".to_string());
    }

    Ok(ParsedChapter {
        book,
        chapter,
        words: unique,
        duplicates,
        warnings,
    })
}

fn split_field(line: &str) -> Option<(String, String)> {
    let (key, value) = line.split_once(':').or_else(|| line.split_once('：'))?;

    let key = key
        .trim()
        .trim_start_matches(|c| c == '-' || c == '*' || c == '·')
        .trim()
        .to_string();

    if key.is_empty() {
        return None;
    }

    Some((key, value.to_string()))
}

fn brief(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= 24 {
        return trimmed.to_string();
    }
    trimmed.chars().take(24).collect::<String>() + "…"
}

fn push_warning(warnings: &mut Vec<String>, message: String) {
    if warnings.len() < 10 {
        warnings.push(message);
    }
}
