use crate::{
    audio,
    core::{Health, Runtime},
    input,
    settings::{self, Settings},
};
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::{atomic::Ordering, Arc, Mutex},
};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem},
    tray::TrayIconBuilder,
    Emitter, Manager, State,
};
use tauri_plugin_autostart::ManagerExt;

struct Preferences {
    settings: Settings,
    warning: Option<String>,
}
pub struct AppState {
    runtime: Arc<Runtime>,
    preferences: Mutex<Preferences>,
    path: PathBuf,
    toggle: CheckMenuItem<tauri::Wry>,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    settings: Settings,
    capture: Health,
    audio: Health,
    warning: Option<String>,
    platform: &'static str,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SettingsPatch {
    enabled: Option<bool>,
    preset: Option<settings::Preset>,
    volume: Option<u32>,
    launch_at_login: Option<bool>,
    theme: Option<settings::Theme>,
}
fn snapshot(state: &AppState) -> Snapshot {
    let prefs = state.preferences.lock().unwrap_or_else(|e| e.into_inner());
    Snapshot {
        settings: prefs.settings.clone(),
        warning: prefs.warning.clone(),
        capture: state
            .runtime
            .capture
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone(),
        audio: state
            .runtime
            .audio
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone(),
        platform: std::env::consts::OS,
    }
}
#[tauri::command]
fn get_status(state: State<AppState>) -> Snapshot {
    snapshot(&state)
}
fn update(
    app: &tauri::AppHandle,
    state: &AppState,
    patch: SettingsPatch,
) -> Result<Settings, String> {
    let mut prefs = state
        .preferences
        .lock()
        .map_err(|_| "Preferences are unavailable")?;
    let mut next = prefs.settings.clone();
    if let Some(v) = patch.enabled {
        next.enabled = v;
    }
    if let Some(v) = patch.preset {
        next.preset = v;
    }
    if let Some(v) = patch.volume {
        next.volume = v;
    }
    if let Some(v) = patch.launch_at_login {
        next.launch_at_login = v;
    }
    if let Some(v) = patch.theme {
        next.theme = v;
    }
    next.validate()?;
    let autostart_changed = next.launch_at_login != prefs.settings.launch_at_login;
    if autostart_changed {
        if cfg!(debug_assertions) && next.launch_at_login {
            return Err(
                "Launch at login is available in the installed app, not development mode.".into(),
            );
        }
        let result = if next.launch_at_login {
            app.autolaunch().enable()
        } else {
            app.autolaunch().disable()
        };
        result.map_err(|e| format!("Could not change launch at login: {e}"))?;
    }
    if let Err(error) = settings::save(&state.path, &next) {
        if autostart_changed {
            let rollback = if prefs.settings.launch_at_login {
                app.autolaunch().enable()
            } else {
                app.autolaunch().disable()
            };
            if rollback.is_err() {
                prefs.settings.launch_at_login = app
                    .autolaunch()
                    .is_enabled()
                    .unwrap_or(next.launch_at_login);
                prefs.warning=Some("Preferences could not be saved, and launch-at-login rollback failed. Check your startup settings.".into());
            }
        }
        return Err(error);
    }
    state.runtime.apply(&next);
    let appearance_changed = next.theme != prefs.settings.theme;
    prefs.settings = next.clone();
    prefs.warning = None;
    drop(prefs);
    if appearance_changed {
        apply_appearance(app, next.theme);
    }
    let _ = state.toggle.set_checked(next.enabled);
    if let Some(tray) = app.tray_by_id("ckcs") {
        let _ = tray.set_tooltip(Some(if next.enabled {
            "CKCS · Sounds on"
        } else {
            "CKCS · Muted"
        }));
    }
    let _ = app.emit("settings-changed", &next);
    Ok(next)
}
#[tauri::command]
fn update_settings(
    app: tauri::AppHandle,
    state: State<AppState>,
    patch: SettingsPatch,
) -> Result<Settings, String> {
    update(&app, &state, patch)
}
#[tauri::command]
fn preview(state: State<AppState>) -> Result<(), String> {
    audio::preview(state.runtime.clone())
}
#[tauri::command]
fn retry(state: State<AppState>) {
    state.runtime.reset();
    state.runtime.retry.fetch_add(1, Ordering::Relaxed);
}
#[tauri::command]
fn request_permission(state: State<AppState>) -> Result<(), String> {
    input::request_permission()?;
    state.runtime.retry.fetch_add(1, Ordering::Relaxed);
    Ok(())
}
#[tauri::command]
fn get_credits() -> &'static str {
    include_str!("../assets/CREDITS.md")
}
#[tauri::command]
fn get_sound_license() -> &'static str {
    include_str!("../assets/KBSIM-LICENSE.txt")
}
fn update_icons(app: &tauri::AppHandle, theme: tauri::Theme) {
    let dark = theme == tauri::Theme::Dark;
    let bytes = if dark {
        include_bytes!("../icons/dark.png").as_slice()
    } else {
        include_bytes!("../icons/light.png").as_slice()
    };
    if let Some(window) = app.get_webview_window("main") {
        if let Ok(icon) = tauri::image::Image::from_bytes(bytes) {
            let _ = window.set_icon(icon);
        }
    }
    // AppKit requires application-icon changes on the main thread.
    #[cfg(target_os = "macos")]
    let _ = app.run_on_main_thread(move || crate::appearance::set_dock_icon(bytes));
    // macOS uses a template image, so its menu bar chooses the correct contrast.
    #[cfg(not(target_os = "macos"))]
    if let Some(tray) = app.tray_by_id("ckcs") {
        if let Ok(icon) = tauri::image::Image::from_bytes(bytes) {
            let _ = tray.set_icon(Some(icon));
        }
    }
}
fn apply_appearance(app: &tauri::AppHandle, theme: settings::Theme) {
    let native = match theme {
        settings::Theme::System => None,
        settings::Theme::Light => Some(tauri::Theme::Light),
        settings::Theme::Dark => Some(tauri::Theme::Dark),
    };
    app.set_theme(native);
    let resolved = native
        .or_else(|| app.get_webview_window("main").and_then(|w| w.theme().ok()))
        .unwrap_or(tauri::Theme::Light);
    update_icons(app, resolved);
}
fn show_settings(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            show_settings(app)
        }))
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg("--background")
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            get_status,
            update_settings,
            preview,
            retry,
            request_permission,
            get_credits,
            get_sound_license
        ])
        .setup(|app| {
            let path = app.path().app_config_dir()?.join("settings.json");
            let (mut settings, mut warning) = settings::load(&path);
            match app.autolaunch().is_enabled() {
                Ok(enabled) => settings.launch_at_login = enabled,
                Err(e) => {
                    settings.launch_at_login = false;
                    warning = Some(format!("Could not check launch at login: {e}"));
                }
            }
            let runtime = Arc::new(Runtime::new(&settings));
            let appearance = settings.theme;
            let toggle = CheckMenuItem::with_id(
                app,
                "toggle",
                "Sounds enabled",
                true,
                settings.enabled,
                None::<&str>,
            )?;
            let open = MenuItem::with_id(app, "open", "Settings…", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit CKCS", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle, &open, &quit])?;
            let tray = TrayIconBuilder::with_id("ckcs")
                .icon(tauri::image::Image::from_bytes(include_bytes!(
                    "../icons/tray.png"
                ))?)
                .icon_as_template(cfg!(target_os = "macos"))
                .tooltip("CKCS")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_settings(app),
                    "quit" => app.exit(0),
                    "toggle" => {
                        let state = app.state::<AppState>();
                        let enabled = !state.runtime.enabled.load(Ordering::SeqCst);
                        if let Err(e) = update(
                            app,
                            &state,
                            SettingsPatch {
                                enabled: Some(enabled),
                                preset: None,
                                volume: None,
                                launch_at_login: None,
                                theme: None,
                            },
                        ) {
                            let _ = state.toggle.set_checked(!enabled);
                            state
                                .preferences
                                .lock()
                                .unwrap_or_else(|p| p.into_inner())
                                .warning = Some(e);
                            show_settings(app);
                        }
                    }
                    _ => {}
                })
                .build(app)?;
            let _ = tray.set_tooltip(Some(if settings.enabled {
                "CKCS · Sounds on"
            } else {
                "CKCS · Muted"
            }));
            app.manage(AppState {
                runtime: runtime.clone(),
                preferences: Mutex::new(Preferences { settings, warning }),
                path,
                toggle,
            });
            apply_appearance(app.handle(), appearance);
            audio::start(runtime.clone());
            input::start(runtime);
            if std::env::args().any(|arg| arg == "--diagnostics") {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    let report = snapshot(&handle.state::<AppState>());
                    eprintln!("{}", serde_json::to_string(&report).unwrap_or_default());
                    handle.exit(0);
                });
            } else if !std::env::args().any(|arg| arg == "--background") {
                show_settings(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::ThemeChanged(theme) = event {
                let chosen = window
                    .app_handle()
                    .try_state::<AppState>()
                    .map(|state| {
                        state
                            .preferences
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .settings
                            .theme
                    })
                    .unwrap_or_default();
                let resolved = match chosen {
                    settings::Theme::System => *theme,
                    settings::Theme::Light => tauri::Theme::Light,
                    settings::Theme::Dark => tauri::Theme::Dark,
                };
                update_icons(window.app_handle(), resolved);
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("Could not initialize CKCS");
    app.run(|_app, _event| {
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = _event {
            show_settings(_app);
        }
    });
}
