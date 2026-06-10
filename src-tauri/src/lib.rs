mod commands;
mod db;
mod services;

use std::net::TcpListener;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, RunEvent,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const SINGLE_INSTANCE_PORT: u16 = 18429;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Single instance check: if another instance is running, signal it and exit
    let listener = match TcpListener::bind(format!("127.0.0.1:{}", SINGLE_INSTANCE_PORT)) {
        Ok(l) => Some(l),
        Err(_) => {
            // Port in use — try to signal existing instance
            if std::net::TcpStream::connect(format!("127.0.0.1:{}", SINGLE_INSTANCE_PORT)).is_ok() {
                // Another instance is running and accepted our signal
                std::thread::sleep(std::time::Duration::from_millis(200));
                return;
            }
            // Port lingering from crashed process — proceed without listener
            None
        }
    };

    // Pre-build shortcuts for matching in handler
    let alt_v = Shortcut::new(Some(Modifiers::ALT), Code::KeyV);
    let alt_d = Shortcut::new(Some(Modifiers::ALT), Code::KeyD);
    let alt_n = Shortcut::new(Some(Modifiers::ALT), Code::KeyN);
    let alt_t = Shortcut::new(Some(Modifiers::ALT), Code::KeyT);

    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    if *shortcut == alt_v {
                        let _ = app.emit("switch-panel", "clipboard");
                        show_main_window(app);
                    } else if *shortcut == alt_d {
                        let _ = app.emit("switch-panel", "todo");
                        show_main_window(app);
                    } else if *shortcut == alt_n {
                        let _ = app.emit("switch-panel", "note");
                        show_main_window(app);
                    } else if *shortcut == alt_t {
                        let _ = app.emit("switch-panel", "timer");
                        show_main_window(app);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            // Initialize database
            db::init_db(&app.handle())?;

            // Start clipboard monitor
            services::clipboard::start_monitor(app.handle().clone());

            // Listen for single-instance activation signals (if we have a listener)
            if let Some(si_listener) = listener {
                let app_handle_si = app.handle().clone();
                std::thread::spawn(move || {
                    loop {
                        match si_listener.accept() {
                            Ok(_) => {
                                let _ = app_handle_si.emit("show-window", ());
                            }
                            Err(_) => break,
                        }
                    }
                });
            }

            // ===== Build system tray =====
            let show_item = MenuItem::with_id(app, "show", "显示面板", true, None::<&str>)?;
            let timer_item = MenuItem::with_id(app, "timer", "番茄钟状态", true, None::<&str>)?;
            let sep = tauri::menu::PredefinedMenuItem::separator(app)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;

            let menu = Menu::with_items(app, &[&show_item, &timer_item, &sep, &quit_item])?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .tooltip("Lightweight Toolkit")
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "show" => {
                        show_main_window(app);
                    }
                    "timer" => {
                        let state = services::timer::get_timer_info();
                        let label = if state.is_running {
                            format!(
                                "{} {} {}:{:02}",
                                '\u{1F345}',
                                if state.mode == "focus" { "专注中" } else { "休息中" },
                                state.remaining_secs / 60,
                                state.remaining_secs % 60
                            )
                        } else {
                            format!("{} 番茄钟未启动", '\u{1F345}')
                        };
                        if let Some(tray) = app.tray_by_id("main") {
                            let _ = tray.set_tooltip(Some(&label));
                        }
                        let _ = app.emit("switch-panel", "timer");
                        show_main_window(app);
                    }
                    "quit" => {
                        commands::widget_cmd::maybe_clear_clipboard_on_exit();
                        services::clipboard::stop_monitor();
                        std::process::exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        show_main_window(app);
                    }
                })
                .build(app)?;

            // ===== Register global shortcuts (non-fatal) =====
            let gs = app.global_shortcut();
            if let Err(e) = gs.register(alt_v) {
                eprintln!("Warning: failed to register Alt+V: {}", e);
            }
            if let Err(e) = gs.register(alt_d) {
                eprintln!("Warning: failed to register Alt+D: {}", e);
            }
            if let Err(e) = gs.register(alt_n) {
                eprintln!("Warning: failed to register Alt+N: {}", e);
            }
            if let Err(e) = gs.register(alt_t) {
                eprintln!("Warning: failed to register Alt+T: {}", e);
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Clipboard
            commands::clipboard_cmd::list_clipboard,
            commands::clipboard_cmd::search_clipboard,
            commands::clipboard_cmd::write_clipboard,
            commands::clipboard_cmd::delete_clipboard,
            commands::clipboard_cmd::toggle_pin_clipboard,
            commands::clipboard_cmd::clear_clipboard,
            commands::clipboard_cmd::update_max_records,
            commands::clipboard_cmd::read_clipboard_image,
            // Todo
            commands::todo_cmd::create_todo,
            commands::todo_cmd::list_todos,
            commands::todo_cmd::update_todo,
            commands::todo_cmd::delete_todo,
            commands::todo_cmd::toggle_todo,
            commands::todo_cmd::reorder_todos,
            // Notes
            commands::note_cmd::save_flash_note,
            commands::note_cmd::list_flash_notes,
            commands::note_cmd::search_flash_notes,
            commands::note_cmd::delete_flash_note,
            commands::note_cmd::update_flash_note,
            commands::note_cmd::export_notes_markdown,
            commands::note_cmd::send_note_to_api,
            // Timer
            commands::timer_cmd::start_pomodoro,
            commands::timer_cmd::stop_pomodoro,
            commands::timer_cmd::reset_pomodoro,
            commands::timer_cmd::get_pomodoro_state,
            commands::timer_cmd::get_pomodoro_stats,
            commands::timer_cmd::get_pomodoro_settings,
            commands::timer_cmd::update_pomodoro_settings,
            // Music
            commands::music_cmd::scan_music,
            commands::music_cmd::music_play,
            commands::music_cmd::music_pause,
            commands::music_cmd::music_resume,
            commands::music_cmd::music_stop,
            commands::music_cmd::music_set_volume,
            commands::music_cmd::music_seek,
            commands::music_cmd::music_get_state,
            // Settings
            commands::widget_cmd::get_setting,
            commands::widget_cmd::save_setting,
            commands::widget_cmd::quit_app,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app_handle, event| {
            if let RunEvent::ExitRequested { api, .. } = event {
                api.prevent_exit();
            }
        });
}

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}
