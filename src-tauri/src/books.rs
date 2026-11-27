use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::paths;

const SEED: [(&str, &str); 7] = [
    ("oz.json", include_str!("../../data/books/oz.json")),
    ("alice.json", include_str!("../../data/books/alice.json")),
    ("carol.json", include_str!("../../data/books/carol.json")),
    ("treasure.json", include_str!("../../data/books/treasure.json")),
    ("call.json", include_str!("../../data/books/call.json")),
    ("jane.json", include_str!("../../data/books/jane.json")),
    ("_core.json", include_str!("../../data/books/_core.json")),
];

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Paragraph {
    #[serde(default)]
    pub en: String,
    #[serde(default)]
    pub zh: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Chapter {
    #[serde(default)]
    pub title: String,
    #[serde(default, rename = "titleZh")]
    pub title_zh: String,
    #[serde(default)]
    pub paragraphs: Vec<Paragraph>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Gloss {
    #[serde(default)]
    pub pos: String,
    #[serde(default)]
    pub phonetic: String,
    #[serde(default)]
    pub meaning: String,
    #[serde(default)]
    pub explain: String,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
struct BookFile {
    #[serde(default)]
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    title_zh: String,
    #[serde(default)]
    stage: String,
    #[serde(default)]
    level: String,
    #[serde(default)]
    word_count: i64,
    #[serde(default)]
    source: String,
    #[serde(default)]
    adaptation: String,
    #[serde(default)]
    chapters: Vec<Chapter>,
    #[serde(default)]
    glossary: HashMap<String, Gloss>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookBrief {
    pub id: String,
    pub title: String,
    pub title_zh: String,
    pub stage: String,
    pub stage_order: i64,
    pub level: String,
    pub word_count: i64,
    pub chapters: usize,
    pub source: String,
    pub adaptation: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookDetail {
    pub id: String,
    pub title: String,
    pub title_zh: String,
    pub stage: String,
    pub level: String,
    pub word_count: i64,
    pub source: String,
    pub adaptation: String,
    pub chapters: Vec<Chapter>,
    pub glossary: HashMap<String, Gloss>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoryFavorite {
    pub book: String,
    pub word: String,
    pub pos: String,
    pub phonetic: String,
    pub meaning: String,
    pub sentence: String,
    pub created_at: i64,
}

/// 收藏本统一条目：来源既可能是词书单词，也可能是故事生词。
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FavoriteEntry {
    pub word: String,
    pub pos: String,
    pub phonetic: String,
    pub meaning: String,
    pub sentence: String,
    pub origin: String,
    pub created_at: i64,
}

#[derive(Deserialize, Default)]
struct MeaningRow {
    #[serde(default)]
    pos: String,
    #[serde(default)]
    meaning: String,
}

#[derive(Deserialize, Default)]
struct ExampleRow {
    #[serde(default)]
    en: String,
}

fn books_dir(app: &AppHandle) -> PathBuf {
    paths::data_dir(app).join("books")
}

fn stage_order(stage: &str) -> i64 {
    stage
        .chars()
        .filter(|value| value.is_ascii_digit())
        .collect::<String>()
        .parse()
        .unwrap_or(99)
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis() as i64)
        .unwrap_or_default()
}

fn read_books(app: &AppHandle) -> Vec<BookFile> {
    let dir = books_dir(app);
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };

    let mut books = Vec::new();

    for entry in entries.filter_map(|entry| entry.ok()) {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }

        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(book) = serde_json::from_str::<BookFile>(&text) else {
            continue;
        };

        if book.id.trim().is_empty() || book.chapters.is_empty() {
            continue;
        }

        books.push(book);
    }

    books.sort_by(|left, right| {
        stage_order(&left.stage)
            .cmp(&stage_order(&right.stage))
            .then_with(|| left.title.cmp(&right.title))
    });

    books
}

/// 首次启动时把内置故事写入数据目录，之后以数据目录为准（可直接增删 json）。
/// 公共词表 `_core.json` 每次启动都刷新，保证随程序升级。
pub fn seed(app: &AppHandle) {
    let dir = books_dir(app);
    if fs::create_dir_all(&dir).is_err() {
        return;
    }

    for (name, content) in SEED {
        let path = dir.join(name);
        if name == "_core.json" || !path.exists() {
            let _ = fs::write(&path, content);
        }
    }
}

fn read_core_glossary(app: &AppHandle) -> HashMap<String, Gloss> {
    let path = books_dir(app).join("_core.json");
    let Ok(text) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return HashMap::new();
    };

    serde_json::from_value(value.get("glossary").cloned().unwrap_or_default()).unwrap_or_default()
}

#[tauri::command]
pub fn books_list(app: AppHandle) -> Vec<BookBrief> {
    read_books(&app)
        .into_iter()
        .map(|book| BookBrief {
            stage_order: stage_order(&book.stage),
            word_count: book.word_count,
            chapters: book.chapters.len(),
            id: book.id,
            title: book.title,
            title_zh: book.title_zh,
            stage: book.stage,
            level: book.level,
            source: book.source,
            adaptation: book.adaptation,
        })
        .collect()
}

#[tauri::command]
pub fn book_load(app: AppHandle, id: String) -> Option<BookDetail> {
    let book = read_books(&app).into_iter().find(|book| book.id == id)?;

    // 公共基础词表作为兜底：故事自带的生词表优先。
    let mut glossary = read_core_glossary(&app);
    for (word, entry) in book.glossary {
        glossary.insert(word, entry);
    }

    Some(BookDetail {
        id: book.id,
        title: book.title,
        title_zh: book.title_zh,
        stage: book.stage,
        level: book.level,
        word_count: book.word_count,
        source: book.source,
        adaptation: book.adaptation,
        chapters: book.chapters,
        glossary,
    })
}

fn open_vocab(app: &AppHandle) -> Option<Connection> {
    let dir = paths::data_dir(app);
    let _ = fs::create_dir_all(&dir);

    let conn = Connection::open(dir.join("vocab.db")).ok()?;
    let _ = conn.busy_timeout(std::time::Duration::from_secs(3));
    let _ = conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         CREATE TABLE IF NOT EXISTS story_favorites (
            book TEXT NOT NULL,
            word TEXT NOT NULL,
            pos TEXT NOT NULL DEFAULT '',
            phonetic TEXT NOT NULL DEFAULT '',
            meaning TEXT NOT NULL DEFAULT '',
            sentence TEXT NOT NULL DEFAULT '',
            created_at INTEGER NOT NULL,
            PRIMARY KEY (book, word)
         );",
    );

    Some(conn)
}

#[tauri::command]
pub fn books_story_favorites(app: AppHandle) -> Vec<StoryFavorite> {
    let Some(conn) = open_vocab(&app) else {
        return Vec::new();
    };

    let Ok(mut statement) = conn.prepare(
        "SELECT book, word, pos, phonetic, meaning, sentence, created_at
         FROM story_favorites ORDER BY created_at DESC, word",
    ) else {
        return Vec::new();
    };

    let rows = statement.query_map([], |row| {
        Ok(StoryFavorite {
            book: row.get(0)?,
            word: row.get(1)?,
            pos: row.get(2)?,
            phonetic: row.get(3)?,
            meaning: row.get(4)?,
            sentence: row.get(5)?,
            created_at: row.get(6)?,
        })
    });

    match rows {
        Ok(rows) => rows.filter_map(|row| row.ok()).collect(),
        Err(_) => Vec::new(),
    }
}

#[tauri::command]
pub fn books_story_favorite(
    app: AppHandle,
    book: String,
    word: String,
    pos: String,
    phonetic: String,
    meaning: String,
    sentence: String,
) -> bool {
    let word = word.trim().to_lowercase();
    if word.is_empty() {
        return false;
    }

    let Some(conn) = open_vocab(&app) else {
        return false;
    };

    conn.execute(
        "INSERT INTO story_favorites (book, word, pos, phonetic, meaning, sentence, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(book, word) DO UPDATE SET
            pos = excluded.pos,
            phonetic = excluded.phonetic,
            meaning = excluded.meaning,
            sentence = excluded.sentence",
        params![book, word, pos, phonetic, meaning, sentence, now_millis()],
    )
    .is_ok()
}

#[tauri::command]
pub fn books_story_unfavorite(app: AppHandle, book: String, word: String) -> bool {
    let word = word.trim().to_lowercase();
    let Some(conn) = open_vocab(&app) else {
        return false;
    };

    conn.execute(
        "DELETE FROM story_favorites WHERE book = ?1 AND word = ?2",
        params![book, word],
    )
    .is_ok()
}

/// 收藏本：合并词书单词收藏与故事生词收藏，不区分来源。
#[tauri::command]
pub fn favorites_all(app: AppHandle) -> Vec<FavoriteEntry> {
    let Some(conn) = open_vocab(&app) else {
        return Vec::new();
    };

    let mut entries: Vec<FavoriteEntry> = Vec::new();
    let mut seen = std::collections::HashSet::new();

    // 故事收藏的 book 字段存的是图书 id，这里换成可读书名。
    let mut titles: HashMap<String, String> = HashMap::new();
    for book in read_books(&app) {
        let label = if book.title_zh.is_empty() {
            book.title.clone()
        } else {
            format!("{} · {}", book.title_zh, book.title)
        };
        titles.insert(book.id.clone(), label);
    }

    if let Ok(mut statement) = conn.prepare(
        "SELECT book, word, pos, phonetic, meaning, sentence, created_at
         FROM story_favorites ORDER BY created_at DESC, word",
    ) {
        if let Ok(rows) = statement.query_map([], |row| {
            let book_id: String = row.get(0)?;
            Ok((
                book_id,
                FavoriteEntry {
                    word: row.get(1)?,
                    pos: row.get(2)?,
                    phonetic: row.get(3)?,
                    meaning: row.get(4)?,
                    sentence: row.get(5)?,
                    origin: String::new(),
                    created_at: row.get(6)?,
                },
            ))
        }) {
            for (book_id, mut entry) in rows.filter_map(|row| row.ok()) {
                entry.origin = titles
                    .get(&book_id)
                    .cloned()
                    .unwrap_or(book_id);
                seen.insert(entry.word.to_lowercase());
                entries.push(entry);
            }
        }
    }

    if let Ok(mut statement) = conn.prepare(
        "SELECT w.word, w.phonetic_uk, w.phonetic_us, w.meanings_json, w.examples_json,
                b.title, c.title, COALESCE(p.reviewed_at, 0)
         FROM word_progress p
         JOIN words w ON w.id = p.word_id
         JOIN books b ON b.id = w.book_id
         JOIN chapters c ON c.id = w.chapter_id
         WHERE p.favorite = 1
         ORDER BY p.reviewed_at DESC, w.word",
    ) {
        if let Ok(rows) = statement.query_map([], |row| {
            let meanings_json: String = row.get(3)?;
            let examples_json: String = row.get(4)?;
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                meanings_json,
                examples_json,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, i64>(7)?,
            ))
        }) {
            for (word, uk, us, meanings_json, examples_json, book, _chapter, at) in
                rows.filter_map(|row| row.ok())
            {
                if !seen.insert(word.to_lowercase()) {
                    continue;
                }

                let meanings: Vec<MeaningRow> =
                    serde_json::from_str(&meanings_json).unwrap_or_default();
                let examples: Vec<ExampleRow> =
                    serde_json::from_str(&examples_json).unwrap_or_default();

                entries.push(FavoriteEntry {
                    pos: meanings
                        .first()
                        .map(|entry| entry.pos.clone())
                        .unwrap_or_default(),
                    meaning: meanings
                        .iter()
                        .map(|entry| entry.meaning.clone())
                        .filter(|text| !text.is_empty())
                        .collect::<Vec<_>>()
                        .join("；"),
                    phonetic: if uk.is_empty() { us } else { uk },
                    sentence: examples
                        .first()
                        .map(|entry| entry.en.clone())
                        .unwrap_or_default(),
                    origin: book,
                    word,
                    created_at: at,
                });
            }
        }
    }

    entries.sort_by(|left, right| right.created_at.cmp(&left.created_at));
    entries
}

/// 取消收藏：优先按故事生词删除，再回退到词书单词。
#[tauri::command]
pub fn favorites_remove(app: AppHandle, word: String) -> bool {
    let word = word.trim();
    if word.is_empty() {
        return false;
    }

    let Some(conn) = open_vocab(&app) else {
        return false;
    };

    let mut removed = conn
        .execute(
            "DELETE FROM story_favorites WHERE word = ?1 COLLATE NOCASE",
            params![word],
        )
        .unwrap_or(0);

    if removed == 0 {
        removed = conn
            .execute(
                "UPDATE word_progress SET favorite = 0
                 WHERE word_id IN (SELECT id FROM words WHERE word = ?1 COLLATE NOCASE)",
                params![word],
            )
            .unwrap_or(0);
    }

    removed > 0
}