use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

const DATA_FILES: [&str; 11] = [
    "credentials.bin",
    "session.json",
    "auth_fail.json",
    "zhihu.bin",
    "llm.bin",
    "stories.db",
    "stories.db-wal",
    "stories.db-shm",
    "vocab.db",
    "vocab.db-wal",
    "vocab.db-shm",
];

const LOCATION_FILE: &str = "location.json";

#[derive(Serialize, Deserialize, Default)]
struct Location {
    #[serde(default)]
    data_dir: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PathsInfo {
    data_dir: String,
    default_dir: String,
    is_custom: bool,
}

fn bootstrap_dir(app: &AppHandle) -> PathBuf {
    app.path()
        .app_config_dir()
        .unwrap_or_else(|_| std::env::temp_dir().join("slackcat"))
}

fn location_path(app: &AppHandle) -> PathBuf {
    bootstrap_dir(app).join(LOCATION_FILE)
}

fn read_location(app: &AppHandle) -> Location {
    let path = location_path(app);
    let Ok(text) = fs::read_to_string(path) else {
        return Location::default();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

fn write_location(app: &AppHandle, location: &Location) -> Result<(), String> {
    let dir = bootstrap_dir(app);
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let text = serde_json::to_string_pretty(location).map_err(|error| error.to_string())?;
    fs::write(dir.join(LOCATION_FILE), text).map_err(|error| error.to_string())
}

fn is_usable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }

    let probe = dir.join(".write-probe");
    if fs::write(&probe, b"ok").is_err() {
        return false;
    }

    let _ = fs::remove_file(&probe);
    true
}

fn portable_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.join("data");
    is_usable(&dir).then_some(dir)
}

fn default_dir(app: &AppHandle) -> PathBuf {
    portable_dir().unwrap_or_else(|| {
        let dir = bootstrap_dir(app);
        let _ = fs::create_dir_all(&dir);
        dir
    })
}

fn custom_dir(app: &AppHandle) -> Option<PathBuf> {
    let raw = read_location(app).data_dir?;
    let trimmed = raw.trim().to_string();
    if trimmed.is_empty() {
        return None;
    }
    Some(PathBuf::from(trimmed))
}

pub fn data_dir(app: &AppHandle) -> PathBuf {
    if let Some(dir) = custom_dir(app) {
        if is_usable(&dir) {
            return dir;
        }
    }

    default_dir(app)
}

fn move_file(source: &Path, destination: &Path) {
    if !source.exists() || destination.exists() {
        return;
    }

    if fs::rename(source, destination).is_err() {
        if fs::copy(source, destination).is_ok() {
            let _ = fs::remove_file(source);
        }
    }
}

fn migrate(from: &Path, to: &Path) {
    if from == to {
        return;
    }

    for name in DATA_FILES {
        move_file(&from.join(name), &to.join(name));
    }
}

pub fn init(app: &AppHandle) {
    let target = data_dir(app);

    let legacy = bootstrap_dir(app);
    if legacy != target {
        migrate(&legacy, &target);
    }

    if let Ok(cache) = app.path().app_cache_dir() {
        migrate(&cache, &target);
    }
}

#[tauri::command]
pub fn paths_info(app: AppHandle) -> PathsInfo {
    let current = data_dir(&app);
    let default = default_dir(&app);

    PathsInfo {
        is_custom: current != default && custom_dir(&app).is_some(),
        data_dir: current.to_string_lossy().to_string(),
        default_dir: default.to_string_lossy().to_string(),
    }
}

#[tauri::command]
pub fn set_data_dir(app: AppHandle, path: Option<String>) -> Result<PathsInfo, String> {
    let current = data_dir(&app);

    match path.map(|value| value.trim().to_string()).filter(|value| !value.is_empty()) {
        Some(target) => {
            let target = PathBuf::from(target);

            if !is_usable(&target) {
                return Err(format!("目录不可写：{}", target.to_string_lossy()));
            }

            migrate(&current, &target);
            write_location(
                &app,
                &Location {
                    data_dir: Some(target.to_string_lossy().to_string()),
                },
            )?;
        }
        None => {
            let target = default_dir(&app);
            migrate(&current, &target);
            write_location(&app, &Location::default())?;
        }
    }

    Ok(paths_info(app))
}
