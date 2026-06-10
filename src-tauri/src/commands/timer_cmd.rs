use crate::services::timer;
use tauri::AppHandle;

#[tauri::command]
pub fn start_pomodoro(app: AppHandle, mode: String, minutes: Option<u32>) -> Result<(), String> {
    let mins = minutes.unwrap_or(match mode.as_str() {
        "focus" => 25,
        "short_break" => 5,
        "long_break" => 15,
        _ => 25,
    });
    timer::start_timer(app, &mode, mins)
}

#[tauri::command]
pub fn stop_pomodoro() -> Result<(), String> {
    timer::stop_timer();
    Ok(())
}

#[tauri::command]
pub fn reset_pomodoro() -> Result<(), String> {
    timer::reset_timer();
    Ok(())
}

#[tauri::command]
pub fn get_pomodoro_state() -> timer::TimerInfo {
    timer::get_timer_info()
}

#[tauri::command]
pub fn get_pomodoro_stats() -> Result<serde_json::Value, String> {
    timer::get_today_stats()
}

#[tauri::command]
pub fn get_pomodoro_settings() -> Result<serde_json::Value, String> {
    timer::get_settings()
}

#[tauri::command]
pub fn update_pomodoro_settings(
    focus_minutes: u32,
    short_break_minutes: u32,
    long_break_minutes: u32,
    long_break_interval: u32,
) -> Result<(), String> {
    timer::update_settings(focus_minutes, short_break_minutes, long_break_minutes, long_break_interval)
}
