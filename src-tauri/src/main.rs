mod api_client;
mod build_engine;
mod champion_data;
mod database;
mod event_detector;
mod game_analyzer;
mod item_breakpoints;
mod live_client;
mod live_client_converter;
mod lcu_client;
mod llm_client;
mod matchup_database;
mod memory_jitter;
mod meta_db;
mod ugg_real_client;
mod objective_setup;
mod overlay_manager;
mod overlay_window;
mod role_engine;
mod state_manager;
mod summoner_tracker;
mod test_mock;
mod ugg_client;

use state_manager::StateManager;
use tauri::{AppHandle, Manager, State};
use tokio::runtime::Runtime;
use tracing::{debug, info, warn, error, Level};
use std::sync::Arc;
use futures_util::StreamExt;

// Unused modules kept for compilation compatibility
#[allow(unused_imports)]
use crate::database as _db;
#[allow(unused_imports)]
use crate::champion_data as _cd;

pub struct AppState {
    state_manager: Arc<StateManager>,
    app_handle: AppHandle,
}

#[tauri::command]
async fn get_game_state(state: State<'_, AppState>) -> Result<state_manager::GameState, String> {
    Ok(state.state_manager.get_state().await)
}

#[cfg(windows)]
fn set_window_click_through(window: &tauri::WebviewWindow, click_through: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE,
        WS_EX_LAYERED, WS_EX_TRANSPARENT,
    };

    unsafe {
        if let Ok(tauri_hwnd) = window.hwnd() {
            let hwnd: HWND = std::mem::transmute_copy(&tauri_hwnd);
            let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
            let new_style = if click_through {
                ex_style | WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0
            } else {
                ex_style & !WS_EX_TRANSPARENT.0
            };
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_style as isize);
        }
    }
}

#[cfg(not(windows))]
fn set_window_click_through(_window: &tauri::WebviewWindow, _click_through: bool) {}

#[tauri::command]
async fn toggle_overlay(state: State<'_, AppState>) -> Result<bool, String> {
    let active = state.state_manager.get_overlay_manager().toggle_overlay();
    if let Some(window) = state.app_handle.get_webview_window("main") {
        if active {
            let _ = window.show();
            set_window_click_through(&window, true);
        } else {
            let _ = window.hide();
        }
    }
    Ok(active)
}

#[tauri::command]
async fn get_build_recommendation(
    champion_id: i32,
    lane: String,
    _enemy_champions: Vec<i32>,
    state: State<'_, AppState>,
) -> Result<build_engine::BuildRecommendation, String> {
    Ok(build_engine::BuildRecommendation {
        champion_id,
        lane: lane.clone(),
        starting_items: vec![
            build_engine::RecommendedItem { item_id: 1054, name: "Doran's Shield".to_string(), icon_url: "".to_string(), priority: 1, reason: "Safe starter".to_string() },
            build_engine::RecommendedItem { item_id: 2003, name: "Health Potion".to_string(), icon_url: "".to_string(), priority: 2, reason: "Sustain".to_string() },
        ],
        core_items: vec![
            build_engine::RecommendedItem { item_id: 3071, name: "Black Cleaver".to_string(), icon_url: "".to_string(), priority: 1, reason: "Core".to_string() },
            build_engine::RecommendedItem { item_id: 3053, name: "Sterak's Gage".to_string(), icon_url: "".to_string(), priority: 2, reason: "Survivability".to_string() },
            build_engine::RecommendedItem { item_id: 3748, name: "Titanic Hydra".to_string(), icon_url: "".to_string(), priority: 3, reason: "Wave clear".to_string() },
        ],
        situational_items: vec![
            build_engine::RecommendedItem { item_id: 3075, name: "Thornmail".to_string(), icon_url: "".to_string(), priority: 4, reason: "vs auto-attackers".to_string() },
        ],
        boots: vec![
            build_engine::RecommendedItem { item_id: 3111, name: "Mercury's Treads".to_string(), icon_url: "".to_string(), priority: 2, reason: "Tenacity".to_string() },
        ],
        runes: build_engine::RecommendedRunes {
            primary_path: 8000,
            secondary_path: 8400,
            keystones: vec![8010],
            primary_slots: vec![9101, 9111, 8014],
            secondary_slots: vec![8446, 8473],
            stat_shards: vec![5005, 5008, 5002],
        },
        summoner_spells: vec![4, 12],
        skill_order: vec!["Q".to_string(), "W".to_string(), "E".to_string(), "Q".to_string(), "Q".to_string()],
        reasoning: "Standard top lane build.".to_string(),
        win_rate: 52.5,
        pick_rate: 15.3,
        sample_size: 12500,
        patch: "14.10".to_string(),
    })
}

#[tauri::command]
async fn get_game_analysis(state: State<'_, AppState>) -> Result<Option<game_analyzer::GameAnalysis>, String> {
    let game_state = state.state_manager.get_state().await;
    Ok(game_state.game_analysis)
}

#[tauri::command]
async fn get_champion_info(
    _champion_id: i32,
    _state: State<'_, AppState>,
) -> Result<Option<champion_data::Champion>, String> {
    Ok(None)
}

#[tauri::command]
async fn get_player_stats(
    _summoner_id: String,
    _state: State<'_, AppState>,
) -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({
        "overall": {},
        "tilt_status": "Stable",
        "recent_wr": 0.5,
    }))
}

fn main() {
    // Load .env file for API keys
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_max_level(if cfg!(debug_assertions) { Level::DEBUG } else { Level::WARN })
        .init();

    tauri::Builder::default()
        .setup(move |app| {
            let app_handle = app.handle().clone();
            let state_manager = Arc::new(StateManager::new(app_handle.clone()));

            app.manage(AppState {
                state_manager: state_manager.clone(),
                app_handle: app_handle.clone(),
            });

            // Periodic state heartbeat
            let state_manager_heartbeat = state_manager.clone();
            tauri::async_runtime::spawn(async move {
                let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(1));
                loop {
                    interval.tick().await;
                    state_manager_heartbeat.emit_state().await;
                }
            });

            // Memory jitter task
            tauri::async_runtime::spawn(memory_jitter::start_memory_jitter());

            // Mock data injector
            let nexus_mock = std::env::var("NEXUS_MOCK").unwrap_or_default();
            info!("NEXUS_MOCK env var: '{}'", nexus_mock);
            if nexus_mock == "1" {
                let state_mock = state_manager.clone();
                info!("🎭 Mock mode active — starting in 3s");
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
                    test_mock::run_mock_loop(state_mock).await;
                });
            }

            // LCU WebSocket client
            let state_lcu = state_manager.clone();
            tauri::async_runtime::spawn(async move {
                match lcu_client::LcuClient::discover().await {
                    Ok(client) => {
                        info!("LCU client discovered, starting WebSocket stream...");
                        let stream = client.connect_with_backoff().await;
                        tokio::pin!(stream);
                        state_lcu.set_connected(true).await;
                        while let Some(msg) = stream.next().await {
                            match msg {
                                Ok(data) => state_lcu.handle_event(&data).await,
                                Err(e) => error!("LCU error: {}", e),
                            }
                        }
                        state_lcu.set_connected(false).await;
                    }
                    Err(e) => error!("Failed to discover LCU: {}", e),
                }
            });

            let state_live = state_manager.clone();
            tauri::async_runtime::spawn(async move {
                let live_client = live_client::LiveClient::new();
                let mut was_in_game = false;
                let mut last_draft_my_team: Vec<(i32, bool)> = vec![];
                let mut last_draft_enemy_team: Vec<(i32, bool)> = vec![];
                let mut last_build_champ_id: i32 = 0;

                loop {
                    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

                    let phase = state_live.get_state().await.overlay_phase;
                    let is_in_game = phase == "InGame" || phase == "InProgress";

                    if is_in_game {
                        was_in_game = true;
                        if let Ok(data) = live_client.poll_game_data().await {
                            debug!("Live client: {:.0}s", data.game_data.game_time);
                            // Handle data + get detected events
                            let events = state_live.handle_live_client_data(data).await;
                            // Spawn a non-blocking LLM task per event
                            for event in events {
                                let sm = state_live.clone();
                                tokio::spawn(async move {
                                    sm.process_game_event(event).await;
                                });
                            }
                        }
                    } else if was_in_game && !is_in_game {
                        was_in_game = false;
                        state_live.reset_event_detector().await;
                        debug!("Left game — event detector reset");
                    }

                    // Draft analysis trigger
                    if phase == "ChampSelect" {
                        let st = state_live.get_state().await;
                        let my_team_state: Vec<(i32, bool)> = st.my_team.iter().map(|p| (p.champion_id, p.is_locked_in)).collect();
                        let enemy_team_state: Vec<(i32, bool)> = st.enemy_team.iter().map(|p| (p.champion_id, p.is_locked_in)).collect();
                        
                        let has_any_champs = st.my_team.iter().any(|p| p.champion_id != 0) || st.enemy_team.iter().any(|p| p.champion_id != 0);
                        let comp_changed = my_team_state != last_draft_my_team || enemy_team_state != last_draft_enemy_team;
                        let is_analyzing = st.draft_analysis.as_ref().map_or(false, |a| a.overall_advice == "Analyzing team compositions...");

                        if (st.draft_analysis.is_none() || (comp_changed && !is_analyzing)) && has_any_champs {
                            last_draft_my_team = my_team_state.clone();
                            last_draft_enemy_team = enemy_team_state.clone();
                            
                            let sm = state_live.clone();
                            
                            let old_analysis = st.draft_analysis.clone().unwrap_or_else(|| crate::state_manager::DraftAnalysis {
                                overall_advice: "Analyzing team compositions...".to_string(),
                                champion_analysis: std::collections::HashMap::new(),
                                team_tags: vec![],
                                enemy_tags: vec![],
                            });
                            
                            // Immediately mark as "Loading..." so we don't spam requests
                            sm.update_draft_advice(crate::state_manager::DraftAnalysis {
                                overall_advice: "Analyzing team compositions...".to_string(),
                                champion_analysis: old_analysis.champion_analysis,
                                team_tags: old_analysis.team_tags,
                                enemy_tags: old_analysis.enemy_tags,
                            }).await;
                            
                            let llm = sm.get_llm_client();
                            tokio::spawn(async move {
                                let st = sm.get_state().await;
                                
                                // Fetch U.GG data first
                                let mut local_analyses = std::collections::HashMap::new();
                                for p in st.my_team.iter().chain(st.enemy_team.iter()) {
                                    if p.champion_id != 0 && !p.champion_name.is_empty() {
                                        if let Some(data) = sm.hydrate_champion_analysis(p.champion_id, &p.champion_name, &p.lane).await {
                                            local_analyses.insert(p.champion_id.to_string(), data);
                                        }
                                    }
                                }
                                
                                // Send initial local data so UI updates instantly
                                let mut current_analysis = st.draft_analysis.clone().unwrap_or_else(|| crate::state_manager::DraftAnalysis {
                                    overall_advice: "Analyzing team compositions...".to_string(),
                                    champion_analysis: local_analyses.clone(),
                                    team_tags: vec![],
                                    enemy_tags: vec![],
                                });
                                current_analysis.champion_analysis = local_analyses.clone();
                                sm.update_draft_advice(current_analysis.clone()).await;

                                // Then fetch LLM insight for team overall advice
                                let my_champ_id = st.my_champion_id.unwrap_or(0);
                                match llm.insight_draft(&st.my_team, &st.enemy_team, my_champ_id).await {
                                    Ok(mut analysis) => {
                                        let current_state = sm.get_state().await;
                                        if let Some(current_draft) = current_state.draft_analysis {
                                            for (champ_id_str, mut data) in current_draft.champion_analysis {
                                                if let Some(llm_data) = analysis.champion_analysis.get(&champ_id_str) {
                                                    data.damage_type = llm_data.damage_type.clone();
                                                    data.scaling = llm_data.scaling.clone();
                                                    data.key_info = llm_data.key_info.clone();
                                                }
                                                analysis.champion_analysis.insert(champ_id_str, data);
                                            }
                                        }
                                        sm.update_draft_advice(analysis).await;
                                    }
                                    Err(e) => {
                                        tracing::error!("LLM Draft Insight Failed: {}", e);
                                        current_analysis.overall_advice = "Analysis failed (LLM). Local stats loaded.".to_string();
                                        sm.update_draft_advice(current_analysis).await;
                                    }
                                }
                            });
                        }       // Build recommendation trigger
                        let my_champ_id = st.my_champion_id.unwrap_or(0);
                        if my_champ_id != 0 && my_champ_id != last_build_champ_id {
                            last_build_champ_id = my_champ_id;
                            let sm = state_live.clone();
                            let llm = sm.get_llm_client();
                            let ugg_client = crate::ugg_client::UggClient::new(llm);
                            
                            let my_lane = st.my_lane.clone().unwrap_or_else(|| "Unknown".to_string());
                            let enemy_names: Vec<String> = st.enemy_team.iter().map(|p| p.summoner_name.clone()).collect();
                            
                            tokio::spawn(async move {
                                // For now, we don't have champion names easily available here without the DB,
                                // so we just pass the ID as string. The LLM can figure it out.
                                match ugg_client.fetch_pro_build(my_champ_id, &my_champ_id.to_string(), &my_lane, &enemy_names).await {
                                    Ok(build) => {
                                        sm.update_build_recommendation(build).await;
                                    }
                                    Err(e) => {
                                        tracing::error!("Failed to fetch pro build: {}", e);
                                    }
                                }
                            });
                        }
                    }
                }
            });

            // Overlay window click-through
            if let Some(window) = app.get_webview_window("main") {
                set_window_click_through(&window, true);
                info!("Overlay window click-through enabled");
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_game_state,
            toggle_overlay,
            get_build_recommendation,
            get_game_analysis,
            get_champion_info,
            get_player_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
