use crate::services::note;

#[tauri::command]
pub fn save_flash_note(content: String, tags: Option<String>) -> Result<i64, String> {
    note::save_note(&content, tags.as_deref())
}

#[tauri::command]
pub fn list_flash_notes(limit: Option<u32>) -> Result<Vec<crate::db::models::FlashNote>, String> {
    note::list_notes(limit.unwrap_or(50))
}

#[tauri::command]
pub fn search_flash_notes(query: String) -> Result<Vec<crate::db::models::FlashNote>, String> {
    note::search_notes(&query)
}

#[tauri::command]
pub fn delete_flash_note(id: i64) -> Result<(), String> {
    note::delete_note(id)
}

#[tauri::command]
pub fn export_notes_markdown(ids: Option<Vec<i64>>) -> Result<String, String> {
    note::export_notes_markdown(ids)
}

#[tauri::command]
pub async fn send_note_to_api(note_id: i64, endpoint: String, token: Option<String>) -> Result<(), String> {
    // Fetch content synchronously (drop the DB guard before .await)
    let content = note::get_note_content(note_id)?;

    let client = reqwest::Client::new();
    let mut req = client.post(&endpoint).json(&serde_json::json!({
        "content": content,
        "source": "lightweight-toolkit"
    }));

    if let Some(ref t) = token {
        req = req.header("Authorization", format!("Bearer {}", t));
    }

    req.send()
        .await
        .map_err(|e| e.to_string())?;

    // Mark as sent (separate DB call after the .await)
    note::mark_note_api_sent(note_id)?;

    Ok(())
}

#[tauri::command]
pub fn update_flash_note(id: i64, content: String, tags: Option<String>) -> Result<(), String> {
    note::update_note(id, &content, tags.as_deref())
}
