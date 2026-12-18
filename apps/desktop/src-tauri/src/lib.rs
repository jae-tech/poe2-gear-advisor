//! Tauri shell. All parsing and scoring lives in `poe2-core`; this crate owns
//! windows, the hotkey and the one clipboard read per hotkey press.

mod state;

use poe2_core::{parse_item, Item, ItemValueEngine, ItemValueResult};
use serde::Serialize;
use state::{AppState, AppStatus, DEFAULT_HOTKEY};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[derive(Serialize)]
struct Assessment {
    item: Item,
    result: ItemValueResult,
}

#[derive(Serialize)]
struct SampleInfo {
    id: &'static str,
    label: &'static str,
}

/// Development samples, taken from the core crate's fixtures.
const SAMPLES: &[(&str, &str, &str)] = &[
    (
        "ring_life_res",
        "생존 반지 (영문)",
        include_str!("../../../../crates/poe2-core/tests/fixtures/en/ring_life_res_rare.txt"),
    ),
    (
        "ring_advanced",
        "고급 복사 반지 (티어 포함)",
        include_str!("../../../../crates/poe2-core/tests/fixtures/en/ring_advanced_copy.txt"),
    ),
    (
        "ring_phys",
        "물리 공격 반지",
        include_str!("../../../../crates/poe2-core/tests/fixtures/en/ring_attack_phys.txt"),
    ),
    (
        "amulet_caster",
        "주문 목걸이",
        include_str!("../../../../crates/poe2-core/tests/fixtures/en/amulet_caster.txt"),
    ),
    (
        "ring_ko",
        "생존 반지 (한글, 임시 표기)",
        include_str!("../../../../crates/poe2-core/tests/fixtures/ko/ring_life_res_rare.txt"),
    ),
    (
        "ring_unknown",
        "미인식 옵션 반지 (판단 보류)",
        include_str!("../../../../crates/poe2-core/tests/fixtures/en/ring_unknown_mods.txt"),
    ),
];

fn assess(text: &str) -> Result<Assessment, String> {
    let item = parse_item(text).map_err(|e| e.to_string())?;
    let result = ItemValueEngine::default().assess(&item);
    Ok(Assessment { item, result })
}

fn notify_status(app: &AppHandle) {
    let _ = app.emit("status-changed", ());
}

#[tauri::command]
fn assess_text(text: String) -> Result<Assessment, String> {
    assess(&text)
}

#[tauri::command]
fn get_status(state: State<AppState>) -> AppStatus {
    state.0.lock().unwrap().status()
}

#[tauri::command]
fn set_mock_game(app: AppHandle, state: State<AppState>, running: bool) -> AppStatus {
    let status = {
        let mut s = state.0.lock().unwrap();
        s.mock_game_running = running;
        s.status()
    };
    notify_status(&app);
    status
}

#[tauri::command]
fn set_manual_ready(app: AppHandle, state: State<AppState>, ready: bool) -> AppStatus {
    let status = {
        let mut s = state.0.lock().unwrap();
        s.manual_ready = ready;
        s.status()
    };
    notify_status(&app);
    status
}

#[tauri::command]
fn set_auto_refresh(app: AppHandle, state: State<AppState>, enabled: bool) -> AppStatus {
    let status = {
        let mut s = state.0.lock().unwrap();
        s.auto_refresh = enabled;
        s.status()
    };
    notify_status(&app);
    status
}

#[tauri::command]
fn list_samples() -> Vec<SampleInfo> {
    SAMPLES
        .iter()
        .map(|(id, label, _)| SampleInfo { id, label })
        .collect()
}

/// Development helper: puts a sample on the clipboard so the hotkey has
/// something to read. This is the only clipboard write in the app.
#[tauri::command]
fn copy_sample(app: AppHandle, id: String) -> Result<(), String> {
    let (_, _, text) = SAMPLES
        .iter()
        .find(|(sid, _, _)| *sid == id)
        .ok_or_else(|| format!("unknown sample: {id}"))?;
    app.clipboard()
        .write_text(text.to_string())
        .map_err(|e| e.to_string())
}

const OVERLAY_POS_FILE: &str = "overlay_position.json";

fn overlay_pos_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|d| d.join(OVERLAY_POS_FILE))
}

/// Remembers where the player dragged the overlay. Only two integers are
/// stored, in the app's own config folder.
fn save_overlay_position(app: &AppHandle) {
    let Some(w) = app.get_webview_window("overlay") else {
        return;
    };
    let (Ok(pos), Some(path)) = (w.outer_position(), overlay_pos_path(app)) else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, format!("{{\"x\":{},\"y\":{}}}", pos.x, pos.y));
}

/// Restores the saved position if it is still on a connected monitor, so a
/// removed second screen can never leave the overlay out of reach.
fn restore_overlay_position(app: &AppHandle) {
    let Some(w) = app.get_webview_window("overlay") else {
        return;
    };
    let Some(path) = overlay_pos_path(app) else {
        return;
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
        return;
    };
    let (Some(x), Some(y)) = (v["x"].as_i64(), v["y"].as_i64()) else {
        return;
    };
    let (x, y) = (x as i32, y as i32);
    let on_screen = w.available_monitors().is_ok_and(|ms| {
        ms.iter().any(|m| {
            let p = m.position();
            let sz = m.size();
            // The top-left corner must be inside, with room to grab the header.
            x >= p.x
                && y >= p.y
                && x < p.x + sz.width as i32 - 60
                && y < p.y + sz.height as i32 - 40
        })
    });
    if on_screen {
        let _ = w.set_position(PhysicalPosition::new(x, y));
    }
}

#[tauri::command]
fn hide_overlay(app: AppHandle, state: State<AppState>) {
    save_overlay_position(&app);
    if let Some(w) = app.get_webview_window("overlay") {
        let _ = w.hide();
    }
    {
        let mut s = state.0.lock().unwrap();
        s.overlay_visible = false;
        s.last_clipboard = None;
    }
    notify_status(&app);
}

/// How often the clipboard is checked while the overlay is on screen.
const CLIPBOARD_POLL: std::time::Duration = std::time::Duration::from_millis(400);

/// Refreshes the overlay when the clipboard changes to a new item.
///
/// Runs only while the overlay is visible and auto-refresh is on. It never
/// sends keys: the player still presses Ctrl+C in the game. Text that is not
/// an item is remembered as seen and otherwise ignored.
fn watch_clipboard(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(CLIPBOARD_POLL);
        let state = app.state::<AppState>();
        {
            let s = state.0.lock().unwrap();
            if !(s.overlay_visible && s.auto_refresh) {
                continue;
            }
        }
        let Ok(text) = app.clipboard().read_text() else {
            continue;
        };
        {
            let mut s = state.0.lock().unwrap();
            if !s.overlay_visible || s.last_clipboard.as_deref() == Some(text.as_str()) {
                continue;
            }
            s.last_clipboard = Some(text.clone());
        }
        if let Ok(assessment) = assess(&text) {
            let _ = app.emit_to("overlay", "overlay:result", &assessment);
        }
    });
}

/// One hotkey press: at most one clipboard read, then parse, assess, show.
fn on_hotkey(app: &AppHandle) {
    let state = app.state::<AppState>();
    if !state.0.lock().unwrap().hotkey_allowed() {
        return;
    }
    let text = match app.clipboard().read_text() {
        Ok(t) => t,
        Err(_) => return,
    };
    // Not an item (or empty): do nothing, show nothing.
    let Ok(assessment) = assess(&text) else {
        return;
    };
    if let Some(w) = app.get_webview_window("overlay") {
        let _ = app.emit_to("overlay", "overlay:result", &assessment);
        // show() without set_focus(): the game keeps keyboard focus.
        let _ = w.show();
        {
            let mut s = state.0.lock().unwrap();
            s.overlay_visible = true;
            s.last_clipboard = Some(text);
        }
        notify_status(app);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(AppState::new())
        .setup(|app| {
            let handle = app.handle().clone();
            let registered = app
                .global_shortcut()
                .on_shortcut(DEFAULT_HOTKEY, move |_app, _shortcut, event| {
                    // Press only: key repeat and release are ignored.
                    if event.state == ShortcutState::Pressed {
                        on_hotkey(&handle);
                    }
                })
                .is_ok();
            app.state::<AppState>().0.lock().unwrap().hotkey_registered = registered;
            restore_overlay_position(app.handle());
            watch_clipboard(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            assess_text,
            get_status,
            set_mock_game,
            set_manual_ready,
            set_auto_refresh,
            list_samples,
            copy_sample,
            hide_overlay
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
