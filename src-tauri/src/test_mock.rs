/// Dev-only mock data injector.
/// Simulates a full game loop (champ select → loading → in-game → post-game)
/// so you can verify UI rendering without League running.
///
/// Enable by setting env var `NEXUS_MOCK=1` before running `cargo tauri dev`.

use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{sleep, Duration};
use tracing::info;

use crate::llm_client::make_insight;
use crate::state_manager::{GameState, TeamMember};
use crate::game_analyzer::{
    GameAnalysis, LiveGameState, TeamStats, PlayerStats,
    LaneAdvantage, AdvantageLevel, EnemyThreat, ThreatLevel,
    WardSuggestion, JungleTracking,
};
use crate::role_engine::{TopLaneAnalysis, WaveState, WaveType, TeleportStatus, DuelForecast, GankRisk, HeraldPriority, SplitPushAdvice, BackAdvice, AllInWindow};
use std::collections::HashMap;

pub async fn run_mock_loop(state_manager: Arc<crate::state_manager::StateManager>) {
    info!("🎭 MOCK MODE ENABLED — Injecting synthetic game data");

    loop {
        // Phase 1: Champ Select (8 seconds)
        inject_champ_select(&state_manager).await;
        sleep(Duration::from_secs(8)).await;

        // Phase 2: Loading (4 seconds)
        inject_loading(&state_manager).await;
        sleep(Duration::from_secs(4)).await;

        // Phase 3: In-Game (simulate 60 seconds of gameplay)
        for tick in 0..60u32 {
            inject_in_game(&state_manager, tick as f64).await;
            sleep(Duration::from_millis(800)).await;
        }

        // Phase 4: Post-Game (8 seconds)
        inject_post_game(&state_manager).await;
        sleep(Duration::from_secs(8)).await;

        // Back to launcher briefly
        inject_launcher(&state_manager).await;
        info!("🎭 Mock loop complete — restarting...");
        sleep(Duration::from_secs(3)).await;
    }
}

async fn inject_champ_select(sm: &Arc<crate::state_manager::StateManager>) {
    let mut state = sm.get_state().await;
    state.connection_status = "Connected".to_string();
    state.overlay_phase = "ChampSelect".to_string();
    state.game_phase = "ChampSelect".to_string();
    state.champ_select_timer = 25.0;
    state.my_champion_id = Some(122); // Darius
    state.my_lane = Some("top".to_string());

    state.my_team = vec![
        mock_team_member("You", 122, "top", 100, 0, true),
        mock_team_member("JungleBro", 64, "jungle", 100, 1, false), // Lee Sin hover
        mock_team_member("MidLaneKing", 238, "mid", 100, 2, true), // Zed locked
        mock_team_member("ADCMain", 51, "bottom", 100, 3, false),  // Caitlyn hover
        mock_team_member("SupportLife", 267, "support", 100, 4, true), // Nami locked
    ];
    state.enemy_team = vec![
        mock_team_member("EnemyTop", 114, "top", 200, 5, true), // Fiora locked
        mock_team_member("EnemyJungle", 120, "jungle", 200, 6, false), // Hecarim hover
        mock_team_member("EnemyMid", 157, "mid", 200, 7, true), // Yasuo locked
        mock_team_member("EnemyADC", 145, "bottom", 200, 8, false), // Kai'Sa hover
        mock_team_member("EnemySupport", 16, "support", 200, 9, true), // Soraka locked
    ];

    state.build_recommendation = Some(crate::build_engine::BuildRecommendation {
        champion_id: 122,
        lane: "top".to_string(),
        starting_items: vec![
            mock_item(1055, "Doran's Blade", 1, "Starter"),
            mock_item(2003, "Health Potion", 2, "Sustain"),
        ],
        core_items: vec![
            mock_item(3071, "Black Cleaver", 1, "Core"),
            mock_item(3053, "Sterak's Gage", 2, "Survivability"),
            mock_item(3748, "Titanic Hydra", 3, "Wave clear"),
        ],
        situational_items: vec![
            mock_item(3075, "Thornmail", 4, "vs AA"),
            mock_item(4401, "Force of Nature", 5, "vs AP"),
            mock_item(3068, "Sunfire", 6, "Tank"),
        ],
        boots: vec![mock_item(3111, "Mercury's Treads", 1, "Tenacity")],
        runes: crate::build_engine::RecommendedRunes {
            primary_path: 8000,
            secondary_path: 8200,
            keystones: vec![8010],
            primary_slots: vec![9111, 8021, 8299],
            secondary_slots: vec![8446, 8473],
            stat_shards: vec![5005, 5008, 5002],
        },
        summoner_spells: vec![4, 12],
        skill_order: vec!["Q".to_string(), "W".to_string(), "E".to_string(), "Q".to_string(), "Q".to_string()],
        reasoning: "Standard Darius build with Conqueror. Black Cleaver first for armor shred vs Fiora.".to_string(),
        win_rate: 52.3,
        pick_rate: 8.1,
        sample_size: 12400,
        patch: "14.10".to_string(),
    });

    force_emit(sm, state).await;
}

async fn inject_loading(sm: &Arc<crate::state_manager::StateManager>) {
    let mut state = sm.get_state().await;
    state.overlay_phase = "Loading".to_string();
    state.game_phase = "GameStart".to_string();
    force_emit(sm, state).await;
}

async fn inject_in_game(sm: &Arc<crate::state_manager::StateManager>, tick: f64) {
    let mut state = sm.get_state().await;
    state.overlay_phase = "InGame".to_string();
    state.game_phase = "InProgress".to_string();

    let game_time = tick * 10.0; // 10s per tick = 300s total
    let my_hp = 1800.0 - (tick * 20.0).max(0.0).min(1600.0); // Take damage over time
    let my_hp_max = 2000.0 + tick * 5.0;

    let live_game = LiveGameState {
        game_time,
        my_team: TeamStats {
            total_kills: (tick * 0.3) as i32,
            total_gold: (45000 + tick as i32 * 200),
            total_towers: (tick * 0.1) as i32,
            dragons: vec!["Infernal".to_string()],
            barons: 0,
            elders: 0,
            inhibitors: 0,
            rift_heralds: (tick * 0.05) as i32,
            players: vec![
                mock_player_stats("You", 122, 100, my_hp, my_hp_max, tick),
                mock_player_stats("JungleBro", 64, 100, 1600.0, 1800.0, tick),
                mock_player_stats("MidLaneKing", 238, 100, 1400.0, 1600.0, tick),
                mock_player_stats("ADCMain", 51, 100, 1200.0, 1500.0, tick),
                mock_player_stats("SupportLife", 267, 100, 1000.0, 1300.0, tick),
            ],
        },
        enemy_team: TeamStats {
            total_kills: (tick * 0.2) as i32,
            total_gold: (42000 + tick as i32 * 180),
            total_towers: (tick * 0.05) as i32,
            dragons: vec![],
            barons: 0,
            elders: 0,
            inhibitors: 0,
            rift_heralds: 0,
            players: vec![
                mock_player_stats("EnemyTop", 114, 200, 900.0, 1900.0, tick), // Low HP = all-in opportunity!
                mock_player_stats("EnemyJungle", 120, 200, 1700.0, 1800.0, tick),
                mock_player_stats("EnemyMid", 157, 200, 1100.0, 1600.0, tick),
                mock_player_stats("EnemyADC", 145, 200, 800.0, 1500.0, tick),
                mock_player_stats("EnemySupport", 16, 200, 600.0, 1300.0, tick),
            ],
        },
        active_player_name: "You".to_string(),
        active_objectives: vec![],
        next_dragon_type: Some("Mountain".to_string()),
    };

    // Build analysis with top lane data
    let mut lane_advantages = HashMap::new();
    lane_advantages.insert("top".to_string(), LaneAdvantage {
        lane: "top".to_string(),
        my_champion: 122,
        enemy_champion: 114,
        gold_diff: (tick * 15.0) as i32,
        cs_diff: (tick * 2.0) as i32,
        kill_advantage: (tick * 0.1) as i32,
        is_winning: tick > 5.0,
        advantage_level: if tick > 10.0 { AdvantageLevel::Advantage } else { AdvantageLevel::Even },
    });

    let top_analysis = TopLaneAnalysis {
        wave_state: WaveState {
            state: if tick < 10.0 { WaveType::Freeze } else if tick < 20.0 { WaveType::SlowPush } else { WaveType::Crash },
            description: "Wave building towards enemy".to_string(),
            cs_advantage_needed: 3,
            timer_to_crash: if tick < 20.0 { Some(30.0 - tick) } else { None },
        },
        wave_advice: if tick < 10.0 { "Hold freeze — 3+ caster advantage".to_string() } else { "Push and crash for back".to_string() },
        tp_status: TeleportStatus {
            available: tick > 15.0,
            cooldown_remaining: if tick > 15.0 { 0.0 } else { 300.0 - tick * 10.0 },
            should_use: tick > 25.0,
            target_lane: Some("bot".to_string()),
            reasoning: "Use for dragon fight".to_string(),
        },
        tp_advice: "Hold TP for objective".to_string(),
        duel_forecast: DuelForecast {
            win_chance: 0.45 + (tick * 0.015).min(0.5),
            my_power: 100.0 + tick * 3.0,
            enemy_power: 95.0 + tick * 2.0,
            advantage_source: if tick > 15.0 { "Level + item lead".to_string() } else { "Even matchup".to_string() },
            should_fight: tick > 15.0,
            enemy_champion_id: 114,
        },
        gank_risk: GankRisk {
            level: if tick < 5.0 { crate::role_engine::GankRiskLevel::Safe } else if tick < 15.0 { crate::role_engine::GankRiskLevel::Caution } else { crate::role_engine::GankRiskLevel::Danger },
            probability: if tick < 5.0 { 0.1 } else if tick < 15.0 { 0.4 } else { 0.75 },
            enemy_jungler_near: tick > 10.0,
            scuttle_control: "Contested".to_string(),
            advice: if tick > 15.0 { "Ward river — jungler top side".to_string() } else { "Free farming".to_string() },
        },
        herald_priority: HeraldPriority {
            spawning_soon: tick > 10.0 && tick < 20.0,
            time_until_spawn: if tick < 20.0 { 200.0 - tick * 10.0 } else { 0.0 },
            should_contest: tick > 12.0,
            prep_needed: tick > 10.0,
            reasoning: "Herald is YOUR objective".to_string(),
        },
        split_push: SplitPushAdvice {
            should_split: false,
            lane: "top".to_string(),
            can_1v1: tick > 15.0,
            can_1v2: false,
            group_instead_reason: Some("Too early to split".to_string()),
            inhibitors_available: vec![],
        },
        power_spike_alert: if tick == 6.0 { Some("Level 6 power spike!".to_string()) } else if tick == 11.0 { Some("Level 11 power spike!".to_string()) } else { None },
        back_advice: BackAdvice {
            should_back: tick > 8.0 && (tick as i32 % 7 == 0),
            gold_to_item: 1100 - ((tick * 50.0) as i32 % 1100),
            wave_position_ok: tick > 5.0,
            danger_if_back: tick > 20.0,
            reasoning: if tick > 8.0 && (tick as i32 % 7 == 0) { "Crash wave then back".to_string() } else { "Stay for CS".to_string() },
        },
        all_in_window: AllInWindow {
            active: tick > 6.0 && tick < 8.0 || tick > 15.0 && tick < 18.0,
            reason: if tick > 15.0 { "Enemy low HP + ult up".to_string() } else { "Level 6 spike".to_string() },
            expires_in: 15.0,
        },
        proxy_safe: tick > 20.0,
    };

    let analysis = GameAnalysis {
        win_probability: 50.0 + tick * 1.2,
        my_team_power_spike: if tick > 15.0 { "Level 11".to_string() } else { "Level 6".to_string() },
        enemy_team_power_spike: "Level 6".to_string(),
        next_objective_priority: if tick < 15.0 { "Herald".to_string() } else { "Dragon".to_string() },
        lane_advantages,
        key_threats: vec![
            EnemyThreat { champion_id: 157, threat_level: ThreatLevel::High, reason: "Fed Yasuo — 3 kills".to_string(), shutdown_gold: 450 },
        ],
        recommendations: vec![
            "Push wave before Herald spawn".to_string(),
            "Ward river bush".to_string(),
            "Respect enemy jungle proximity".to_string(),
        ],
        ward_suggestions: vec![
            WardSuggestion { x: 0.25, y: 0.35, priority: 1, reason: "River control".to_string(), timer: 90.0 },
            WardSuggestion { x: 0.75, y: 0.25, priority: 2, reason: "Enemy jungle entry".to_string(), timer: 90.0 },
        ],
        jungle_tracking: JungleTracking {
            enemy_jungler_id: 120,
            last_seen_x: 3000.0,
            last_seen_y: 8000.0,
            last_seen_time: game_time - 15.0,
            predicted_position: Some((3500.0, 8500.0)),
            predicted_camp: Some("Blue Buff".to_string()),
            gank_risk_lanes: if tick > 10.0 { vec!["top".to_string()] } else { vec![] },
            invade_opportunity: false,
        },
        role: "Top".to_string(),
        top_lane_analysis: Some(top_analysis),
        enemy_flash_statuses: vec![
            crate::summoner_tracker::FlashStatus { champion_id: 114, summoner_name: "EnemyTop".to_string(), available: tick < 5.0 || tick > 20.0, cooldown_remaining: if tick < 5.0 || tick > 20.0 { 0.0 } else { 300.0 - (tick - 5.0) * 20.0 }, total_cooldown: 300.0 },
            crate::summoner_tracker::FlashStatus { champion_id: 120, summoner_name: "EnemyJungle".to_string(), available: true, cooldown_remaining: 0.0, total_cooldown: 300.0 },
        ],
        enemy_tp_statuses: vec![
            crate::summoner_tracker::TPStatus { champion_id: 114, summoner_name: "EnemyTop".to_string(), available: tick < 8.0, cooldown_remaining: if tick < 8.0 { 0.0 } else { 360.0 - (tick - 8.0) * 15.0 }, total_cooldown: 360.0 },
        ],
        objective_setup: Some(crate::objective_setup::ObjectiveSetup {
            next_major_objective: crate::objective_setup::MajorObjective::RiftHerald,
            time_until_spawn: if tick < 20.0 { 200.0 - tick * 10.0 } else { 0.0 },
            setup_should_start: tick > 10.0,
            move_now: tick > 16.0 && tick < 20.0,
            ward_calls: vec![
                crate::objective_setup::WardCall { location: "Top river entrance".to_string(), timing: 780.0, ward_type: crate::objective_setup::WardType::ControlWard, reason: "Herald setup".to_string(), urgency: 1 },
            ],
            priority_rank: if tick > 16.0 { 1 } else { 2 },
            reasoning: "Herald is YOUR objective".to_string(),
            team_action: if tick > 16.0 { "MOVE TO TOP RIVER NOW".to_string() } else { "Push wave, prep to rotate".to_string() },
        }),
        matchup_info: Some(crate::matchup_database::MatchupInfo {
            my_champion: 122,
            enemy_champion: 114,
            difficulty: crate::matchup_database::MatchupDifficulty::Even,
            early_game: "Respect her parry. Trade after she uses it.".to_string(),
            mid_game: "Black Cleaver spike lets you win extended trades.".to_string(),
            late_game: "She outscales — force team fights.".to_string(),
            key_abilities: vec!["Riposte".to_string(), "Grand Challenge".to_string()],
            all_in_levels: vec![6, 11],
            respect_levels: vec![6, 11],
            item_breakpoints: vec![],
            rune_advice: "Conqueror for extended trades".to_string(),
            summoner_spells: "Flash + Ghost".to_string(),
            wave_strategy: "Freeze when ahead, crash when behind".to_string(),
            proxy_safe: false,
            freeze_ok: true,
            level_1_cheese: false,
        }),
        item_breakpoints: if tick == 12.0 { vec![
            crate::item_breakpoints::ItemBreakpointAlert { summoner_name: "EnemyTop".to_string(), champion_id: 114, item_name: "Ravenous Hydra".to_string(), item_id: 3074, completed_at: game_time, threat_level: crate::item_breakpoints::ThreatLevel::High, advice: "She now has massive waveclear and sustain — don't trade into minion waves.".to_string() },
        ]} else { vec![] },
        recall_advice: Some(crate::objective_setup::RecallAdvice {
            should_recall: tick > 8.0 && (tick as i32 % 7 == 0),
            reason: if tick > 8.0 && (tick as i32 % 7 == 0) { "Perfect back timing — cannon wave arrives in 12s".to_string() } else { "Farm another wave".to_string() },
            return_to_lane_by: game_time + 20.0,
        }),
    };

    state.live_game = Some(live_game);
    state.game_analysis = Some(analysis);

    // Inject mock LLM insights at specific ticks so flash cards are testable in mock mode
    let now_wall = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    // Expire old mock insights
    state.llm_insights.retain(|i| i.created_at_wall + i.ttl_secs > now_wall);

    // Tick 4 (~40s): Enemy item alert
    if tick == 4.0 {
        state.llm_insights.push(make_insight(
            "item_bought",
            "EnemyTop — Ironspike Whip",
            "Fiora completed Ironspike Whip — she now has burst damage in trades. Avoid extended fights until you complete Black Cleaver.",
            "warning",
            "🛒",
            game_time,
            14,
        ));
    }

    // Tick 10 (~100s): Cannon wave
    if tick == 10.0 {
        state.llm_insights.push(make_insight(
            "cannon_wave",
            "Cannon Wave Now",
            "Hard crash this cannon wave into their tower — you're slow-pushing and have level advantage. Back immediately after for Sheen component.",
            "info",
            "🌊",
            game_time,
            8,
        ));
    }

    // Tick 15 (~150s): Enemy Flash burned
    if tick == 15.0 {
        state.llm_insights.push(make_insight(
            "flash_used",
            "EnemyTop used Flash!",
            "Fiora burned Flash — she has no escape for 5 minutes. Force an all-in now while you have level 6 spike and she can't dodge your Apprehend.",
            "danger",
            "⚡",
            game_time,
            16,
        ));
    }

    // Tick 20 (~200s): Level 6 spike
    if tick == 20.0 {
        state.llm_insights.push(make_insight(
            "level_up",
            "Level 6 Power Spike",
            "You have Noxian Guillotine now — Fiora is at 47% HP with no Flash. Walk up and all-in immediately, you should win this trade decisively.",
            "danger",
            "⬆️",
            game_time,
            12,
        ));
    }

    // Tick 28 (~280s): Herald setup
    if tick == 28.0 {
        state.llm_insights.push(make_insight(
            "objective",
            "Rift Herald in 60s",
            "You're ahead 800g and enemy jungler was spotted bot side. Shove the wave, ward top river, and contest Herald — this is your game-winning play.",
            "critical",
            "🎯",
            game_time,
            20,
        ));
    }

    // Tick 38 (~380s): Shop advice
    if tick == 38.0 {
        state.llm_insights.push(make_insight(
            "shop",
            "Shop Advice",
            "With 2400g, rush Phage into Trinity Force — you're ahead and this item spike lets you 1v1 Fiora through her Grand Challenge. Skip boots for now.",
            "info",
            "🏪",
            game_time,
            18,
        ));
    }

    force_emit(sm, state).await;
}

async fn inject_post_game(sm: &Arc<crate::state_manager::StateManager>) {
    let mut state = sm.get_state().await;
    state.overlay_phase = "PostGame".to_string();
    state.game_phase = "EndOfGame".to_string();
    state.last_match_result = Some(crate::state_manager::MatchResult {
        match_id: "mock_123".to_string(),
        win: true,
        champion_id: 122,
        kills: 8,
        deaths: 2,
        assists: 5,
        cs: 198,
        gold: 14200,
        damage: 28500,
        grade: "S".to_string(),
        lp_change: 22,
    });
    state.performance_summary = Some(crate::state_manager::PerformanceSummary {
        recent_wr: 58.5,
        total_games: 47,
        avg_kda: "4.2 / 3.1 / 6.8".to_string(),
        tilt_status: "Stable".to_string(),
        best_champion: "Darius".to_string(),
        improvement_areas: vec!["CS at 10 min".to_string(), "Ward placement".to_string()],
    });
    force_emit(sm, state).await;
}

async fn inject_launcher(sm: &Arc<crate::state_manager::StateManager>) {
    let mut state = sm.get_state().await;
    state.overlay_phase = "None".to_string();
    state.game_phase = "None".to_string();
    state.live_game = None;
    state.game_analysis = None;
    state.last_match_result = None;
    force_emit(sm, state).await;
}

async fn force_emit(sm: &Arc<crate::state_manager::StateManager>, state: GameState) {
    sm.set_state(state).await;
    sm.emit_state().await;
}

fn mock_team_member(name: &str, champion_id: i32, lane: &str, team_id: i32, cell_id: i64, is_locked_in: bool) -> TeamMember {
    TeamMember {
        summoner_id: name.to_string(),
        summoner_name: name.to_string(),
        champion_name: crate::champion_data::get_champion_name(champion_id).to_string(),
        champion_id,
        lane: lane.to_string(),
        team_id,
        spell1_id: 4,
        spell2_id: if lane == "top" { 12 } else { 7 },
        rank: Some("Diamond IV".to_string()),
        win_rate: Some(0.52),
        cell_id,
        is_locked_in,
    }
}

fn mock_player_stats(name: &str, champion_id: i32, team_id: i32, hp: f64, hp_max: f64, tick: f64) -> PlayerStats {
    PlayerStats {
        champion_id,
        summoner_name: name.to_string(),
        team_id,
        kills: (tick * 0.15) as i32,
        deaths: (tick * 0.05) as i32,
        assists: (tick * 0.1) as i32,
        cs: (tick * 7.0) as i32,
        gold: (4500 + tick as i32 * 150),
        level: (1 + (tick * 0.15) as i32).min(18),
        items: vec![1054, 3071, 2003],
        summoner_spells: vec![4, 12],
        summoner_spell_cooldowns: HashMap::new(),
        ultimate_cooldown: 0.0,
        hp,
        hp_max,
    }
}

fn mock_item(id: i32, name: &str, priority: i32, reason: &str) -> crate::build_engine::RecommendedItem {
    crate::build_engine::RecommendedItem {
        item_id: id,
        name: name.to_string(),
        icon_url: format!("https://ddragon.leagueoflegends.com/cdn/14.10.1/img/item/{}.png", id),
        priority,
        reason: reason.to_string(),
    }
}
