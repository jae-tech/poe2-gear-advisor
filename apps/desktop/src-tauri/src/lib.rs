//! Tauri shell. All parsing and scoring lives in `poe2-core`; this crate owns
//! windows, the hotkey and the one clipboard read per hotkey press.

mod autologin;
mod character;
mod history;
mod launcher;
mod portal_watch;
mod state;

use autologin::AutoStart;
use character::{Candidate, CharacterSettings, LogReader};
use poe2_core::compare::BuildProfile;
use poe2_core::verdict::apply_wear;
use poe2_core::wear::{check_wear, WearCheck};
use poe2_core::{
    compare_all_slots, decide, parse_item, ComparisonResult, Item, ItemValueEngine,
    ItemValueResult, Verdict, VerdictContext,
};
use poe2_llm::{LlmConfig, LlmEvent, Provider};
use poe2_market::{MarketClient, MarketConfig, MarketSummary};
use portal_watch::{needs_player, Step, Watch};
use serde::Serialize;
use state::{AppState, AppStatus, GameMode, HotkeyAction, DEFAULT_HOTKEY};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, State, WebviewUrl, WebviewWindowBuilder,
    WindowEvent,
};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_opener::OpenerExt;

/// Optional trade-site price lookup. Off by default; the config is saved,
/// the client (rate limiter, cache) lives in memory.
struct MarketState {
    config: Mutex<MarketConfig>,
    client: Arc<MarketClient>,
    busy: AtomicBool,
}

#[derive(Serialize, serde::Deserialize, Clone)]
struct Assessment {
    item: Item,
    result: ItemValueResult,
    comparisons: Vec<ComparisonResult>,
    verdict: Verdict,
    /// Only when the player has chosen their character.
    wear: Option<WearCheck>,
    /// Who it was judged for, so an old verdict can be told from a new one.
    basis: Option<String>,
}

/// Optional local-LLM explanation state. The config is saved to disk; the
/// last assessment and the running request live in memory only.
struct LlmState {
    config: Mutex<LlmConfig>,
    last: Mutex<Option<Assessment>>,
    current: Mutex<Option<(u64, Arc<AtomicBool>)>>,
    next_id: AtomicU64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct LlmEventPayload {
    request_id: u64,
    kind: &'static str,
    text: Option<String>,
    tokens: Option<u64>,
    message: Option<String>,
}

fn llm_payload(request_id: u64, kind: &'static str) -> LlmEventPayload {
    LlmEventPayload {
        request_id,
        kind,
        text: None,
        tokens: None,
        message: None,
    }
}

/// Stops the running explanation (if any) and tells the windows.
fn cancel_llm(app: &AppHandle) {
    let llm = app.state::<LlmState>();
    let running = llm.current.lock().unwrap().take();
    if let Some((id, flag)) = running {
        flag.store(true, Ordering::Relaxed);
        let _ = app.emit("llm:event", llm_payload(id, "cancelled"));
    }
}

/// Every new assessment replaces the one the AI would explain, so a request
/// for the previous item is cancelled first.
fn remember_assessment(app: &AppHandle, assessment: &Assessment) {
    cancel_llm(app);
    *app.state::<LlmState>().last.lock().unwrap() = Some(assessment.clone());
    record_history(app, assessment);
}

const HISTORY_FILE: &str = "history.json";

#[derive(Default)]
struct HistoryState(Mutex<Vec<history::Entry>>);

fn history_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|d| d.join(HISTORY_FILE))
}

/// A history that cannot be written still works until the app closes.
fn save_history(app: &AppHandle, entries: &[history::Entry]) {
    let Some(path) = history_path(app) else {
        return;
    };
    let written = serde_json::to_string(entries)
        .map_err(|e| e.to_string())
        .and_then(|text| {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            std::fs::write(&path, text).map_err(|e| e.to_string())
        });
    if let Err(e) = written {
        eprintln!("history: not saved: {e}");
    }
    let _ = app.emit("history-changed", ());
}

fn record_history(app: &AppHandle, assessment: &Assessment) {
    let Ok(value) = serde_json::to_value(assessment) else {
        return;
    };
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let state = app.state::<HistoryState>();
    let mut entries = state.0.lock().unwrap();
    history::add(&mut entries, at, value);
    save_history(app, &entries);
}

/// What the price lookup and the explanation work on after a restart.
fn newest_assessment(entries: &[history::Entry]) -> Option<Assessment> {
    entries
        .first()
        .and_then(|e| serde_json::from_value(e.assessment.clone()).ok())
}

#[tauri::command]
fn get_history(state: State<HistoryState>) -> Vec<history::Entry> {
    state.0.lock().unwrap().clone()
}

#[tauri::command]
fn clear_history(app: AppHandle, state: State<HistoryState>) {
    let mut entries = state.0.lock().unwrap();
    entries.clear();
    save_history(&app, &entries);
}

/// The player's build profile and registered equipment (saved to disk).
struct ProfileState(Mutex<BuildProfile>);

fn engine() -> &'static ItemValueEngine {
    static ENGINE: OnceLock<ItemValueEngine> = OnceLock::new();
    ENGINE.get_or_init(ItemValueEngine::default)
}

/// With no weights of its own, a profile uses its archetype's weights.
fn effective_profile(profile: &BuildProfile) -> BuildProfile {
    let mut p = profile.clone();
    if p.weights.is_empty() {
        if let Some(a) = p
            .archetype
            .as_ref()
            .and_then(|id| engine().rules.archetypes.iter().find(|a| &a.id == id))
        {
            p.weights = a.mod_weights.clone();
        }
    }
    p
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
        "미인식 옵션 반지 (보류)",
        include_str!("../../../../crates/poe2-core/tests/fixtures/en/ring_unknown_mods.txt"),
    ),
];

fn assess(text: &str, profile: &BuildProfile) -> Result<Assessment, String> {
    let item = parse_item(text).map_err(|e| e.to_string())?;
    let engine = engine();
    let result = engine.assess(&item);
    let profile = effective_profile(profile);
    let comparisons = if profile.equipment.is_empty() && profile.weights.is_empty() {
        Vec::new()
    } else {
        compare_all_slots(&profile, &item, &engine.catalog)
    };
    let verdict = decide(
        &item,
        &result,
        &VerdictContext {
            profile_archetype: profile.archetype.as_deref(),
            comparisons: &comparisons,
        },
    );
    Ok(Assessment {
        item,
        result,
        comparisons,
        verdict,
        wear: None,
        basis: None,
    })
}

fn notify_status(app: &AppHandle) {
    let _ = app.emit("status-changed", ());
}

#[tauri::command]
fn assess_text(
    app: AppHandle,
    text: String,
    profile: State<ProfileState>,
) -> Result<Assessment, String> {
    let p = profile.0.lock().unwrap().clone();
    let a = with_wear(&app, assess(&text, &p)?);
    remember_assessment(&app, &a);
    Ok(a)
}

const CHARACTER_FILE: &str = "character.json";
/// How often the game log is checked for new level-ups.
const LOG_POLL: std::time::Duration = std::time::Duration::from_secs(5);

#[derive(Default)]
struct CharacterState(Mutex<Character>);

#[derive(Default)]
struct Character {
    settings: CharacterSettings,
    candidates: Vec<Candidate>,
    log_found: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CharacterView {
    settings: CharacterSettings,
    candidates: Vec<Candidate>,
    log_found: bool,
    /// The character used for wearability (chosen or automatic).
    current: Option<Candidate>,
}

fn character_view(c: &Character) -> CharacterView {
    CharacterView {
        settings: c.settings.clone(),
        candidates: c.candidates.clone(),
        log_found: c.log_found,
        current: character::current(&c.settings, &c.candidates).cloned(),
    }
}

fn character_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|d| d.join(CHARACTER_FILE))
}

fn load_character_file(app: &AppHandle) {
    let settings = character_path(app)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    app.state::<CharacterState>().0.lock().unwrap().settings = settings;
}

/// Follows the game log. Only names, classes and levels are kept.
fn watch_game_log(app: AppHandle) {
    std::thread::spawn(move || {
        let mut reader: Option<(std::path::PathBuf, LogReader)> = None;
        loop {
            let settings = app
                .state::<CharacterState>()
                .0
                .lock()
                .unwrap()
                .settings
                .clone();
            let path = character::log_path(&settings);
            if reader.as_ref().map(|(p, _)| p) != path.as_ref() {
                reader = path.map(|p| (p.clone(), LogReader::new(p)));
            }
            // The file is read without holding the lock: the first read is large.
            let (found, candidates) = match &mut reader {
                Some((_, r)) => (r.poll().is_ok(), r.candidates()),
                None => (false, Vec::new()),
            };
            let changed = {
                let state = app.state::<CharacterState>();
                let mut c = state.0.lock().unwrap();
                let changed = c.log_found != found || c.candidates != candidates;
                c.log_found = found;
                c.candidates = candidates;
                changed
            };
            if changed {
                let _ = app.emit("character-changed", ());
            }
            std::thread::sleep(LOG_POLL);
        }
    });
}

fn with_wear(app: &AppHandle, mut assessment: Assessment) -> Assessment {
    let (me, basis) = {
        let state = app.state::<CharacterState>();
        let c = state.0.lock().unwrap();
        (
            character::stats_for(&c.settings, &c.candidates),
            character::current(&c.settings, &c.candidates)
                .map(|me| format!("{}레벨 {} 기준", me.level, me.class)),
        )
    };
    assessment.wear = me.map(|me| check_wear(&assessment.item.requirements, &me));
    if let Some(wear) = &assessment.wear {
        apply_wear(&mut assessment.verdict, wear);
    }
    assessment.basis = basis;
    assessment
}

#[tauri::command]
fn get_character(state: State<'_, CharacterState>) -> CharacterView {
    character_view(&state.0.lock().unwrap())
}

#[tauri::command]
fn save_character(app: AppHandle, settings: CharacterSettings) -> Result<CharacterView, String> {
    let path = character_path(&app).ok_or("설정 폴더를 찾을 수 없습니다")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())?;
    let state = app.state::<CharacterState>();
    let mut c = state.0.lock().unwrap();
    c.settings = settings;
    let view = character_view(&c);
    drop(c);
    let _ = app.emit("character-changed", ());
    Ok(view)
}

const PROFILE_FILE: &str = "build_profile.json";

fn profile_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|d| d.join(PROFILE_FILE))
}

fn save_profile_file(app: &AppHandle, profile: &BuildProfile) -> Result<(), String> {
    let path = profile_path(app).ok_or("설정 폴더를 찾을 수 없습니다")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(profile).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

fn load_profile_file(app: &AppHandle) -> BuildProfile {
    profile_path(app)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| BuildProfile {
            id: "default".into(),
            name: "내 빌드".into(),
            ..Default::default()
        })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ArchetypeInfo {
    id: String,
    label_ko: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StatInfo {
    id: String,
    example_ko: String,
}

#[tauri::command]
fn list_archetypes() -> Vec<ArchetypeInfo> {
    engine()
        .rules
        .archetypes
        .iter()
        .map(|a| ArchetypeInfo {
            id: a.id.clone(),
            label_ko: a.label_ko.clone(),
        })
        .collect()
}

#[tauri::command]
fn list_stats() -> Vec<StatInfo> {
    engine()
        .catalog
        .mods
        .iter()
        .map(|m| StatInfo {
            id: m.canonical_stat_id.clone(),
            example_ko: m.templates.ko.first().cloned().unwrap_or_default(),
        })
        .collect()
}

#[tauri::command]
fn archetype_weights(id: String) -> BTreeMap<String, f64> {
    engine()
        .rules
        .archetypes
        .iter()
        .find(|a| a.id == id)
        .map(|a| a.mod_weights.clone())
        .unwrap_or_default()
}

#[tauri::command]
fn get_profile(profile: State<ProfileState>) -> BuildProfile {
    profile.0.lock().unwrap().clone()
}

#[tauri::command]
fn save_profile_settings(
    app: AppHandle,
    profile: State<ProfileState>,
    archetype: Option<String>,
    weights: BTreeMap<String, f64>,
    thresholds: BTreeMap<String, f64>,
) -> Result<BuildProfile, String> {
    let mut p = profile.0.lock().unwrap();
    p.archetype = archetype.filter(|a| !a.is_empty());
    p.weights = weights.into_iter().filter(|(_, w)| *w > 0.0).collect();
    p.thresholds = thresholds.into_iter().filter(|(_, t)| *t > 0.0).collect();
    save_profile_file(&app, &p)?;
    Ok(p.clone())
}

#[tauri::command]
fn set_equipment(
    app: AppHandle,
    profile: State<ProfileState>,
    slot: String,
    text: String,
) -> Result<BuildProfile, String> {
    let item = parse_item(&text).map_err(|e| e.to_string())?;
    if !item
        .slot
        .as_deref()
        .is_some_and(|s| poe2_core::compare::fits(&slot, s))
    {
        return Err(format!(
            "이 아이템({})은 {} 칸에 등록할 수 없습니다.",
            item.item_class.as_deref().unwrap_or("알 수 없는 종류"),
            poe2_core::compare::slot_label_ko(&slot)
        ));
    }
    let mut p = profile.0.lock().unwrap();
    p.equipment.insert(slot, item);
    save_profile_file(&app, &p)?;
    let _ = app.emit("equipment-changed", ());
    Ok(p.clone())
}

#[tauri::command]
fn clear_equipment(
    app: AppHandle,
    profile: State<ProfileState>,
    slot: String,
) -> Result<BuildProfile, String> {
    let mut p = profile.0.lock().unwrap();
    p.equipment.remove(&slot);
    save_profile_file(&app, &p)?;
    let _ = app.emit("equipment-changed", ());
    Ok(p.clone())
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

const LLM_FILE: &str = "llm_config.json";

fn llm_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join(LLM_FILE))
}

fn load_llm_config(app: &AppHandle) -> LlmConfig {
    llm_path(app)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str::<LlmConfig>(&t).ok())
        // The file could have been edited by hand: never trust a stored endpoint.
        .filter(|c| c.provider == Provider::Disabled || c.validated_base().is_ok())
        .unwrap_or_default()
}

#[tauri::command]
fn get_llm_config(llm: State<LlmState>) -> LlmConfig {
    llm.config.lock().unwrap().clone()
}

#[tauri::command]
fn save_llm_config(
    app: AppHandle,
    llm: State<LlmState>,
    config: LlmConfig,
) -> Result<LlmConfig, String> {
    if config.provider != Provider::Disabled {
        config.validated_base().map_err(|e| e.to_string())?;
    }
    let config = LlmConfig {
        max_output_tokens: config.max_output_tokens.clamp(32, 2000),
        timeout_secs: config.timeout_secs.clamp(5, 600),
        language: "ko".into(),
        ..config
    };
    let path = llm_path(&app).ok_or("설정 폴더를 찾을 수 없습니다")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(
        path,
        serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    if config.provider == Provider::Disabled {
        cancel_llm(&app);
    }
    *llm.config.lock().unwrap() = config.clone();
    let _ = app.emit("llm-config-changed", ());
    Ok(config)
}

const MARKET_FILE: &str = "market_config.json";

fn market_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|d| d.join(MARKET_FILE))
}

fn load_market_config(app: &AppHandle) -> MarketConfig {
    market_path(app)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str::<MarketConfig>(&t).ok())
        .map(|mut c| {
            // A hand-edited file must not hold an unusable league or count.
            c.max_listings = c.max_listings.clamp(1, 10);
            if poe2_market::config::validate_league(&c.league).is_err() {
                c.enabled = false;
            }
            c
        })
        .unwrap_or_default()
}

#[tauri::command]
fn get_market_config(market: State<MarketState>) -> MarketConfig {
    market.config.lock().unwrap().clone()
}

#[tauri::command]
fn save_market_config(
    app: AppHandle,
    market: State<MarketState>,
    mut config: MarketConfig,
) -> Result<MarketConfig, String> {
    config.max_listings = config.max_listings.clamp(1, 10);
    config.league =
        poe2_market::config::validate_league(&config.league).map_err(|e| e.to_string())?;
    let path = market_path(&app).ok_or("설정 폴더를 찾을 수 없습니다")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    *market.config.lock().unwrap() = config.clone();
    Ok(config)
}

/// Looks up asking prices for the current item. Only runs when the player
/// clicks the button and has turned the feature on; one lookup at a time.
#[tauri::command]
async fn market_lookup(
    market: State<'_, MarketState>,
    llm: State<'_, LlmState>,
) -> Result<MarketSummary, String> {
    let config = market.config.lock().unwrap().clone();
    if !config.enabled {
        return Err("시세 조회가 꺼져 있습니다. 설정에서 켜 주세요.".into());
    }
    let a = llm
        .last
        .lock()
        .unwrap()
        .clone()
        .ok_or("조회할 아이템이 없습니다. 먼저 아이템을 감정하세요.")?;
    let checklist = poe2_core::trade::build_checklist(
        &a.item,
        &a.result,
        &engine().catalog,
        poe2_core::trade::DEFAULT_MARGIN,
    );
    if market.busy.swap(true, Ordering::SeqCst) {
        return Err("이미 조회 중입니다.".into());
    }
    let client = market.client.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        client.lookup(&config, &checklist.base_type, &checklist.mods)
    })
    .await;
    market.busy.store(false, Ordering::SeqCst);
    result
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

/// Connection test with the values currently typed in the form (not yet saved).
#[tauri::command]
async fn test_llm_connection(config: LlmConfig) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        poe2_llm::test_connection(&config).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Asks the local model to explain the current result. Only the structured
/// summary leaves the app, and only to the endpoint saved in the settings.
#[tauri::command]
fn llm_explain(app: AppHandle, llm: State<LlmState>) -> Result<u64, String> {
    let config = llm.config.lock().unwrap().clone();
    config.validate_for_chat().map_err(|e| e.to_string())?;
    let assessment = llm
        .last
        .lock()
        .unwrap()
        .clone()
        .ok_or("설명할 아이템이 없습니다. 먼저 아이템을 감정하세요.")?;
    cancel_llm(&app);
    let id = llm.next_id.fetch_add(1, Ordering::Relaxed) + 1;
    let flag = Arc::new(AtomicBool::new(false));
    *llm.current.lock().unwrap() = Some((id, flag.clone()));

    let messages = poe2_llm::build_messages(&poe2_llm::PromptInput {
        item: &assessment.item,
        value: &assessment.result,
        verdict: &assessment.verdict,
    });
    std::thread::spawn(move || {
        let flag_for_cb = flag.clone();
        let app_cb = app.clone();
        poe2_llm::stream_chat(&config, &messages, &flag, &mut |event| {
            // After a cancel the windows have already been told; drop the rest.
            if flag_for_cb.load(Ordering::Relaxed) {
                return;
            }
            let mut payload = llm_payload(id, "");
            match event {
                LlmEvent::Started => payload.kind = "started",
                LlmEvent::TextDelta(t) => {
                    payload.kind = "delta";
                    payload.text = Some(t);
                }
                LlmEvent::Completed { tokens } => {
                    payload.kind = "completed";
                    payload.tokens = tokens;
                }
                LlmEvent::Cancelled => payload.kind = "cancelled",
                LlmEvent::Error(m) => {
                    payload.kind = "error";
                    payload.message = Some(m);
                }
            }
            let _ = app_cb.emit("llm:event", payload);
        });
        // Clear the slot if this request is still the current one.
        let llm = app.state::<LlmState>();
        let mut cur = llm.current.lock().unwrap();
        if cur.as_ref().is_some_and(|(cid, _)| *cid == id) {
            *cur = None;
        }
    });
    Ok(id)
}

#[tauri::command]
fn llm_cancel(app: AppHandle) {
    cancel_llm(&app);
}

const PORTAL: &str = "portal";

#[derive(Default)]
struct PortalState(Mutex<AutoStart>);

/// The start that is in progress, if any.
#[derive(Default)]
struct PortalWatch(Mutex<Option<Watch>>);

/// Tells the main screen how far the start got.
fn portal_status(app: &AppHandle, status: &str) {
    let _ = app.emit("portal-status", status);
}

#[tauri::command]
fn game_process_running(state: State<AppState>) -> bool {
    let mut wanted = state.0.lock().unwrap().process_names.clone();
    wanted.extend(
        launcher::DEFAULT_PROCESS_NAMES
            .iter()
            .map(|n| n.to_string()),
    );
    let names = running_process_names();
    launcher::any_running(names.iter().map(String::as_str), &wanted)
}

/// Shows a hidden start window because the player is needed there.
fn reveal(app: &AppHandle, label: &str) {
    let window = app
        .get_webview_window(label)
        .or_else(|| app.get_webview_window(PORTAL));
    if let Some(w) = window {
        let _ = w.show();
        let _ = w.unminimize();
        // The official pages are not responsive: use the whole screen.
        if w.label() == PORTAL {
            let _ = w.maximize();
        }
        let _ = w.set_focus();
    }
}

#[tauri::command]
fn show_portal(app: AppHandle) {
    let label = app
        .state::<PortalWatch>()
        .0
        .lock()
        .unwrap()
        .as_ref()
        .map(|w| w.label.clone());
    reveal(&app, label.as_deref().unwrap_or(PORTAL));
}

/// Stops a start that has not opened the starter yet.
#[tauri::command]
fn cancel_start(app: AppHandle) {
    *app.state::<PortalWatch>().0.lock().unwrap() = None;
    *app.state::<PortalState>().0.lock().unwrap() = AutoStart::default();
    // Leaving the page also stops the script that is still looking for buttons.
    if let Some(w) = app.get_webview_window(PORTAL) {
        let _ = w.navigate("about:blank".parse().expect("a fixed address"));
    }
    put_away_portal(&app);
    portal_status(&app, "cancelled");
}

/// The main window only hides, keeping the sign-in; popups are done with.
fn put_away_portal(app: &AppHandle) {
    for (label, window) in app.webview_windows() {
        if label == PORTAL {
            let _ = window.hide();
        } else if label.starts_with("portal-popup") {
            let _ = window.close();
        }
    }
}

fn watch_start(app: AppHandle, generation: u64) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(2));
        let running = game_process_running(app.state::<AppState>());
        let (step, label) = match app.state::<PortalWatch>().0.lock().unwrap().as_mut() {
            Some(w) if w.generation == generation => {
                (w.step(running, Instant::now()), w.label.clone())
            }
            // A newer press has its own watcher.
            _ => return,
        };
        match step {
            Step::Wait => continue,
            Step::Reveal => {
                eprintln!("portal: stalled, showing {label}");
                reveal(&app, &label);
                portal_status(&app, "needs-player");
                continue;
            }
            Step::Running => {
                put_away_portal(&app);
                portal_status(&app, "running");
            }
            Step::CheckLauncher => portal_status(&app, "check-launcher"),
            Step::Stop => portal_status(&app, "idle"),
        }
        return;
    });
}

/// One press: the official page opens in an app window and the game-start button
/// is pressed. The player signs in there themselves when needed. The window gets
/// no app permissions (it is not in any capability).
///
/// Async: creating a window from a sync command deadlocks on Windows.
#[tauri::command]
async fn open_portal(app: AppHandle, confirm_pc: bool) -> Result<(), String> {
    let url: tauri::Url = launcher::DEFAULT_PORTAL_URL
        .parse()
        .map_err(|_| "주소 형식이 올바르지 않습니다.")?;
    if game_process_running(app.state::<AppState>()) {
        return Err("게임이 이미 실행 중입니다.".into());
    }
    static PRESS: AtomicU64 = AtomicU64::new(1);
    let generation = PRESS.fetch_add(1, Ordering::Relaxed);
    *app.state::<PortalState>().0.lock().unwrap() = AutoStart::armed().confirming_pc(confirm_pc);
    *app.state::<PortalWatch>().0.lock().unwrap() =
        Some(Watch::new(generation, confirm_pc, Instant::now()));
    portal_status(&app, "working");
    watch_start(app.clone(), generation);
    if let Some(w) = app.get_webview_window(PORTAL) {
        return w.navigate(url).map_err(|e| e.to_string());
    }
    let window = portal_window(&app, PORTAL, url)?
        .inner_size(1400.0, 900.0)
        .build()
        .map_err(|e| e.to_string())?;
    // Closing only hides it: ending the browser would drop the sign-in session.
    let hidden = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let _ = hidden.hide();
        }
    });
    Ok(())
}

/// The sign-in window and the popups it opens share one set of rules.
fn portal_window<'a>(
    app: &'a AppHandle,
    label: &str,
    url: tauri::Url,
) -> Result<WebviewWindowBuilder<'a, tauri::Wry, AppHandle>, String> {
    // Its own folder, so sign-in data stays apart from the app's pages.
    let data = app
        .path()
        .app_local_data_dir()
        .map_err(|e| e.to_string())?
        .join(PORTAL);
    let opener = app.clone();
    let starter = app.clone();
    Ok(
        WebviewWindowBuilder::new(app, label, WebviewUrl::External(url))
            .title("게임 시작")
            // Hidden unless the player is needed.
            .visible(false)
            .data_directory(data)
            .on_navigation(move |url| {
                let ok = launcher::portal_allows(url.as_str());
                if ok && url.scheme() == "kakaogamesstarter" {
                    eprintln!("portal: starter link opened");
                    let (ours, for_game) = {
                        let state = starter.state::<PortalState>();
                        let mut auto = state.0.lock().unwrap();
                        let for_game = !auto.on_security();
                        (auto.starter_opened(), for_game)
                    };
                    if ours && for_game {
                        if let Some(w) = starter.state::<PortalWatch>().0.lock().unwrap().as_mut() {
                            w.starter_for_game(Instant::now());
                        }
                        portal_status(&starter, "starting");
                    }
                    if let Some(link) = autologin::handler_link(url).filter(|_| ours) {
                        // Handled here, so the webview must not open it too. If
                        // Windows refuses, the webview asks as usual.
                        let opened = autologin::open_link(&link);
                        eprintln!("portal: starter started by the app: {opened}");
                        return !opened;
                    }
                }
                if !ok {
                    eprintln!("portal: blocked {}", url.host_str().unwrap_or(url.scheme()));
                }
                ok
            })
            // Popups get their own app window so the start script reaches them.
            .on_new_window(move |url, features| {
                if !launcher::portal_allows(url.as_str()) {
                    eprintln!(
                        "portal: blocked popup {}",
                        url.host_str().unwrap_or(url.scheme())
                    );
                    return NewWindowResponse::Deny;
                }
                static NEXT: AtomicU64 = AtomicU64::new(1);
                let label = format!("{PORTAL}-popup-{}", NEXT.fetch_add(1, Ordering::Relaxed));
                eprintln!(
                    "portal: popup {}{}",
                    url.host_str().unwrap_or(""),
                    url.path()
                );
                let blank = "about:blank".parse().expect("a fixed address");
                let popup = portal_window(&opener, &label, blank).and_then(|b| {
                    b.window_features(features)
                        // The size the page asks for can cut off its buttons.
                        .inner_size(1000.0, 800.0)
                        .build()
                        .map_err(|e| e.to_string())
                });
                match popup {
                    Ok(window) => NewWindowResponse::Create { window },
                    Err(e) => {
                        eprintln!("portal: popup failed: {e}");
                        NewWindowResponse::Allow
                    }
                }
            })
            // Progress reports from the start script.
            .on_document_title_changed(|_, title| {
                if let Some(report) = title.strip_prefix("pga:") {
                    eprintln!("portal: {report}");
                }
            })
            .on_page_load(|window, payload| {
                let url = payload.url();
                // There is no address bar, so the title shows where it is.
                if let Some(host) = url.host_str() {
                    let _ = window.set_title(&format!("게임 시작 — {host}"));
                }
                if payload.event() != PageLoadEvent::Finished {
                    return;
                }
                let app = window.app_handle();
                if url.host_str() == Some("security-center.kakaogames.com") {
                    portal_status(app, "pc-check");
                }
                let needed = match app.state::<PortalWatch>().0.lock().unwrap().as_mut() {
                    Some(w) => {
                        w.activity(window.label(), Instant::now());
                        needs_player(url, w.confirm_pc)
                    }
                    None => false,
                };
                if needed {
                    reveal(app, window.label());
                    portal_status(app, "needs-player");
                }
                let script = window
                    .state::<PortalState>()
                    .0
                    .lock()
                    .unwrap()
                    .script_for(url);
                // Host and path only: the query can carry tokens.
                eprintln!(
                    "portal: loaded {}{} (press button: {})",
                    url.host_str().unwrap_or(""),
                    url.path(),
                    script.is_some()
                );
                if let Some(script) = script {
                    let _ = window.eval(&script);
                }
            }),
    )
}

const SETTINGS_FILE: &str = "launcher_settings.json";

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct LauncherSettings {
    game_mode: GameMode,
    process_names: Vec<String>,
    launcher_url: Option<String>,
    #[serde(default)]
    trade_url: Option<String>,
}

fn settings_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|d| d.join(SETTINGS_FILE))
}

fn save_launcher_file(app: &AppHandle, s: &LauncherSettings) -> Result<(), String> {
    let path = settings_path(app).ok_or("설정 폴더를 찾을 수 없습니다")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(
        path,
        serde_json::to_string_pretty(s).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

fn load_launcher_file(app: &AppHandle) {
    let Some(text) = settings_path(app).and_then(|p| std::fs::read_to_string(p).ok()) else {
        return;
    };
    let Ok(saved) = serde_json::from_str::<LauncherSettings>(&text) else {
        return;
    };
    let state = app.state::<AppState>();
    let mut s = state.0.lock().unwrap();
    s.game_mode = saved.game_mode;
    if !saved.process_names.is_empty() {
        s.process_names = saved.process_names;
    }
    // Re-validate: the file could have been edited by hand.
    s.launcher_url = saved
        .launcher_url
        .and_then(|u| launcher::validate_official_url(&u).ok());
    s.trade_url = saved
        .trade_url
        .and_then(|u| launcher::validate_official_url(&u).ok());
}

#[tauri::command]
fn save_launcher_settings(
    app: AppHandle,
    state: State<AppState>,
    mode: GameMode,
    process_names: String,
    launcher_url: Option<String>,
    trade_url: Option<String>,
) -> Result<AppStatus, String> {
    let names = launcher::parse_process_names(&process_names);
    if names.is_empty() {
        return Err("프로세스 이름을 하나 이상 입력하세요.".into());
    }
    let url = match launcher_url
        .as_deref()
        .map(str::trim)
        .filter(|u| !u.is_empty())
    {
        Some(u) => Some(launcher::validate_official_url(u)?),
        None => None,
    };
    let trade = match trade_url
        .as_deref()
        .map(str::trim)
        .filter(|u| !u.is_empty())
    {
        Some(u) => Some(launcher::validate_official_url(u)?),
        None => None,
    };
    let status = {
        let mut s = state.0.lock().unwrap();
        s.trade_url = trade.clone();
        s.game_mode = mode;
        s.process_names = names.clone();
        s.launcher_url = url.clone();
        s.real_game_running = false;
        s.status()
    };
    save_launcher_file(
        &app,
        &LauncherSettings {
            game_mode: mode,
            process_names: names,
            launcher_url: url,
            trade_url: trade,
        },
    )?;
    notify_status(&app);
    Ok(status)
}

/// Opens the saved official page in the default browser. The player logs in
/// and starts the game there; the app is not involved after that.
#[tauri::command]
fn open_official_page(app: AppHandle, state: State<AppState>) -> Result<(), String> {
    let url = state
        .0
        .lock()
        .unwrap()
        .launcher_url
        .clone()
        .ok_or("공식 홈페이지 주소가 설정되지 않았습니다.")?;
    let url = launcher::validate_official_url(&url)?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

/// Executable names of running processes. Names only: no paths, command
/// lines, memory or handles are requested.
fn running_process_names() -> Vec<String> {
    let Ok(mut sys) = sysinfo::System::new() else {
        return Vec::new();
    };
    sys.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        sysinfo::ProcessRefreshKind::nothing(),
    );
    sys.processes()
        .values()
        .map(|p| p.name().to_string_lossy().into_owned())
        .collect()
}

/// Opens the saved official trade page. Nothing is added to the address: the
/// player pastes the checklist and sets the search by hand.
#[tauri::command]
fn open_trade_site(app: AppHandle, state: State<AppState>) -> Result<(), String> {
    let url = state.0.lock().unwrap().trade_url.clone().ok_or(
        "거래소 주소가 설정되지 않았습니다. 설정 > 일반에서 공식 거래소 주소를 저장하세요.",
    )?;
    let url = launcher::validate_official_url(&url)?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

/// Builds the search checklist for the current item, copies it to the
/// clipboard (a click by the player) and returns the text for the preview.
#[tauri::command]
fn copy_trade_checklist(app: AppHandle, llm: State<LlmState>) -> Result<String, String> {
    let a = llm
        .last
        .lock()
        .unwrap()
        .clone()
        .ok_or("복사할 아이템이 없습니다. 먼저 아이템을 감정하세요.")?;
    let text = poe2_core::trade::build_checklist(
        &a.item,
        &a.result,
        &engine().catalog,
        poe2_core::trade::DEFAULT_MARGIN,
    )
    .to_text();
    app.clipboard()
        .write_text(text.clone())
        .map_err(|e| e.to_string())?;
    Ok(text)
}

/// Lists running processes that look like Path of Exile, so the player can
/// copy the real executable name while the game is running.
#[tauri::command]
fn find_game_processes() -> Vec<String> {
    let names = running_process_names();
    launcher::looks_like_poe(names.iter().map(String::as_str))
}

/// Checks the process list every few seconds, only in `Real` mode. Reads
/// executable names and nothing else. When the game ends the overlay hides.
fn monitor_game(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(2));
        let state = app.state::<AppState>();
        let (mode, wanted) = {
            let s = state.0.lock().unwrap();
            (s.game_mode, s.process_names.clone())
        };
        if mode != GameMode::Real {
            continue;
        }
        let names = running_process_names();
        let running = launcher::any_running(names.iter().map(String::as_str), &wanted);
        let changed = {
            let mut s = state.0.lock().unwrap();
            let changed = s.real_game_running != running;
            s.real_game_running = running;
            if changed && !running {
                s.overlay_visible = false;
            }
            changed
        };
        if changed {
            if !running {
                if let Some(w) = app.get_webview_window("overlay") {
                    let _ = w.hide();
                }
            }
            notify_status(&app);
        }
    });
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
    cancel_llm(&app);
    save_overlay_position(&app);
    if let Some(w) = app.get_webview_window("overlay") {
        let _ = w.hide();
    }
    {
        let mut s = state.0.lock().unwrap();
        s.overlay_visible = false;
    }
    notify_status(&app);
}

/// How often the clipboard is checked for a new copy.
const CLIPBOARD_POLL: std::time::Duration = std::time::Duration::from_millis(400);

/// Windows bumps this number on every copy, so a repeat copy of the same item
/// is noticed without reading the clipboard.
#[cfg(windows)]
fn clipboard_sequence() -> u32 {
    #[link(name = "user32")]
    extern "system" {
        fn GetClipboardSequenceNumber() -> u32;
    }
    // SAFETY: takes no arguments and only returns a counter.
    unsafe { GetClipboardSequenceNumber() }
}

#[cfg(not(windows))]
fn clipboard_sequence() -> u32 {
    0
}

/// Shows the overlay when the player copies an item.
///
/// Watches only while the overlay is ready or showing and auto-show is on. It
/// never sends or listens for keys: the player presses Ctrl+C in the game.
/// Copied text that is not an item is ignored.
fn watch_clipboard(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(CLIPBOARD_POLL);
        let seq = clipboard_sequence();
        if !app
            .state::<AppState>()
            .0
            .lock()
            .unwrap()
            .clipboard_changed(seq)
        {
            continue;
        }
        show_clipboard_item(&app);
    });
}

/// Reads the clipboard once and shows the overlay if it holds an item.
fn show_clipboard_item(app: &AppHandle) {
    let Ok(text) = app.clipboard().read_text() else {
        return;
    };
    let profile = app.state::<ProfileState>().0.lock().unwrap().clone();
    // Not an item (or empty): do nothing, show nothing.
    let Ok(assessment) = assess(&text, &profile) else {
        return;
    };
    let assessment = with_wear(app, assessment);
    if let Some(w) = app.get_webview_window("overlay") {
        remember_assessment(app, &assessment);
        let _ = app.emit_to("overlay", "overlay:result", &assessment);
        // show() without set_focus(): the game keeps keyboard focus.
        let _ = w.show();
        app.state::<AppState>().0.lock().unwrap().overlay_visible = true;
        notify_status(app);
    }
}

/// One hotkey press: at most one clipboard read, then parse, assess, show.
fn on_hotkey(app: &AppHandle) {
    let state = app.state::<AppState>();
    let action = state.0.lock().unwrap().hotkey_action();
    match action {
        HotkeyAction::Ignore => {}
        HotkeyAction::Hide => hide_overlay(app.clone(), state),
        HotkeyAction::Show => show_clipboard_item(app),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(AppState::new())
        .manage(LlmState {
            config: Mutex::new(LlmConfig::default()),
            last: Mutex::new(None),
            current: Mutex::new(None),
            next_id: AtomicU64::new(0),
        })
        .manage(MarketState {
            config: Mutex::new(MarketConfig::default()),
            client: Arc::new(MarketClient::new()),
            busy: AtomicBool::new(false),
        })
        .manage(ProfileState(Mutex::new(BuildProfile::default())))
        .manage(CharacterState::default())
        .manage(PortalState::default())
        .manage(PortalWatch::default())
        .manage(HistoryState::default())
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
            *app.state::<ProfileState>().0.lock().unwrap() = load_profile_file(app.handle());
            if let Some(text) =
                history_path(app.handle()).and_then(|p| std::fs::read_to_string(p).ok())
            {
                let entries = history::parse(&text);
                *app.state::<LlmState>().last.lock().unwrap() = newest_assessment(&entries);
                *app.state::<HistoryState>().0.lock().unwrap() = entries;
            }
            watch_clipboard(app.handle().clone());
            load_launcher_file(app.handle());
            *app.state::<LlmState>().config.lock().unwrap() = load_llm_config(app.handle());
            *app.state::<MarketState>().config.lock().unwrap() = load_market_config(app.handle());
            monitor_game(app.handle().clone());
            load_character_file(app.handle());
            watch_game_log(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            game_process_running,
            get_history,
            cancel_start,
            clear_history,
            show_portal,
            assess_text,
            get_character,
            save_character,
            get_status,
            set_mock_game,
            set_manual_ready,
            set_auto_refresh,
            get_llm_config,
            get_market_config,
            save_market_config,
            market_lookup,
            save_llm_config,
            test_llm_connection,
            llm_explain,
            llm_cancel,
            save_launcher_settings,
            open_official_page,
            open_portal,
            open_trade_site,
            copy_trade_checklist,
            find_game_processes,
            list_archetypes,
            list_stats,
            archetype_weights,
            get_profile,
            save_profile_settings,
            set_equipment,
            clear_equipment,
            list_samples,
            copy_sample,
            hide_overlay
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;
    use poe2_core::VerdictKind;

    const LOW: &str =
        include_str!("../../../../crates/poe2-core/tests/fixtures/en/ring_low_value.txt");
    const GOOD: &str =
        include_str!("../../../../crates/poe2-core/tests/fixtures/en/ring_life_res_rare.txt");

    fn profile_with_ring(text: &str) -> BuildProfile {
        let mut p = BuildProfile {
            archetype: Some("life_resist".into()),
            ..Default::default()
        };
        p.equipment
            .insert("ring1".into(), parse_item(text).unwrap());
        p
    }

    #[test]
    fn archetype_weights_are_used_when_profile_has_none() {
        let p = effective_profile(&profile_with_ring(LOW));
        assert!(p.weights.contains_key("maximum_life"));
    }

    #[test]
    fn own_weights_win_over_archetype() {
        let mut p = profile_with_ring(LOW);
        p.weights.insert("strength".into(), 1.0);
        assert_eq!(effective_profile(&p).weights.len(), 1);
    }

    #[test]
    fn good_ring_beats_weak_equipped_ring() {
        let a = assess(GOOD, &profile_with_ring(LOW)).unwrap();
        assert_eq!(a.verdict.kind, VerdictKind::Equip);
        assert_eq!(a.comparisons.len(), 2);
    }

    #[test]
    fn empty_profile_still_gives_a_verdict() {
        let a = assess(LOW, &BuildProfile::default()).unwrap();
        assert!(a.comparisons.is_empty());
        assert_eq!(a.verdict.kind, VerdictKind::Salvage);
    }

    #[test]
    fn non_item_text_is_an_error() {
        assert!(assess("hello", &BuildProfile::default()).is_err());
    }
}

#[cfg(test)]
mod restore_tests {
    use super::*;

    #[test]
    fn the_newest_appraisal_survives_a_restart() {
        let text =
            include_str!("../../../../crates/poe2-core/tests/fixtures/ko/sample_crossbow_01.txt");
        let a = assess(text, &BuildProfile::default()).unwrap();
        let mut entries = Vec::new();
        history::add(&mut entries, 1, serde_json::to_value(&a).unwrap());
        let back = newest_assessment(&history::parse(&serde_json::to_string(&entries).unwrap()));
        assert_eq!(back.map(|b| b.item.base_type), Some(a.item.base_type));
        assert!(newest_assessment(&[]).is_none());
    }
}

#[cfg(test)]
mod process_tests {
    use super::*;

    #[test]
    fn process_listing_returns_names_without_panicking() {
        let names = running_process_names();
        assert!(!names.is_empty(), "expected at least this test process");
    }
}
