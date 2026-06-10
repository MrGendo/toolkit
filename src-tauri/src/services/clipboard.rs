use crate::db::models::ClipItem;
use crate::db::get_conn;
use base64::Engine;
use image::ImageBuffer;
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

static MONITOR_RUNNING: AtomicBool = AtomicBool::new(false);
static MONITOR_PAUSED: AtomicBool = AtomicBool::new(false);

/// 图片在磁盘上的存储目录：%APPDATA%/com.lightweight-toolkit.app/clipboard-images/
fn images_dir() -> Result<PathBuf, String> {
    let base = dirs::data_dir()
        .ok_or_else(|| "no data dir".to_string())?
        .join("com.lightweight-toolkit.app")
        .join("clipboard-images");
    if !base.exists() {
        std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    }
    Ok(base)
}

/// 计算 image bytes 的 sha256 hex（用于去重和命名）
fn hash_image_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().iter().map(|b| format!("{:02x}", b)).collect()
}

/// 把 arboard 的 RGBA ImageData 写到磁盘，返回绝对路径（按 hash 命名，自然去重）。
fn save_image_to_disk(image: &arboard::ImageData) -> Result<(String, PathBuf), String> {
    let rgba = image.bytes.to_vec();
    let hash_hex = hash_image_bytes(&rgba);
    let dir = images_dir()?;
    let filename = format!("{}.png", hash_hex);
    let path = dir.join(&filename);

    if !path.exists() {
        let img = ImageBuffer::<image::Rgba<u8>, _>::from_raw(
            image.width as u32,
            image.height as u32,
            rgba,
        )
        .ok_or_else(|| "invalid image dimensions".to_string())?;
        img.save(&path).map_err(|e| e.to_string())?;
    }

    Ok((hash_hex, path))
}

pub fn start_monitor(app: AppHandle) {
    if MONITOR_RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }

    std::thread::spawn(move || {
        let mut clipboard = match arboard::Clipboard::new() {
            Ok(cb) => cb,
            Err(_) => return,
        };
        let mut last_text = String::new();
        let mut last_image_hash: Option<String> = None;

        while MONITOR_RUNNING.load(Ordering::SeqCst) {
            // Skip monitoring when paused (e.g. snippet copy)
            if MONITOR_PAUSED.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }

            // 同时检查图片和文本：图片优先（截图后通常没有文本）
            if let Ok(img) = clipboard.get_image() {
                let hash = hash_image_bytes(&img.bytes);
                if Some(&hash) != last_image_hash.as_ref() {
                    last_image_hash = Some(hash);
                    let _ = save_image_clip_item(&app, &img);
                }
                // 图片存在时不查 text，避免截图时同时记一条空文本/旧文本
            } else if let Ok(text) = clipboard.get_text() {
                if !text.is_empty() && text != last_text {
                    last_text = text.clone();
                    let _ = save_clip_item(&app, &text);
                }
            }

            std::thread::sleep(Duration::from_millis(300));
        }
    });
}

pub fn stop_monitor() {
    MONITOR_RUNNING.store(false, Ordering::SeqCst);
}

pub fn pause_monitor() {
    MONITOR_PAUSED.store(true, Ordering::SeqCst);
}

pub fn resume_monitor() {
    MONITOR_PAUSED.store(false, Ordering::SeqCst);
}

fn detect_content_type(text: &str) -> &'static str {
    if text.starts_with("http://") || text.starts_with("https://") {
        "url"
    } else if Path::new(text).exists() {
        "filepath"
    } else {
        "text"
    }
}

fn save_clip_item(app: &AppHandle, text: &str) -> Result<(), String> {
    let max = get_max_records()?;
    let content_type = detect_content_type(text);

    let conn = get_conn()?;

    // Deduplicate: delete old entry but preserve its pinned state
    let was_pinned: bool = conn
        .query_row(
            "SELECT pinned FROM clipboard WHERE text_content = ?1 LIMIT 1",
            rusqlite::params![text],
            |row| row.get::<_, i32>(0).map(|v| v != 0),
        )
        .unwrap_or(false);

    conn.execute(
        "DELETE FROM clipboard WHERE text_content = ?1",
        rusqlite::params![text],
    )
    .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO clipboard (content_type, text_content, pinned) VALUES (?1, ?2, ?3)",
        rusqlite::params![content_type, text, was_pinned as i32],
    )
    .map_err(|e| e.to_string())?;

    // Evict oldest records beyond the limit (keep pinned)
    evict_beyond_limit(&conn, max)?;

    let _ = app.emit("clipboard-updated", ());

    Ok(())
}

/// 保存图片到剪贴板历史。文件按 sha256 命名自然去重；DB 按 image_path 去重。
fn save_image_clip_item(app: &AppHandle, image: &arboard::ImageData) -> Result<(), String> {
    let max = get_max_records()?;
    let (_hash, path) = save_image_to_disk(image)?;
    let path_str = path.to_string_lossy().to_string();

    let conn = get_conn()?;

    // 同 path 视为同图，去重但保留 pinned 状态
    let was_pinned: bool = conn
        .query_row(
            "SELECT pinned FROM clipboard WHERE image_path = ?1 LIMIT 1",
            rusqlite::params![&path_str],
            |row| row.get::<_, i32>(0).map(|v| v != 0),
        )
        .unwrap_or(false);

    conn.execute(
        "DELETE FROM clipboard WHERE image_path = ?1",
        rusqlite::params![&path_str],
    )
    .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO clipboard (content_type, text_content, image_path, pinned) \
         VALUES ('image', NULL, ?1, ?2)",
        rusqlite::params![&path_str, was_pinned as i32],
    )
    .map_err(|e| e.to_string())?;

    evict_beyond_limit(&conn, max)?;

    let _ = app.emit("clipboard-updated", ());

    Ok(())
}

/// 把超出上限的非置顶旧记录清掉；如果它们带了图片，对应的磁盘文件也删掉（如果没被其他记录引用）。
fn evict_beyond_limit(conn: &rusqlite::Connection, max: u32) -> Result<(), String> {
    // 先找出将要被删的 image_path，以便后续清理
    let to_delete: Vec<(i64, Option<String>)> = {
        let mut stmt = conn
            .prepare(
                "SELECT id, image_path FROM clipboard \
                 WHERE pinned = 0 AND id NOT IN ( \
                     SELECT id FROM clipboard ORDER BY pinned DESC, created_at DESC LIMIT ?1 \
                 )",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(rusqlite::params![max], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, Option<String>>(1)?))
            })
            .map_err(|e| e.to_string())?;
        rows.filter_map(|r| r.ok()).collect()
    };

    conn.execute(
        "DELETE FROM clipboard WHERE pinned = 0 AND id NOT IN (
            SELECT id FROM clipboard ORDER BY pinned DESC, created_at DESC LIMIT ?1
        )",
        rusqlite::params![max],
    )
    .map_err(|e| e.to_string())?;

    // 清理孤儿图片文件
    for (_id, image_path) in to_delete {
        if let Some(p) = image_path {
            try_remove_image_if_orphan(conn, &p);
        }
    }

    Ok(())
}

/// 如果没有任何记录引用这张图，就把磁盘文件删掉。
fn try_remove_image_if_orphan(conn: &rusqlite::Connection, image_path: &str) {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM clipboard WHERE image_path = ?1",
            rusqlite::params![image_path],
            |row| row.get(0),
        )
        .unwrap_or(0);
    if count == 0 {
        let _ = std::fs::remove_file(image_path);
    }
}

fn get_max_records() -> Result<u32, String> {
    let conn = get_conn()?;
    let val: String = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'clipboard_max_records'",
            [],
            |row| row.get(0),
        )
        .unwrap_or_else(|_| "100".to_string());
    val.parse::<u32>().map_err(|e: std::num::ParseIntError| e.to_string())
}

pub fn list_clipboard(limit: u32) -> Result<Vec<ClipItem>, String> {
    let conn = get_conn()?;
    let mut stmt = conn
        .prepare(
            "SELECT id, content_type, text_content, image_path, created_at, pinned \
             FROM clipboard ORDER BY pinned DESC, created_at DESC LIMIT ?1",
        )
        .map_err(|e| e.to_string())?;

    let items = stmt
        .query_map(rusqlite::params![limit], |row| {
            Ok(ClipItem {
                id: row.get(0)?,
                content_type: row.get(1)?,
                text_content: row.get(2)?,
                image_path: row.get(3)?,
                created_at: row.get(4)?,
                pinned: row.get::<_, i32>(5)? != 0,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(items)
}

pub fn search_clipboard(query: &str) -> Result<Vec<ClipItem>, String> {
    let conn = get_conn()?;
    let fts_query = format!("{}*", query);

    let mut stmt = conn
        .prepare(
            "SELECT c.id, c.content_type, c.text_content, c.image_path, c.created_at, c.pinned \
             FROM clipboard c \
             JOIN clipboard_fts f ON f.rowid = c.id \
             WHERE clipboard_fts MATCH ?1 \
             ORDER BY c.pinned DESC, c.created_at DESC LIMIT 50",
        )
        .map_err(|e| e.to_string())?;

    let items = stmt
        .query_map(rusqlite::params![fts_query], |row| {
            Ok(ClipItem {
                id: row.get(0)?,
                content_type: row.get(1)?,
                text_content: row.get(2)?,
                image_path: row.get(3)?,
                created_at: row.get(4)?,
                pinned: row.get::<_, i32>(5)? != 0,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(items)
}

pub fn write_clipboard(id: i64) -> Result<(), String> {
    let conn = get_conn()?;

    // 优先查 image_path，没有再 fallback 到 text
    let (image_path, text): (Option<String>, String) = conn
        .query_row(
            "SELECT image_path, COALESCE(text_content, '') FROM clipboard WHERE id = ?1",
            rusqlite::params![id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|e| e.to_string())?;

    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;

    if let Some(path) = image_path {
        let img = image::open(&path).map_err(|e| e.to_string())?;
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        let image_data = arboard::ImageData {
            width: w as usize,
            height: h as usize,
            bytes: Cow::Owned(rgba.into_raw()),
        };
        clipboard.set_image(image_data).map_err(|e| e.to_string())?;
    } else {
        clipboard.set_text(&text).map_err(|e| e.to_string())?;
    }

    Ok(())
}

pub fn delete_clipboard(id: i64) -> Result<(), String> {
    let conn = get_conn()?;
    let image_path: Option<String> = conn
        .query_row(
            "SELECT image_path FROM clipboard WHERE id = ?1",
            rusqlite::params![id],
            |row| row.get(0),
        )
        .ok()
        .flatten();

    conn.execute("DELETE FROM clipboard WHERE id = ?1", rusqlite::params![id])
        .map_err(|e| e.to_string())?;

    if let Some(p) = image_path {
        try_remove_image_if_orphan(&conn, &p);
    }

    Ok(())
}

pub fn toggle_pin_clipboard(id: i64) -> Result<bool, String> {
    let conn = get_conn()?;
    let pinned: bool = conn
        .query_row(
            "SELECT pinned FROM clipboard WHERE id = ?1",
            rusqlite::params![id],
            |row| row.get::<_, i32>(0).map(|v| v != 0),
        )
        .map_err(|e| e.to_string())?;

    conn.execute(
        "UPDATE clipboard SET pinned = ?1 WHERE id = ?2",
        rusqlite::params![!pinned as i32, id],
    )
    .map_err(|e| e.to_string())?;

    Ok(!pinned)
}

pub fn clear_clipboard() -> Result<(), String> {
    let conn = get_conn()?;

    // 收集所有要清的非置顶记录的 image_path
    let image_paths: Vec<String> = {
        let mut stmt = conn
            .prepare(
                "SELECT DISTINCT image_path FROM clipboard \
                 WHERE pinned = 0 AND image_path IS NOT NULL",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        let mut v = Vec::new();
        for r in rows {
            if let Ok(p) = r {
                v.push(p);
            }
        }
        v
    };

    conn.execute("DELETE FROM clipboard WHERE pinned = 0", [])
        .map_err(|e| e.to_string())?;

    // 清理孤儿图片（没被置顶项引用的）
    for p in image_paths {
        try_remove_image_if_orphan(&conn, &p);
    }

    Ok(())
}

/// 读取图片，返回 base64 data URL（前端直接当 src 用）。
pub fn read_clipboard_image(id: i64) -> Result<Option<String>, String> {
    let conn = get_conn()?;
    let path: Option<String> = conn
        .query_row(
            "SELECT image_path FROM clipboard WHERE id = ?1",
            rusqlite::params![id],
            |row| row.get(0),
        )
        .ok()
        .flatten();

    let Some(path) = path else { return Ok(None); };

    let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Ok(Some(format!("data:image/png;base64,{}", b64)))
}

pub fn update_max_records(max: u32) -> Result<(), String> {
    let conn = get_conn()?;
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('clipboard_max_records', ?1)",
        rusqlite::params![max.to_string()],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
