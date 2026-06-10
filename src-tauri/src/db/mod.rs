use once_cell::sync::OnceCell;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Manager, AppHandle};

static DB: OnceCell<Mutex<Connection>> = OnceCell::new();

pub fn init_db(app: &AppHandle) -> Result<(), String> {
    let db_path = get_db_path(app)?;
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;

    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")
        .map_err(|e| e.to_string())?;

    let migration = include_str!("migrations/001_init.sql");
    conn.execute_batch(migration).map_err(|e| e.to_string())?;

    let migration2 = include_str!("migrations/002_todo.sql");
    conn.execute_batch(migration2).map_err(|e| e.to_string())?;

    let migration3 = include_str!("migrations/003_fts_triggers.sql");
    conn.execute_batch(migration3).map_err(|e| e.to_string())?;

    DB.set(Mutex::new(conn))
        .map_err(|_| "Database already initialized".to_string())?;

    Ok(())
}

pub fn get_conn() -> Result<std::sync::MutexGuard<'static, Connection>, String> {
    DB.get()
        .ok_or("Database not initialized".to_string())?
        .lock()
        .map_err(|e| e.to_string())
}

fn get_db_path(app: &AppHandle) -> Result<PathBuf, String> {
    let app_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&app_dir).map_err(|e| e.to_string())?;
    Ok(app_dir.join("data.db"))
}

pub mod models {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ClipItem {
        pub id: i64,
        pub content_type: String,
        pub text_content: Option<String>,
        pub image_path: Option<String>,
        pub created_at: String,
        pub pinned: bool,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct FlashNote {
        pub id: i64,
        pub content: String,
        pub tags: Option<String>,
        pub created_at: String,
        pub exported: bool,
        pub api_sent: bool,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TodoItem {
        pub id: i64,
        pub title: String,
        pub description: Option<String>,
        pub completed: bool,
        pub priority: String,
        pub due_date: Option<String>,
        pub sort_order: i64,
        pub created_at: String,
        pub updated_at: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct TimerState {
        pub mode: String,
        pub duration_secs: u32,
        pub remaining_secs: u32,
        pub is_running: bool,
        pub sessions_completed: u32,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct SettingEntry {
        pub key: String,
        pub value: String,
    }
}
