use crate::services::music;

#[tauri::command]
pub fn scan_music(folder: String) -> Result<Vec<music::Song>, String> {
    Ok(music::scan_folder(&folder))
}

#[tauri::command]
pub fn music_play(path: String) -> Result<(), String> {
    music::play(&path)
}

#[tauri::command]
pub fn music_pause() -> Result<(), String> {
    music::pause()
}

#[tauri::command]
pub fn music_resume() -> Result<(), String> {
    music::resume()
}

#[tauri::command]
pub fn music_stop() -> Result<(), String> {
    music::stop()
}

#[tauri::command]
pub fn music_set_volume(volume: f32) -> Result<(), String> {
    music::set_volume(volume)
}

#[tauri::command]
pub fn music_seek(secs: f64) -> Result<(), String> {
    music::seek(secs)
}

#[tauri::command]
pub fn music_get_state() -> Result<music::PlayerState, String> {
    Ok(music::get_state())
}
