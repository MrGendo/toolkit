use crate::db::{get_conn, models::TodoItem};

fn row_to_todo(row: &rusqlite::Row) -> rusqlite::Result<TodoItem> {
    Ok(TodoItem {
        id: row.get("id")?,
        title: row.get("title")?,
        description: row.get("description")?,
        completed: row.get::<_, i64>("completed")? != 0,
        priority: row.get("priority")?,
        due_date: row.get("due_date")?,
        sort_order: row.get("sort_order")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
    })
}

pub fn create_todo(
    title: &str,
    description: Option<&str>,
    priority: &str,
    due_date: Option<&str>,
) -> Result<TodoItem, String> {
    let conn = get_conn()?;
    let max_order: i64 = conn
        .query_row("SELECT COALESCE(MAX(sort_order), -1) FROM todos", [], |row| {
            row.get(0)
        })
        .unwrap_or(-1);

    conn.execute(
        "INSERT INTO todos (title, description, priority, due_date, sort_order) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![title, description, priority, due_date, max_order + 1],
    )
    .map_err(|e| e.to_string())?;

    let id = conn.last_insert_rowid();

    // Use same conn to avoid deadlock (Mutex is not reentrant)
    conn.query_row(
        "SELECT * FROM todos WHERE id = ?",
        rusqlite::params![id],
        row_to_todo,
    )
    .map_err(|e| e.to_string())
}

pub fn list_todos(filter: &str) -> Result<Vec<TodoItem>, String> {
    let conn = get_conn()?;
    let sql = match filter {
        "active" => "SELECT * FROM todos WHERE completed = 0 ORDER BY sort_order ASC, created_at DESC",
        "completed" => "SELECT * FROM todos WHERE completed = 1 ORDER BY updated_at DESC",
        "all" | _ => "SELECT * FROM todos ORDER BY completed ASC, sort_order ASC, created_at DESC",
    };

    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let items = stmt
        .query_map([], row_to_todo)
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(items)
}

pub fn update_todo(
    id: i64,
    title: Option<&str>,
    description: Option<&str>,
    priority: Option<&str>,
    due_date: Option<&str>,
) -> Result<TodoItem, String> {
    let conn = get_conn()?;

    // Build dynamic UPDATE query
    let mut sets = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(t) = title {
        sets.push("title = ?");
        params.push(Box::new(t.to_string()));
    }
    if let Some(d) = description {
        sets.push("description = ?");
        params.push(Box::new(d.to_string()));
    }
    if let Some(p) = priority {
        sets.push("priority = ?");
        params.push(Box::new(p.to_string()));
    }
    if let Some(dd) = due_date {
        sets.push("due_date = ?");
        params.push(Box::new(dd.to_string()));
    }

    if sets.is_empty() {
        // No fields to update, just read current state
        return conn
            .query_row("SELECT * FROM todos WHERE id = ?", rusqlite::params![id], row_to_todo)
            .map_err(|e| e.to_string());
    }

    sets.push("updated_at = datetime('now', 'localtime')");

    let sql = format!(
        "UPDATE todos SET {} WHERE id = ?",
        sets.join(", ")
    );

    params.push(Box::new(id));

    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    conn.execute(&sql, param_refs.as_slice())
        .map_err(|e| e.to_string())?;

    // Use same conn to avoid deadlock
    conn.query_row(
        "SELECT * FROM todos WHERE id = ?",
        rusqlite::params![id],
        row_to_todo,
    )
    .map_err(|e| e.to_string())
}

pub fn toggle_todo(id: i64) -> Result<TodoItem, String> {
    let conn = get_conn()?;
    conn.execute(
        "UPDATE todos SET completed = CASE WHEN completed = 0 THEN 1 ELSE 0 END, updated_at = datetime('now', 'localtime') WHERE id = ?",
        rusqlite::params![id],
    )
    .map_err(|e| e.to_string())?;

    // Use same conn to avoid deadlock
    conn.query_row(
        "SELECT * FROM todos WHERE id = ?",
        rusqlite::params![id],
        row_to_todo,
    )
    .map_err(|e| e.to_string())
}

pub fn delete_todo(id: i64) -> Result<(), String> {
    let conn = get_conn()?;
    conn.execute("DELETE FROM todos WHERE id = ?", rusqlite::params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn reorder_todos(ordered_ids: Vec<i64>) -> Result<(), String> {
    let conn = get_conn()?;
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    for (idx, id) in ordered_ids.iter().enumerate() {
        tx.execute(
            "UPDATE todos SET sort_order = ? WHERE id = ?",
            rusqlite::params![idx as i64, id],
        )
        .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}
