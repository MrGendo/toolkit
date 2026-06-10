use crate::db::get_conn;
use crate::services;

#[tauri::command]
pub fn get_setting(key: String) -> Result<Option<String>, String> {
    let conn = get_conn()?;
    let result = conn
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            rusqlite::params![key],
            |row| row.get::<_, String>(0),
        )
        .ok();
    Ok(result)
}

#[tauri::command]
pub fn save_setting(key: String, value: String) -> Result<(), String> {
    let conn = get_conn()?;
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        rusqlite::params![key, value],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// 在退出前根据设置清空剪贴板历史（保留置顶项）。
/// 设置键 `clear_on_exit` 取值 "true"/"false"，默认 "true"。
pub fn maybe_clear_clipboard_on_exit() {
    let clear = get_setting("clear_on_exit".to_string())
        .ok()
        .flatten()
        .map(|v| v != "false") // 默认 true，只有显式 "false" 才不清
        .unwrap_or(true);
    if clear {
        let _ = services::clipboard::clear_clipboard();
    }
}

#[tauri::command]
pub fn quit_app(_app: tauri::AppHandle) -> Result<(), String> {
    maybe_clear_clipboard_on_exit();
    services::clipboard::stop_monitor();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(100));
        std::process::exit(0);
    });
    Ok(())
}
