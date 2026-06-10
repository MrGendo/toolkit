use crate::db::get_conn;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use rodio::Source;

static REMAINING: AtomicU32 = AtomicU32::new(0);
static DURATION: AtomicU32 = AtomicU32::new(25 * 60);
static RUNNING: AtomicBool = AtomicBool::new(false);
static SESSIONS: AtomicU32 = AtomicU32::new(0);
// Use AtomicU8 for mode: 0=focus, 1=short_break, 2=long_break
static MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

fn mode_to_string(mode: u8) -> &'static str {
    match mode {
        0 => "focus",
        1 => "short_break",
        2 => "long_break",
        _ => "focus",
    }
}

fn string_to_mode(s: &str) -> u8 {
    match s {
        "focus" => 0,
        "short_break" => 1,
        "long_break" => 2,
        _ => 0,
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TimerInfo {
    pub mode: String,
    pub duration_secs: u32,
    pub remaining_secs: u32,
    pub is_running: bool,
    pub sessions_completed: u32,
}

pub fn get_timer_info() -> TimerInfo {
    TimerInfo {
        mode: mode_to_string(MODE.load(Ordering::SeqCst)).to_string(),
        duration_secs: DURATION.load(Ordering::SeqCst),
        remaining_secs: REMAINING.load(Ordering::SeqCst),
        is_running: RUNNING.load(Ordering::SeqCst),
        sessions_completed: SESSIONS.load(Ordering::SeqCst),
    }
}

pub fn start_timer(app: AppHandle, mode: &str, minutes: u32) -> Result<(), String> {
    stop_timer();

    let secs = minutes * 60;
    MODE.store(string_to_mode(mode), Ordering::SeqCst);
    DURATION.store(secs, Ordering::SeqCst);
    REMAINING.store(secs, Ordering::SeqCst);
    RUNNING.store(true, Ordering::SeqCst);

    let app_clone = app.clone();
    let mode_str = mode.to_string();

    // Log session start
    let _ = log_session_start(&mode_str, secs);

    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(1));

            if !RUNNING.load(Ordering::SeqCst) {
                break;
            }

            let remaining = REMAINING.load(Ordering::SeqCst);
            if remaining == 0 {
                RUNNING.store(false, Ordering::SeqCst);

                if mode_str == "focus" {
                    let sessions = SESSIONS.fetch_add(1, Ordering::SeqCst) + 1;
                    let _ = log_session_end(&mode_str, true);

                    // Read user settings for break durations
                    let long_break_interval = get_setting_val("pomodoro_long_break_interval", 4);
                    let short_break_mins = get_setting_val("pomodoro_short_break_minutes", 5);
                    let long_break_mins = get_setting_val("pomodoro_long_break_minutes", 15);
                    let _focus_mins = get_setting_val("pomodoro_focus_minutes", 25);

                    let (break_mode, break_mins) = if sessions % long_break_interval == 0 {
                        ("long_break", long_break_mins)
                    } else {
                        ("short_break", short_break_mins)
                    };

                    let _ = app_clone.emit(
                        "timer-completed",
                        serde_json::json!({
                            "mode": mode_str,
                            "sessions": sessions,
                            "next_mode": break_mode,
                            "next_minutes": break_mins,
                        }),
                    );
                } else {
                    let _ = log_session_end(&mode_str, true);
                    let focus_mins = get_setting_val("pomodoro_focus_minutes", 25);
                    let _ = app_clone.emit(
                        "timer-completed",
                        serde_json::json!({
                            "mode": mode_str,
                            "sessions": SESSIONS.load(Ordering::SeqCst),
                            "next_mode": "focus",
                            "next_minutes": focus_mins,
                        }),
                    );
                }

                play_notification_sound(&app_clone);
                break;
            }

            REMAINING.store(remaining - 1, Ordering::SeqCst);

            let _ = app_clone.emit(
                "timer-tick",
                serde_json::json!({
                    "remaining": remaining - 1,
                    "total": DURATION.load(Ordering::SeqCst),
                }),
            );
        }
    });

    Ok(())
}

pub fn stop_timer() {
    RUNNING.store(false, Ordering::SeqCst);
}

pub fn reset_timer() {
    stop_timer();
    REMAINING.store(DURATION.load(Ordering::SeqCst), Ordering::SeqCst);
}

fn log_session_start(mode: &str, duration: u32) -> Result<(), String> {
    let conn = get_conn()?;
    conn.execute(
        "INSERT INTO pomodoro_sessions (mode, duration, started_at) VALUES (?1, ?2, datetime('now', 'localtime'))",
        rusqlite::params![mode, duration],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn log_session_end(_mode: &str, completed: bool) -> Result<(), String> {
    let conn = get_conn()?;
    conn.execute(
        "UPDATE pomodoro_sessions SET ended_at = datetime('now', 'localtime'), completed = ?1 \
         WHERE ended_at IS NULL ORDER BY started_at DESC LIMIT 1",
        rusqlite::params![completed as i32],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn get_today_stats() -> Result<serde_json::Value, String> {
    let conn = get_conn()?;
    let total_sessions: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM pomodoro_sessions WHERE completed = 1 AND date(started_at) = date('now', 'localtime')",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    let total_minutes: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(duration), 0) / 60 FROM pomodoro_sessions WHERE completed = 1 AND date(started_at) = date('now', 'localtime')",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    Ok(serde_json::json!({
        "sessions": total_sessions,
        "total_minutes": total_minutes,
    }))
}

fn play_notification_sound(app: &AppHandle) {
    // Try rodio for a simple beep
    let _ = (|| -> Result<(), Box<dyn std::error::Error>> {
        let (_stream, stream_handle) = rodio::OutputStream::try_default()?;
        let sink = rodio::Sink::try_new(&stream_handle)?;
        let source = rodio::source::SineWave::new(880.0)
            .amplify(0.3)
            .take_duration(Duration::from_millis(200));
        sink.append(source);
        std::thread::sleep(Duration::from_millis(500));
        Ok(())
    })();

    // Emit notification event to frontend
    let _ = app.emit(
        "timer-notification",
        serde_json::json!({
            "title": "番茄钟",
            "body": "计时结束！休息一下吧 🍅",
        }),
    );
}

pub fn update_settings(focus_mins: u32, short_break_mins: u32, long_break_mins: u32, long_break_interval: u32) -> Result<(), String> {
    let conn = get_conn()?;
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('pomodoro_focus_minutes', ?1)",
        rusqlite::params![focus_mins.to_string()],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('pomodoro_short_break_minutes', ?1)",
        rusqlite::params![short_break_mins.to_string()],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('pomodoro_long_break_minutes', ?1)",
        rusqlite::params![long_break_mins.to_string()],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES ('pomodoro_long_break_interval', ?1)",
        rusqlite::params![long_break_interval.to_string()],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn get_settings() -> Result<serde_json::Value, String> {
    let conn = get_conn()?;
    let get = |key: &str, default: u32| -> u32 {
        conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            rusqlite::params![key],
            |row| row.get::<_, String>(0),
        )
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
    };

    Ok(serde_json::json!({
        "focus_minutes": get("pomodoro_focus_minutes", 25),
        "short_break_minutes": get("pomodoro_short_break_minutes", 5),
        "long_break_minutes": get("pomodoro_long_break_minutes", 15),
        "long_break_interval": get("pomodoro_long_break_interval", 4),
    }))
}

fn get_setting_val(key: &str, default: u32) -> u32 {
    get_conn()
        .ok()
        .and_then(|conn| {
            conn.query_row(
                "SELECT value FROM settings WHERE key = ?1",
                rusqlite::params![key],
                |row| row.get::<_, String>(0),
            )
            .ok()
        })
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}
