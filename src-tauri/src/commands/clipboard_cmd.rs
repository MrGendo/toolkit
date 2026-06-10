use crate::services::clipboard;

#[tauri::command]
pub fn list_clipboard(limit: Option<u32>) -> Result<Vec<crate::db::models::ClipItem>, String> {
    clipboard::list_clipboard(limit.unwrap_or(100))
}

#[tauri::command]
pub fn search_clipboard(query: String) -> Result<Vec<crate::db::models::ClipItem>, String> {
    clipboard::search_clipboard(&query)
}

#[tauri::command]
pub fn write_clipboard(id: i64) -> Result<(), String> {
    clipboard::write_clipboard(id)
}

#[tauri::command]
pub fn delete_clipboard(id: i64) -> Result<(), String> {
    clipboard::delete_clipboard(id)
}

#[tauri::command]
pub fn toggle_pin_clipboard(id: i64) -> Result<bool, String> {
    clipboard::toggle_pin_clipboard(id)
}

#[tauri::command]
pub fn clear_clipboard() -> Result<(), String> {
    clipboard::clear_clipboard()
}

#[tauri::command]
pub fn update_max_records(max: u32) -> Result<(), String> {
    clipboard::update_max_records(max)
}

#[tauri::command]
pub fn read_clipboard_image(id: i64) -> Result<Option<String>, String> {
    clipboard::read_clipboard_image(id)
}
