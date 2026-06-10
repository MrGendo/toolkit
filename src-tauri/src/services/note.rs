use crate::db::get_conn;
use crate::db::models::FlashNote;
use std::fs;
use std::path::PathBuf;

pub fn save_note(content: &str, tags: Option<&str>) -> Result<i64, String> {
    let conn = get_conn()?;
    conn.execute(
        "INSERT INTO flash_notes (content, tags) VALUES (?1, ?2)",
        rusqlite::params![content, tags],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

pub fn list_notes(limit: u32) -> Result<Vec<FlashNote>, String> {
    let conn = get_conn()?;
    let mut stmt = conn
        .prepare(
            "SELECT id, content, tags, created_at, exported, api_sent \
             FROM flash_notes ORDER BY created_at DESC LIMIT ?1",
        )
        .map_err(|e| e.to_string())?;

    let notes = stmt
        .query_map(rusqlite::params![limit], |row| {
            Ok(FlashNote {
                id: row.get(0)?,
                content: row.get(1)?,
                tags: row.get(2)?,
                created_at: row.get(3)?,
                exported: row.get::<_, i32>(4)? != 0,
                api_sent: row.get::<_, i32>(5)? != 0,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(notes)
}

pub fn search_notes(query: &str) -> Result<Vec<FlashNote>, String> {
    let conn = get_conn()?;
    let fts_query = format!("{}*", query);

    let mut stmt = conn
        .prepare(
            "SELECT n.id, n.content, n.tags, n.created_at, n.exported, n.api_sent \
             FROM flash_notes n \
             JOIN flash_notes_fts f ON f.rowid = n.id \
             WHERE flash_notes_fts MATCH ?1 \
             ORDER BY n.created_at DESC LIMIT 50",
        )
        .map_err(|e| e.to_string())?;

    let notes = stmt
        .query_map(rusqlite::params![fts_query], |row| {
            Ok(FlashNote {
                id: row.get(0)?,
                content: row.get(1)?,
                tags: row.get(2)?,
                created_at: row.get(3)?,
                exported: row.get::<_, i32>(4)? != 0,
                api_sent: row.get::<_, i32>(5)? != 0,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(notes)
}

pub fn delete_note(id: i64) -> Result<(), String> {
    let conn = get_conn()?;
    conn.execute("DELETE FROM flash_notes WHERE id = ?1", rusqlite::params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

type NoteRow = (i64, String, Option<String>, String);

fn fetch_all_notes() -> Result<Vec<NoteRow>, String> {
    let conn = get_conn()?;
    let mut stmt = conn
        .prepare("SELECT id, content, tags, created_at FROM flash_notes ORDER BY created_at DESC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, String>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

fn fetch_notes_by_ids(ids: &[i64]) -> Result<Vec<NoteRow>, String> {
    let conn = get_conn()?;
    let placeholders: Vec<String> = ids.iter().map(|_| "?".to_string()).collect();
    let query = format!(
        "SELECT id, content, tags, created_at FROM flash_notes WHERE id IN ({})",
        placeholders.join(",")
    );
    let params: Vec<Box<dyn rusqlite::types::ToSql>> = ids
        .iter()
        .map(|id| Box::new(*id) as Box<dyn rusqlite::types::ToSql>)
        .collect();
    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();

    let mut stmt = conn.prepare(&query).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(param_refs.as_slice(), |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, String>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

pub fn export_notes_markdown(ids: Option<Vec<i64>>) -> Result<String, String> {
    let notes = if let Some(ref id_list) = ids {
        fetch_notes_by_ids(id_list)?
    } else {
        fetch_all_notes()?
    };

    let mut md = String::from("# 闪念笔记导出\n\n");
    let export_time = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    md.push_str(&format!("> 导出时间: {}\n\n---\n\n", export_time));

    for (_id, content, tags, created_at) in &notes {
        let tag_str = tags
            .as_ref()
            .map(|t| format!(" `[{}]`", t))
            .unwrap_or_default();
        md.push_str(&format!("### {}{}\n\n{}\n\n---\n\n", created_at, tag_str, content));
    }

    // Write to file
    let filename = format!("flash_notes_{}.md", chrono::Local::now().format("%Y%m%d_%H%M%S"));
    let export_dir = dirs::desktop_dir().unwrap_or_else(|| PathBuf::from("."));
    let filepath = export_dir.join(&filename);
    fs::write(&filepath, &md).map_err(|e| e.to_string())?;

    // Mark as exported
    {
        let conn = get_conn()?;
        if let Some(id_list) = ids {
            for id in id_list {
                let _ = conn.execute(
                    "UPDATE flash_notes SET exported = 1 WHERE id = ?1",
                    rusqlite::params![id],
                );
            }
        } else {
            let _ = conn.execute("UPDATE flash_notes SET exported = 1", []);
        }
    }

    Ok(filepath.to_string_lossy().to_string())
}

pub fn get_note_content(note_id: i64) -> Result<String, String> {
    let conn = get_conn()?;
    let content: String = conn
        .query_row(
            "SELECT content FROM flash_notes WHERE id = ?1",
            rusqlite::params![note_id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    Ok(content)
}

pub fn mark_note_api_sent(note_id: i64) -> Result<(), String> {
    let conn = get_conn()?;
    conn.execute(
        "UPDATE flash_notes SET api_sent = 1 WHERE id = ?1",
        rusqlite::params![note_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn update_note(note_id: i64, content: &str, tags: Option<&str>) -> Result<(), String> {
    let conn = get_conn()?;
    conn.execute(
        "UPDATE flash_notes SET content = ?1, tags = ?2 WHERE id = ?3",
        rusqlite::params![content, tags, note_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
