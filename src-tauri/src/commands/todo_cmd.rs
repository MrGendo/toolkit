use crate::services::todo;

#[tauri::command]
pub fn create_todo(
    title: String,
    description: Option<String>,
    priority: Option<String>,
    due_date: Option<String>,
) -> Result<crate::db::models::TodoItem, String> {
    todo::create_todo(
        &title,
        description.as_deref(),
        priority.as_deref().unwrap_or("medium"),
        due_date.as_deref(),
    )
}

#[tauri::command]
pub fn list_todos(filter: Option<String>) -> Result<Vec<crate::db::models::TodoItem>, String> {
    todo::list_todos(filter.as_deref().unwrap_or("all"))
}

#[tauri::command]
pub fn update_todo(
    id: i64,
    title: Option<String>,
    description: Option<String>,
    priority: Option<String>,
    due_date: Option<String>,
) -> Result<crate::db::models::TodoItem, String> {
    todo::update_todo(
        id,
        title.as_deref(),
        description.as_deref(),
        priority.as_deref(),
        due_date.as_deref(),
    )
}

#[tauri::command]
pub fn delete_todo(id: i64) -> Result<(), String> {
    todo::delete_todo(id)
}

#[tauri::command]
pub fn toggle_todo(id: i64) -> Result<crate::db::models::TodoItem, String> {
    todo::toggle_todo(id)
}

#[tauri::command]
pub fn reorder_todos(ordered_ids: Vec<i64>) -> Result<(), String> {
    todo::reorder_todos(ordered_ids)
}
