//! 本地音乐播放器服务。
//!
//! 架构：用 mpsc channel 把前端命令送到一个**专用的音频线程**，
//! 该线程独占 rodio 的 OutputStream + Sink。
//! rodio 的 OutputStream 在某些平台不是 Send，所以用专用线程最稳。
//!
//! 线程用 recv_timeout(400ms) 同时干两件事：
//!   1. 收命令 → 操控 Sink
//!   2. 超时 → 用 sink.get_pos() 刷新进度原子量
//!
//! 前端 500ms 轮询 music_get_state() 读取进度。

use once_cell::sync::Lazy;
use rodio::Source;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender};
use std::sync::Mutex;
use std::time::Duration;

/// 支持的音频格式（rodio 默认 feature 已覆盖 mp3/flac/wav/vorbis）
const AUDIO_EXTS: &[&str] = &["mp3", "flac", "wav", "ogg", "oga"];

// ===== 命令通道（懒初始化） =====
static TX: Lazy<Mutex<Option<SyncSender<Cmd>>>> = Lazy::new(|| Mutex::new(None));

// ===== 状态原子量（前端轮询读） =====
static POSITION_SECS: AtomicU32 = AtomicU32::new(0);
static DURATION_SECS: AtomicU32 = AtomicU32::new(0);
static IS_PAUSED: AtomicBool = AtomicBool::new(false);
/// sink 为空：表示没在播任何东西（停了 / 播完了）
static IS_EMPTY: AtomicBool = AtomicBool::new(true);

#[derive(Debug)]
enum Cmd {
    Play(PathBuf),
    Pause,
    Resume,
    Stop,
    SetVolume(f32),
    Seek(Duration),
}

#[derive(Serialize, Clone)]
pub struct Song {
    pub path: String,
    pub title: String,
    pub duration_secs: Option<f64>,
}

#[derive(Serialize)]
pub struct PlayerState {
    pub position_secs: u32,
    pub duration_secs: u32,
    pub is_paused: bool,
    pub is_empty: bool,
}

/// 扫描目录顶层（不递归）的音频文件，按文件名排序。
pub fn scan_folder(dir: &str) -> Vec<Song> {
    let path = Path::new(dir);
    let mut songs = Vec::new();
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            let is_audio = p
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| AUDIO_EXTS.contains(&e.to_lowercase().as_str()))
                .unwrap_or(false);
            if !is_audio {
                continue;
            }
            let title = p
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("未知")
                .to_string();
            songs.push(Song {
                path: p.to_string_lossy().to_string(),
                title,
                duration_secs: probe_duration(&p),
            });
        }
    }
    songs.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    songs
}

/// 尝试解码读时长（失败返回 None，前端显示为 --:--）。
fn probe_duration(path: &Path) -> Option<f64> {
    let file = std::fs::File::open(path).ok()?;
    let decoder = rodio::Decoder::new(std::io::BufReader::new(file)).ok()?;
    decoder.total_duration().map(|d| d.as_secs_f64())
}

pub fn get_state() -> PlayerState {
    PlayerState {
        position_secs: POSITION_SECS.load(Ordering::SeqCst),
        duration_secs: DURATION_SECS.load(Ordering::SeqCst),
        is_paused: IS_PAUSED.load(Ordering::SeqCst),
        is_empty: IS_EMPTY.load(Ordering::SeqCst),
    }
}

fn ensure_thread() -> Option<SyncSender<Cmd>> {
    let mut g = TX.lock().ok()?;
    if g.is_none() {
        let (tx, rx) = sync_channel::<Cmd>(64);
        std::thread::spawn(move || audio_loop(rx));
        *g = Some(tx);
    }
    g.clone()
}

/// 专用音频线程：独占 OutputStream + Sink，循环收命令/刷新进度。
fn audio_loop(rx: Receiver<Cmd>) {
    let (_stream, handle) = match rodio::OutputStream::try_default() {
        Ok(x) => x,
        Err(e) => {
            eprintln!("music: open output stream failed: {}", e);
            return;
        }
    };
    // _stream 必须存活，drop 后音频就停；放在本线程作用域内即可
    let sink = match rodio::Sink::try_new(&handle) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("music: create sink failed: {}", e);
            return;
        }
    };
    sink.set_volume(0.7);

    loop {
        match rx.recv_timeout(Duration::from_millis(400)) {
            Ok(Cmd::Play(path)) => {
                sink.stop();
                let file = match std::fs::File::open(&path) {
                    Ok(f) => std::io::BufReader::new(f),
                    Err(_) => continue,
                };
                match rodio::Decoder::new(file) {
                    Ok(decoder) => {
                        let dur = decoder.total_duration().map(|d| d.as_secs() as u32).unwrap_or(0);
                        DURATION_SECS.store(dur, Ordering::SeqCst);
                        POSITION_SECS.store(0, Ordering::SeqCst);
                        IS_EMPTY.store(false, Ordering::SeqCst);
                        IS_PAUSED.store(false, Ordering::SeqCst);
                        sink.append(decoder);
                    }
                    Err(e) => eprintln!("music: decode failed: {}", e),
                }
            }
            Ok(Cmd::Pause) => {
                sink.pause();
                IS_PAUSED.store(true, Ordering::SeqCst);
            }
            Ok(Cmd::Resume) => {
                sink.play();
                IS_PAUSED.store(false, Ordering::SeqCst);
            }
            Ok(Cmd::Stop) => {
                sink.stop();
                IS_EMPTY.store(true, Ordering::SeqCst);
                IS_PAUSED.store(false, Ordering::SeqCst);
                POSITION_SECS.store(0, Ordering::SeqCst);
            }
            Ok(Cmd::SetVolume(v)) => {
                sink.set_volume(v.clamp(0.0, 1.0));
            }
            Ok(Cmd::Seek(d)) => {
                let _ = sink.try_seek(d);
            }
            Err(RecvTimeoutError::Timeout) => {
                // 定期刷新进度
                let pos = sink.get_pos();
                POSITION_SECS.store(pos.as_secs() as u32, Ordering::SeqCst);
                // 检测播完
                if sink.empty() && !IS_EMPTY.load(Ordering::SeqCst) {
                    IS_EMPTY.store(true, Ordering::SeqCst);
                    IS_PAUSED.store(false, Ordering::SeqCst);
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

// ===== 对外命令 =====

pub fn play(path: &str) -> Result<(), String> {
    let tx = ensure_thread().ok_or_else(|| "audio engine unavailable".to_string())?;
    tx.send(Cmd::Play(PathBuf::from(path)))
        .map_err(|e| e.to_string())
}

pub fn pause() -> Result<(), String> {
    let tx = ensure_thread().ok_or_else(|| "audio engine unavailable".to_string())?;
    tx.send(Cmd::Pause).map_err(|e| e.to_string())
}

pub fn resume() -> Result<(), String> {
    let tx = ensure_thread().ok_or_else(|| "audio engine unavailable".to_string())?;
    tx.send(Cmd::Resume).map_err(|e| e.to_string())
}

pub fn stop() -> Result<(), String> {
    let tx = ensure_thread().ok_or_else(|| "audio engine unavailable".to_string())?;
    tx.send(Cmd::Stop).map_err(|e| e.to_string())
}

pub fn set_volume(vol: f32) -> Result<(), String> {
    let tx = ensure_thread().ok_or_else(|| "audio engine unavailable".to_string())?;
    tx.send(Cmd::SetVolume(vol)).map_err(|e| e.to_string())
}

pub fn seek(secs: f64) -> Result<(), String> {
    let tx = ensure_thread().ok_or_else(|| "audio engine unavailable".to_string())?;
    tx.send(Cmd::Seek(Duration::from_secs_f64(secs.max(0.0))))
        .map_err(|e| e.to_string())
}
