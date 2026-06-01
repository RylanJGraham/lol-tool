use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

use crate::build_engine::{BuildRecommendation, GameStateContext};
use crate::event_detector::{EventDetector, GameEvent};
use crate::game_analyzer::{GameAnalysis, LiveGameState, TeamStats, PlayerStats};
use crate::llm_client::{LlmClient, LlmInsight, make_insight};
use crate::overlay_manager::{OverlayManager, OverlayPhase};
use crate::role_engine::PlayerRole;
use crate::live_client::LiveGameData;
use crate::summoner_tracker::SummonerTracker;
use crate::objective_setup::{ObjectiveEngine, WaveMath};
use crate::matchup_database::MatchupDatabase;
use crate::item_breakpoints::ItemBreakpointEngine;

/// The full game state sent to the frontend on every heartbeat
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct GameState {
    pub game_phase: String,
    pub overlay_phase: String,
    pub summoner_id: Option<String>,
    pub summoner_name: Option<String>,
    pub puuid: Option<String>,
    pub region: Option<String>,

    // Champ Select
    pub my_team: Vec<TeamMember>,
    pub enemy_team: Vec<TeamMember>,
    pub my_champion_id: Option<i32>,
    pub my_lane: Option<String>,
    pub champ_select_timer: f64,
    pub draft_analysis: Option<DraftAnalysis>,

    // Loading / In-Game
    pub live_game: Option<LiveGameState>,
    pub game_analysis: Option<GameAnalysis>,
    pub build_recommendation: Option<BuildRecommendation>,

    // Post-Game
    pub last_match_result: Option<MatchResult>,
    pub performance_summary: Option<PerformanceSummary>,

    // General
    pub connection_status: String,
    pub current_patch: String,

    // LLM insights — flash cards shown on the overlay
    pub llm_insights: Vec<LlmInsight>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct DraftAnalysis {
    pub overall_advice: String,
    #[serde(default)]
    pub champion_analysis: std::collections::HashMap<String, ChampionDraftAnalysis>,
    #[serde(default)]
    pub team_tags: Vec<String>,
    #[serde(default)]
    pub enemy_tags: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ChampionDraftAnalysis {
    pub role: String,
    pub win_percent: String,
    pub damage_type: String,
    pub scaling: String,
    pub meta_rating: String,
    pub key_info: Vec<String>,
    pub counters: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TeamMember {
    pub summoner_id: String,
    pub summoner_name: String,
    pub champion_id: i32,
    pub champion_name: String,
    pub lane: String,
    pub team_id: i32,
    pub spell1_id: i32,
    pub spell2_id: i32,
    pub rank: Option<String>,
    pub win_rate: Option<f64>,
    pub cell_id: i64,
    pub is_locked_in: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MatchResult {
    pub match_id: String,
    pub win: bool,
    pub champion_id: i32,
    pub kills: i32,
    pub deaths: i32,
    pub assists: i32,
    pub cs: i32,
    pub gold: i32,
    pub damage: i32,
    pub grade: String,
    pub lp_change: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PerformanceSummary {
    pub recent_wr: f64,
    pub total_games: i32,
    pub avg_kda: String,
    pub tilt_status: String,
    pub best_champion: String,
    pub improvement_areas: Vec<String>,
}

pub struct StateManager {
    app_handle: AppHandle,
    state: RwLock<GameState>,
    overlay_manager: OverlayManager,
    event_history: RwLock<Vec<Value>>,
    build_engine: crate::build_engine::BuildEngine,
    game_analyzer: crate::game_analyzer::GameAnalyzer,
    summoner_tracker: RwLock<SummonerTracker>,
    objective_engine: RwLock<ObjectiveEngine>,
    matchup_db: MatchupDatabase,
    item_breakpoint_engine: RwLock<ItemBreakpointEngine>,
    // New: LLM + event detection
    event_detector: RwLock<EventDetector>,
    llm_client: Arc<LlmClient>,
    pub meta_db: Arc<crate::meta_db::MetaDatabase>,
    pub ugg_client: Arc<crate::ugg_real_client::UggRealClient>,
}

impl StateManager {
    pub fn new(app_handle: AppHandle) -> Self {
        let mut initial_state = GameState::default();
        initial_state.current_patch = "14.10".to_string();
        initial_state.connection_status = "Disconnected".to_string();

        // Load OpenRouter key from env (dotenvy loads .env in main())
        let api_key = std::env::var("OPENROUTER_KEY").unwrap_or_default();
        if api_key.is_empty() {
            warn!("OPENROUTER_KEY not set — LLM insights will be disabled");
        } else {
            info!("OpenRouter key loaded ({} chars)", api_key.len());
        }

        let llm_client = Arc::new(LlmClient::new(api_key));

        let app_data_dir = app_handle.path().app_data_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        std::fs::create_dir_all(&app_data_dir).ok();
        
        let db_path = app_data_dir.join("meta.db");
        let meta_db = Arc::new(crate::meta_db::MetaDatabase::new(db_path).expect("Failed to open Meta DB"));
        
        let ugg_cache_dir = app_data_dir.join("ugg_cache");
        std::fs::create_dir_all(&ugg_cache_dir).ok();
        let ugg_client = Arc::new(crate::ugg_real_client::UggRealClient::new(ugg_cache_dir).expect("Failed to initialize UGG API"));

        Self {
            app_handle,
            state: RwLock::new(initial_state),
            overlay_manager: OverlayManager::new(),
            event_history: RwLock::new(Vec::with_capacity(200)),
            build_engine: crate::build_engine::BuildEngine::new(llm_client.clone()),
            game_analyzer: crate::game_analyzer::GameAnalyzer::new(),
            summoner_tracker: RwLock::new(SummonerTracker::new()),
            objective_engine: RwLock::new(ObjectiveEngine::new()),
            matchup_db: MatchupDatabase::new(),
            item_breakpoint_engine: RwLock::new(ItemBreakpointEngine::new()),
            event_detector: RwLock::new(EventDetector::new()),
            llm_client,
            meta_db,
            ugg_client,
        }
    }

    pub fn get_overlay_manager(&self) -> &OverlayManager {
        &self.overlay_manager
    }

    pub fn get_llm_client(&self) -> Arc<LlmClient> {
        self.llm_client.clone()
    }

    pub async fn hydrate_champion_analysis(&self, champion_id: i32, champion_name: &str, lane: &str) -> Option<ChampionDraftAnalysis> {
        let role = match lane.to_uppercase().as_str() {
            "TOP" => ugg_types::mappings::Role::Top,
            "JUNGLE" => ugg_types::mappings::Role::Jungle,
            "MIDDLE" | "MID" => ugg_types::mappings::Role::Mid,
            "BOTTOM" | "ADC" => ugg_types::mappings::Role::ADCarry,
            "UTILITY" | "SUPPORT" => ugg_types::mappings::Role::Support,
            _ => ugg_types::mappings::Role::None,
        };

        let role_str = match role {
            ugg_types::mappings::Role::Top => "TOP",
            ugg_types::mappings::Role::Jungle => "JUNGLE",
            ugg_types::mappings::Role::Mid => "MIDDLE",
            ugg_types::mappings::Role::ADCarry => "BOTTOM",
            ugg_types::mappings::Role::Support => "UTILITY",
            ugg_types::mappings::Role::None => "NONE",
            _ => "NONE",
        };

        let meta_opt = self.meta_db.get_meta(champion_id, role_str).unwrap_or(None);
        
        let (overview, matchups) = if let Some(meta) = meta_opt {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
            if now - meta.updated_at < 86400 {
                let overview: ugg_types::overview::Overview = serde_json::from_str(&meta.overview_json).ok()?;
                let matchups: ugg_types::matchups::MatchupData = serde_json::from_str(&meta.matchups_json).ok()?;
                (overview, matchups)
            } else {
                self.fetch_and_cache(champion_id, champion_name, role, role_str).await?
            }
        } else {
            self.fetch_and_cache(champion_id, champion_name, role, role_str).await?
        };

        let matches = overview.matches();
        let wins = overview.abilities().wins;
        let winrate = wins as f64 / matches as f64; 
        
        let counters = matchups.worst_matchups.iter().take(3).map(|m| m.champion_id.to_string()).collect::<Vec<_>>();

        Some(ChampionDraftAnalysis {
            role: role_str.to_string(),
            win_percent: format!("{:.1}%", winrate * 100.0),
            damage_type: "Unknown".to_string(), 
            scaling: "Unknown".to_string(),
            meta_rating: "A".to_string(), 
            key_info: vec![format!("Matches: {}", matches)],
            counters,
        })
    }

    async fn fetch_and_cache(&self, champion_id: i32, champion_name: &str, role: ugg_types::mappings::Role, role_str: &str) -> Option<(ugg_types::overview::Overview, ugg_types::matchups::MatchupData)> {
        match self.ugg_client.fetch_champion_data(champion_name, role).await {
            Ok((overview, matchups)) => {
                let overview_json = serde_json::to_string(&overview).unwrap_or_default();
                let matchups_json = serde_json::to_string(&matchups).unwrap_or_default();
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
                let _ = self.meta_db.insert_meta(&crate::meta_db::LocalChampMeta {
                    champion_id,
                    role: role_str.to_string(),
                    overview_json,
                    matchups_json,
                    updated_at: now,
                });
                Some((overview, matchups))
            }
            Err(e) => {
                tracing::warn!("Failed to fetch UGG data for {}: {}", champion_name, e);
                None
            }
        }
    }

    pub async fn set_connected(&self, is_connected: bool) {
        let mut state = self.state.write().await;
        state.connection_status = if is_connected { "Connected".to_string() } else { "Disconnected".to_string() };
    }

    /// Reset the event detector between games
    pub async fn reset_event_detector(&self) {
        self.event_detector.write().await.reset();
        info!("Event detector reset");
    }

    /// Handle an incoming LCU WebSocket event
    pub async fn handle_event(&self, event: &Value) {
        // WAMP events are arrays: [8, "OnJsonApiEvent", { payload }]
        let payload = event.get(2).unwrap_or(event);

        debug!("Processing LCU event: {}", payload);

        {
            let mut history = self.event_history.write().await;
            if history.len() >= 200 {
                history.remove(0);
            }
            history.push(payload.clone());
        }

        let event_type = payload
            .get("uri")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");

        match event_type {
            "/lol-gameflow/v1/gameflow-phase" => {
                self.handle_gameflow_phase(payload).await;
            }
            "/lol-champ-select/v1/session" | "/lol-lobby-team-builder/champ-select/v1/session" => {
                self.handle_champ_select(payload).await;
            }
            "/lol-gameflow/v1/session" => {
                self.handle_game_session(payload).await;
            }
            "/lol-matchmaking/v1/ready-check" => {
                self.handle_ready_check(payload).await;
            }
            "/lol-gameflow/v1/window-event" => {
                self.handle_window_event(payload).await;
            }
            "/lol-gameflow/v1/active-patcher"
            | "/lol-gameflow/v1/gameflow-metadata/player-status"
            | "/lol-inventory/v1/wallet" => {
                debug!("Received metadata event: {}", event_type);
            }
            _ => {
                if event_type.contains("liveclientdata") || event_type.contains("gamestats") {
                    self.handle_live_game_event(payload).await;
                } else {
                    debug!("Unhandled event type: {}", event_type);
                }
            }
        }

        self.emit_state().await;
    }

    async fn handle_gameflow_phase(&self, event: &Value) {
        if let Some(phase) = event.get("data").and_then(|v| v.as_str()) {
            info!("Game phase changed: {}", phase);

            let overlay_phase = OverlayManager::phase_from_gameflow(phase);
            self.overlay_manager.set_phase(overlay_phase.clone()).await;

            let mut state = self.state.write().await;
            state.game_phase = phase.to_string();
            state.overlay_phase = format!("{:?}", overlay_phase);
            state.connection_status = "Connected".to_string();

            if phase == "None" || phase == "Lobby" {
                state.live_game = None;
                state.game_analysis = None;
                state.build_recommendation = None;
                state.llm_insights.clear();
                state.draft_analysis = None;
                state.my_team.clear();
                state.enemy_team.clear();
                state.my_champion_id = None;
                state.my_lane = None;
                state.champ_select_timer = 0.0;
                drop(state);
                self.summoner_tracker.write().await.reset();
                self.item_breakpoint_engine.write().await.reset();
                self.objective_engine.write().await.reset();
                self.event_detector.write().await.reset();
                return;
            }
        }
    }

    async fn handle_champ_select(&self, event: &Value) {
        if let Some(data) = event.get("data") {
            let mut state = self.state.write().await;
            
            // If connected mid-phase, force state sync
            if state.overlay_phase != "ChampSelect" {
                state.overlay_phase = "ChampSelect".to_string();
                state.game_phase = "ChampSelect".to_string();
                state.connection_status = "Connected".to_string();
            }

            // Extract pick actions to track hovers and lockins
            let mut pick_actions = HashMap::new();
            if let Some(actions_groups) = data.get("actions").and_then(|v| v.as_array()) {
                for group in actions_groups {
                    if let Some(group_arr) = group.as_array() {
                        for action in group_arr {
                            if action.get("type").and_then(|v| v.as_str()) == Some("pick") {
                                if let Some(actor_id) = action.get("actorCellId").and_then(|v| v.as_i64()) {
                                    let champ_id = action.get("championId").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                                    let completed = action.get("completed").and_then(|v| v.as_bool()).unwrap_or(false);
                                    pick_actions.insert(actor_id, (champ_id, completed));
                                }
                            }
                        }
                    }
                }
            }

            if let Some(my_team) = data.get("myTeam").and_then(|v| v.as_array()) {
                state.my_team = my_team
                    .iter()
                    .map(|p| {
                        let cell_id = p.get("cellId").and_then(|v| v.as_i64()).unwrap_or(-1);
                        let champion_pick_intent = p.get("championPickIntent").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        let player_champ_id = p.get("championId").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        
                        let (champion_id, is_locked_in) = if let Some(&(action_champ, completed)) = pick_actions.get(&cell_id) {
                            if completed {
                                (action_champ, true)
                            } else {
                                let active_champ = if action_champ != 0 { action_champ } else if player_champ_id != 0 { player_champ_id } else { champion_pick_intent };
                                (active_champ, false)
                            }
                        } else {
                            let is_locked = player_champ_id != 0;
                            let active_champ = if player_champ_id != 0 { player_champ_id } else { champion_pick_intent };
                            (active_champ, is_locked)
                        };

                        TeamMember {
                            summoner_id: p.get("summonerId").and_then(|v| {
                                if let Some(n) = v.as_u64() { Some(n.to_string()) } else { v.as_str().map(|s| s.to_string()) }
                            }).unwrap_or_default(),
                            summoner_name: p
                                .get("summonerName")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Unknown")
                                .to_string(),
                            champion_name: crate::champion_data::get_champion_name(champion_id).to_string(),
                            champion_id,
                            lane: p
                                .get("assignedPosition")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            team_id: 100,
                            spell1_id: p.get("spell1Id").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                            spell2_id: p.get("spell2Id").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                            rank: None,
                            win_rate: None,
                            cell_id,
                            is_locked_in,
                        }
                    })
                    .collect();
            }

            if let Some(their_team) = data.get("theirTeam").and_then(|v| v.as_array()) {
                state.enemy_team = their_team
                    .iter()
                    .map(|p| {
                        let cell_id = p.get("cellId").and_then(|v| v.as_i64()).unwrap_or(-1);
                        let champion_pick_intent = p.get("championPickIntent").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        let player_champ_id = p.get("championId").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        
                        let (champion_id, is_locked_in) = if let Some(&(action_champ, completed)) = pick_actions.get(&cell_id) {
                            if completed {
                                (action_champ, true)
                            } else {
                                let active_champ = if action_champ != 0 { action_champ } else if player_champ_id != 0 { player_champ_id } else { champion_pick_intent };
                                (active_champ, false)
                            }
                        } else {
                            let is_locked = player_champ_id != 0;
                            let active_champ = if player_champ_id != 0 { player_champ_id } else { champion_pick_intent };
                            (active_champ, is_locked)
                        };

                        TeamMember {
                            summoner_id: p.get("summonerId").and_then(|v| {
                                if let Some(n) = v.as_u64() { Some(n.to_string()) } else { v.as_str().map(|s| s.to_string()) }
                            }).unwrap_or_default(),
                            summoner_name: p
                                .get("summonerName")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Unknown")
                                .to_string(),
                            champion_name: crate::champion_data::get_champion_name(champion_id).to_string(),
                            champion_id,
                            lane: p
                                .get("assignedPosition")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            team_id: 200,
                            spell1_id: p.get("spell1Id").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                            spell2_id: p.get("spell2Id").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                            rank: None,
                            win_rate: None,
                            cell_id,
                            is_locked_in,
                        }
                    })
                    .collect();
            }

            if let Some(timer) = data
                .get("timer")
                .and_then(|t| t.get("adjustedTimeLeftInPhase"))
                .and_then(|v| v.as_f64())
            {
                state.champ_select_timer = timer / 1000.0;
            }

            let local_cell_id = data.get("localPlayerCellId").and_then(|v| v.as_i64()).unwrap_or(-1);
            if local_cell_id != -1 {
                let me_opt = state.my_team.iter().find(|p| p.cell_id == local_cell_id).map(|p| (p.champion_id, p.lane.clone()));
                if let Some((champ_id, lane)) = me_opt {
                    state.my_champion_id = Some(champ_id);
                    state.my_lane = Some(lane);
                }
            }

            info!(
                "Champ select updated: {}v{}, my champion: {:?}",
                state.my_team.len(),
                state.enemy_team.len(),
                state.my_champion_id
            );
        }
    }

    async fn handle_game_session(&self, event: &Value) {
        if let Some(data) = event.get("data") {
            let mut state = self.state.write().await;

            if let Some(game_data) = data.get("gameData") {
                if let Some(queue) = game_data.get("queue") {
                    state.summoner_id = queue
                        .get("summonerId")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                }
            }

            if let Some(stats) = data.get("gameStats") {
                let mut players = Vec::new();

                if let Some(participants) = stats.get("participants").and_then(|v| v.as_array()) {
                    for p in participants {
                        let champion_id =
                            p.get("championId").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        let summoner_name = p
                            .get("summonerName")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Unknown")
                            .to_string();
                        let team_id =
                            p.get("teamId").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        let kills =
                            p.get("kills").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        let deaths =
                            p.get("deaths").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        let assists =
                            p.get("assists").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        let cs =
                            p.get("creepScore").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        let gold =
                            p.get("gold").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        let level =
                            p.get("level").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                        let items = vec![
                            p.get("item0").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                            p.get("item1").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                            p.get("item2").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                            p.get("item3").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                            p.get("item4").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                            p.get("item5").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                            p.get("item6").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                        ];
                        let summoner_spells = vec![
                            p.get("spell1Id").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                            p.get("spell2Id").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                        ];

                        players.push(PlayerStats {
                            champion_id,
                            summoner_name,
                            team_id,
                            kills,
                            deaths,
                            assists,
                            cs,
                            gold,
                            level,
                            items,
                            summoner_spells,
                            summoner_spell_cooldowns: HashMap::new(),
                            ultimate_cooldown: 0.0,
                            hp: 0.0,
                            hp_max: 0.0,
                        });
                    }
                }

                let game_time = stats
                    .get("gameTime")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                let my_team_players: Vec<PlayerStats> =
                    players.iter().take(5).cloned().collect();
                let enemy_team_players: Vec<PlayerStats> =
                    players.iter().skip(5).take(5).cloned().collect();
                let active_name = state.summoner_name.clone().unwrap_or_default();

                let live_game = LiveGameState {
                    game_time,
                    my_team: TeamStats {
                        total_kills: my_team_players.iter().map(|p| p.kills).sum(),
                        total_gold: my_team_players.iter().map(|p| p.gold).sum(),
                        total_towers: stats
                            .get("teamOneTowers")
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0) as i32,
                        dragons: vec![],
                        barons: stats
                            .get("teamOneBarons")
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0) as i32,
                        elders: 0,
                        inhibitors: stats
                            .get("teamOneInhibitors")
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0) as i32,
                        rift_heralds: 0,
                        players: my_team_players,
                    },
                    enemy_team: TeamStats {
                        total_kills: enemy_team_players.iter().map(|p| p.kills).sum(),
                        total_gold: enemy_team_players.iter().map(|p| p.gold).sum(),
                        total_towers: stats
                            .get("teamTwoTowers")
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0) as i32,
                        dragons: vec![],
                        barons: stats
                            .get("teamTwoBarons")
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0) as i32,
                        elders: 0,
                        inhibitors: stats
                            .get("teamTwoInhibitors")
                            .and_then(|v| v.as_i64())
                            .unwrap_or(0) as i32,
                        rift_heralds: 0,
                        players: enemy_team_players,
                    },
                    active_player_name: active_name,
                    active_objectives: vec![],
                    next_dragon_type: None,
                };

                let role = state
                    .my_lane
                    .as_ref()
                    .map(|lane| PlayerRole::from_lane(lane))
                    .unwrap_or(PlayerRole::Unknown);
                let analysis = self.game_analyzer.analyze(&live_game, role);
                state.game_analysis = Some(analysis);
                state.live_game = Some(live_game);
            }
        }
    }

    async fn handle_ready_check(&self, event: &Value) {
        if let Some(data) = event.get("data") {
            let state = event.get("state").and_then(|v| v.as_str());
            info!("Ready check state: {:?}", state);
        }
    }

    async fn handle_window_event(&self, event: &Value) {
        if OverlayManager::is_loading_screen(event) {
            self.overlay_manager.set_phase(OverlayPhase::Loading).await;
            let mut state = self.state.write().await;
            state.overlay_phase = "Loading".to_string();
        }
    }

    async fn handle_live_game_event(&self, _event: &Value) {
        debug!("Live game event received");
    }

    pub async fn update_build_recommendation(&self, recommendation: BuildRecommendation) {
        let mut state = self.state.write().await;
        state.build_recommendation = Some(recommendation);
    }

    pub async fn update_draft_advice(&self, analysis: DraftAnalysis) {
        {
            let mut state = self.state.write().await;
            state.draft_analysis = Some(analysis);
        }
        self.emit_state().await;
    }

    pub async fn update_post_game(&self, result: MatchResult, summary: PerformanceSummary) {
        let mut state = self.state.write().await;
        state.last_match_result = Some(result);
        state.performance_summary = Some(summary);
    }

    pub async fn emit_state(&self) {
        let state = self.state.read().await.clone();
        debug!(
            "Emitting game-state: phase={}, insights={}, status={}",
            state.overlay_phase,
            state.llm_insights.len(),
            state.connection_status
        );
        if let Err(e) = self.app_handle.emit("game-state", &state) {
            error!("Failed to emit game-state: {}", e);
        }
    }

    pub async fn set_state(&self, new_state: GameState) {
        *self.state.write().await = new_state;
    }

    pub async fn get_state(&self) -> GameState {
        self.state.read().await.clone()
    }

    pub fn get_build_engine(&self) -> &crate::build_engine::BuildEngine {
        &self.build_engine
    }

    pub fn get_game_analyzer(&self) -> &crate::game_analyzer::GameAnalyzer {
        &self.game_analyzer
    }

    /// Add an LLM insight to state, expiring old ones
    pub async fn add_insight(&self, insight: LlmInsight) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let mut state = self.state.write().await;

        // Remove expired insights
        state
            .llm_insights
            .retain(|i| i.created_at_wall + i.ttl_secs > now);

        // Cap at 5 visible insights
        if state.llm_insights.len() >= 5 {
            state.llm_insights.remove(0);
        }

        info!(
            "💡 LLM insight [{}]: {}",
            insight.event_type, insight.title
        );
        state.llm_insights.push(insight);
    }

    /// Process a detected game event through the LLM and add the insight to state.
    /// This runs in a spawned task — never blocks the main loop.
    pub async fn process_game_event(&self, event: GameEvent) {
        let insight_opt: Option<LlmInsight> = match event {
            GameEvent::EnemyItemBought {
                summoner_name,
                champion_id,
                item_name,
                game_time,
                my_gold,
                my_champion_id,
                my_items,
                enemy_items,
            } => {
                info!(
                    "🛒 Item event: {} bought {} at {:.0}s",
                    summoner_name, item_name, game_time
                );
                match self
                    .llm_client
                    .insight_enemy_item(
                        &summoner_name,
                        champion_id,
                        &item_name,
                        my_champion_id,
                        my_gold,
                        game_time,
                    )
                    .await
                {
                    Ok(msg) => Some(make_insight(
                        "item_bought",
                        &format!("{} — {}", summoner_name, item_name),
                        &msg,
                        "warning",
                        "🛒",
                        game_time,
                        14,
                    )),
                    Err(e) => {
                        warn!("LLM item insight error: {}", e);
                        None
                    }
                }
            }

            GameEvent::CannonWaveArriving {
                game_time,
                wave_state,
                my_gold,
                my_champion_id,
                enemy_champion_id,
            } => {
                info!("🌊 Cannon wave event at {:.0}s", game_time);
                match self
                    .llm_client
                    .insight_cannon_wave(
                        my_champion_id,
                        enemy_champion_id,
                        &wave_state,
                        my_gold,
                        game_time,
                    )
                    .await
                {
                    Ok(msg) => Some(make_insight(
                        "cannon_wave",
                        "Cannon Wave",
                        &msg,
                        "info",
                        "🌊",
                        game_time,
                        8,
                    )),
                    Err(e) => {
                        warn!("LLM cannon wave error: {}", e);
                        None
                    }
                }
            }

            GameEvent::EnemyFlashUsed {
                summoner_name,
                champion_id,
                game_time,
                my_champion_id,
                nearby_objective,
            } => {
                info!(
                    "⚡ Flash used: {} at {:.0}s",
                    summoner_name, game_time
                );
                match self
                    .llm_client
                    .insight_flash_used(
                        &summoner_name,
                        champion_id,
                        my_champion_id,
                        game_time,
                        nearby_objective.as_deref(),
                    )
                    .await
                {
                    Ok(msg) => Some(make_insight(
                        "flash_used",
                        &format!("{} used Flash!", summoner_name),
                        &msg,
                        "danger",
                        "⚡",
                        game_time,
                        16,
                    )),
                    Err(e) => {
                        warn!("LLM flash insight error: {}", e);
                        None
                    }
                }
            }

            GameEvent::PlayerLeveledUp {
                my_champion_id,
                new_level,
                enemy_champion_id,
                enemy_level,
                my_hp_pct,
                enemy_hp_pct,
                game_time,
            } => {
                info!("⬆️  Level up: {} at {:.0}s", new_level, game_time);
                let urgency = if new_level == 6 || new_level == 11 {
                    "danger"
                } else {
                    "warning"
                };
                match self
                    .llm_client
                    .insight_level_up(
                        my_champion_id,
                        new_level,
                        enemy_champion_id,
                        enemy_level,
                        my_hp_pct,
                        enemy_hp_pct,
                        game_time,
                    )
                    .await
                {
                    Ok(msg) => Some(make_insight(
                        "level_up",
                        &format!("Level {} Power Spike", new_level),
                        &msg,
                        urgency,
                        "⬆️",
                        game_time,
                        12,
                    )),
                    Err(e) => {
                        warn!("LLM level up error: {}", e);
                        None
                    }
                }
            }

            GameEvent::ObjectiveApproaching {
                objective,
                time_until_spawn,
                my_champion_id,
                team_gold_diff,
                game_time,
            } => {
                info!("🎯 Objective: {} in {:.0}s", objective, time_until_spawn);
                let urgency = if time_until_spawn < 30.0 {
                    "critical"
                } else {
                    "warning"
                };
                match self
                    .llm_client
                    .insight_objective(
                        &objective,
                        time_until_spawn,
                        my_champion_id,
                        team_gold_diff,
                        game_time,
                    )
                    .await
                {
                    Ok(msg) => Some(make_insight(
                        "objective",
                        &format!("{} in {:.0}s", objective, time_until_spawn),
                        &msg,
                        urgency,
                        "🎯",
                        game_time,
                        20,
                    )),
                    Err(e) => {
                        warn!("LLM objective error: {}", e);
                        None
                    }
                }
            }

            GameEvent::PlayerBacked {
                my_champion_id,
                my_gold,
                my_items,
                enemy_champion_id,
                enemy_items,
                game_time,
            } => {
                info!("🏪 Shop event: {}g at {:.0}s", my_gold, game_time);
                match self
                    .llm_client
                    .insight_shop(
                        my_champion_id,
                        my_gold,
                        &my_items,
                        enemy_champion_id,
                        &enemy_items,
                        game_time,
                    )
                    .await
                {
                    Ok(msg) => Some(make_insight(
                        "shop",
                        "Shop Advice",
                        &msg,
                        "info",
                        "🏪",
                        game_time,
                        18,
                    )),
                    Err(e) => {
                        warn!("LLM shop error: {}", e);
                        None
                    }
                }
            }
        };

        if let Some(insight) = insight_opt {
            self.add_insight(insight).await;
            self.emit_state().await;
        }
    }

    /// Ingest real-time Live Client Data, run analysis, detect events.
    /// Returns detected game events for the caller to process with the LLM.
    pub async fn handle_live_client_data(&self, data: LiveGameData) -> Vec<GameEvent> {
        let converted = crate::live_client_converter::convert_live_client_data(data.clone());
        let game_time = converted.game_time;

        let (my_champion_id, enemy_champion_id, final_analysis) = {
            let mut state = self.state.write().await;
            state.live_game = Some(converted.clone());

            let role = state
                .my_lane
                .as_ref()
                .map(|lane| PlayerRole::from_lane(lane))
                .unwrap_or(PlayerRole::Unknown);

            let my_champion_id = state.my_champion_id.unwrap_or(0);
            let enemy_champion_id = state
                .enemy_team
                .iter()
                .find(|p| p.lane.to_lowercase() == "top")
                .map(|p| p.champion_id)
                .unwrap_or(0);

            let mut analysis = self.game_analyzer.analyze(&converted, role);

            // === HIGH-ELO AUGMENTATION ===

            // 1. Summoner spell tracking
            {
                let mut tracker = self.summoner_tracker.write().await;
                if tracker.spells.is_empty() {
                    for player in &converted.enemy_team.players {
                        if player.summoner_spells.len() >= 2 {
                            let s1 = player.summoner_spells[0];
                            let s2 = player.summoner_spells[1];
                            if s1 > 0 && s2 > 0 {
                                tracker.track_player(
                                    &player.summoner_name,
                                    player.champion_id,
                                    s1,
                                    s2,
                                    game_time,
                                );
                            }
                        }
                    }
                }
                analysis.enemy_flash_statuses = tracker.get_enemy_flash_status(game_time);
                analysis.enemy_tp_statuses = tracker.get_enemy_tp_status(game_time);
            }

            // 2. Objective setup
            {
                let mut obj_engine = self.objective_engine.write().await;
                let my_gold = converted.my_team.total_gold;
                let enemy_gold = converted.enemy_team.total_gold;
                analysis.objective_setup =
                    Some(obj_engine.analyze(game_time, my_gold, enemy_gold));
            }

            // 3. Matchup database
            if my_champion_id > 0 && enemy_champion_id > 0 {
                analysis.matchup_info =
                    self.matchup_db.get_matchup(my_champion_id, enemy_champion_id);
            }

            // 4. Item breakpoint detection
            {
                let mut bp_engine = self.item_breakpoint_engine.write().await;
                let enemy_items: Vec<(String, i32, Vec<i32>)> = converted
                    .enemy_team
                    .players
                    .iter()
                    .map(|p| {
                        (p.summoner_name.clone(), p.champion_id, p.items.clone())
                    })
                    .collect();
                analysis.item_breakpoints =
                    bp_engine.check_enemy_items(&enemy_items, game_time);
            }

            // 5. Recall advice
            if let Some(ref top) = analysis.top_lane_analysis {
                let wave_math = WaveMath::new(game_time);
                let wave_state_str = format!("{:?}", top.wave_state.state);
                analysis.recall_advice = Some(wave_math.recall_timing(&wave_state_str));
            }

            let final_analysis = analysis.clone();
            state.game_analysis = Some(analysis);

            (my_champion_id, enemy_champion_id, final_analysis)
        }; // Write lock released here

        // Detect events using the event detector (separate RwLock, no conflict)
        let events = {
            let mut detector = self.event_detector.write().await;
            detector.detect(&converted, &final_analysis, my_champion_id, enemy_champion_id)
        };

        self.emit_state().await;
        events
    }
}
