use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, info};

/// Role-based game analysis engine.
/// Currently specialized for Top Lane. Expandable to Jungle/Mid/ADC/Support.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum PlayerRole {
    Top,
    Jungle,
    Mid,
    Adc,
    Support,
    Unknown,
}

impl PlayerRole {
    pub fn from_lane(lane: &str) -> Self {
        match lane.to_lowercase().as_str() {
            "top" => PlayerRole::Top,
            "jungle" | "jgl" => PlayerRole::Jungle,
            "mid" | "middle" => PlayerRole::Mid,
            "adc" | "bottom" | "bot" => PlayerRole::Adc,
            "support" | "supp" | "utility" => PlayerRole::Support,
            _ => PlayerRole::Unknown,
        }
    }

    pub fn from_assigned_position(pos: &str) -> Self {
        Self::from_lane(pos)
    }
}

// ===================== REAL-TIME CONTEXT =====================

/// Optional real-time data from Live Client API for accurate analysis.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct RealTimeContext {
    pub my_hp: f64,
    pub my_hp_max: f64,
    pub my_mana: f64,
    pub my_mana_max: f64,
    pub enemy_top_hp: Option<f64>,
    pub enemy_top_hp_max: Option<f64>,
    pub my_ult_available: bool,
    pub enemy_ult_available: bool,
    pub my_abilities: Vec<AbilityCooldown>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AbilityCooldown {
    pub name: String,
    pub available: bool,
    pub cooldown_remaining: f64,
}

// ===================== TOP LANE ENGINE =====================

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TopLaneAnalysis {
    pub wave_state: WaveState,
    pub wave_advice: String,
    pub tp_status: TeleportStatus,
    pub tp_advice: String,
    pub duel_forecast: DuelForecast,
    pub gank_risk: GankRisk,
    pub herald_priority: HeraldPriority,
    pub split_push: SplitPushAdvice,
    pub power_spike_alert: Option<String>,
    pub back_advice: BackAdvice,
    pub all_in_window: AllInWindow,
    pub proxy_safe: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WaveState {
    pub state: WaveType,
    pub description: String,
    pub cs_advantage_needed: i32,
    pub timer_to_crash: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum WaveType {
    Freeze,
    SlowPush,
    FastPush,
    Crash,
    Reset,
    DiveSetup,
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TeleportStatus {
    pub available: bool,
    pub cooldown_remaining: f64,
    pub should_use: bool,
    pub target_lane: Option<String>,
    pub reasoning: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DuelForecast {
    pub win_chance: f64, // 0.0 to 1.0
    pub my_power: f64,
    pub enemy_power: f64,
    pub advantage_source: String,
    pub should_fight: bool,
    pub enemy_champion_id: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GankRisk {
    pub level: GankRiskLevel,
    pub probability: f64,
    pub enemy_jungler_near: bool,
    pub scuttle_control: String,
    pub advice: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum GankRiskLevel {
    Safe,
    Caution,
    Danger,
    DeathTrap,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HeraldPriority {
    pub spawning_soon: bool,
    pub time_until_spawn: f64,
    pub should_contest: bool,
    pub prep_needed: bool,
    pub reasoning: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SplitPushAdvice {
    pub should_split: bool,
    pub lane: String,
    pub can_1v1: bool,
    pub can_1v2: bool,
    pub group_instead_reason: Option<String>,
    pub inhibitors_available: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackAdvice {
    pub should_back: bool,
    pub gold_to_item: i32,
    pub wave_position_ok: bool,
    pub danger_if_back: bool,
    pub reasoning: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AllInWindow {
    pub active: bool,
    pub reason: String,
    pub expires_in: f64,
}

pub struct RoleEngine {
    pub role: PlayerRole,
    top_cache: HashMap<String, f64>, // timing cache for top lane
}

impl RoleEngine {
    pub fn new(role: PlayerRole) -> Self {
        Self {
            role,
            top_cache: HashMap::new(),
        }
    }

    pub fn analyze_top_lane(
        &mut self,
        game_time: f64,
        my_player: &crate::game_analyzer::PlayerStats,
        enemy_top: &crate::game_analyzer::PlayerStats,
        my_team: &crate::game_analyzer::TeamStats,
        enemy_team: &crate::game_analyzer::TeamStats,
        jungle_tracking: &crate::game_analyzer::JungleTracking,
        my_champion_id: i32,
        rt: Option<&RealTimeContext>,
    ) -> TopLaneAnalysis {
        let wave = self.analyze_wave(game_time, my_player, enemy_top);
        let tp = self.analyze_teleport(game_time, my_player, my_team, enemy_team);
        let duel = self.duel_forecast(my_player, enemy_top, my_champion_id, enemy_top.champion_id, rt);
        let gank = self.gank_risk(game_time, my_player, enemy_top, jungle_tracking);
        let herald = self.herald_priority(game_time, my_team, enemy_team);
        let split = self.split_push_analysis(game_time, my_player, enemy_top, my_team, enemy_team);
        let back = self.back_advice(game_time, my_player, &wave);
        let all_in = self.all_in_window(game_time, my_player, enemy_top, my_champion_id, rt);
        let proxy = self.proxy_safety(game_time, my_player, enemy_top, jungle_tracking);

        TopLaneAnalysis {
            wave_state: wave.clone(),
            wave_advice: self.wave_action_text(&wave),
            tp_status: tp.clone(),
            tp_advice: tp.reasoning.clone(),
            duel_forecast: duel,
            gank_risk: gank,
            herald_priority: herald,
            split_push: split,
            power_spike_alert: self.check_power_spike(game_time, my_champion_id, my_player.level),
            back_advice: back,
            all_in_window: all_in,
            proxy_safe: proxy,
        }
    }

    fn analyze_wave(
        &self,
        game_time: f64,
        my: &crate::game_analyzer::PlayerStats,
        enemy: &crate::game_analyzer::PlayerStats,
    ) -> WaveState {
        let cs_diff = my.cs - enemy.cs;
        let level_diff = my.level - enemy.level;

        // Heuristic: if we're significantly ahead in CS and levels, assume freeze
        // If behind, assume we need to crash to back
        // Early game waves reset naturally
        if game_time < 120.0 {
            return WaveState {
                state: WaveType::Reset,
                description: "First waves meeting".to_string(),
                cs_advantage_needed: 3,
                timer_to_crash: None,
            };
        }

        if my.level >= 6 && enemy.level < 6 && game_time < 420.0 {
            return WaveState {
                state: WaveType::SlowPush,
                description: "Level 6 advantage - build slow push for dive".to_string(),
                cs_advantage_needed: 4,
                timer_to_crash: Some(25.0),
            };
        }

        if cs_diff >= 10 && level_diff >= 1 {
            return WaveState {
                state: WaveType::Freeze,
                description: "You're ahead - freeze outside your tower".to_string(),
                cs_advantage_needed: 0,
                timer_to_crash: None,
            };
        }

        if cs_diff <= -8 || level_diff <= -1 {
            return WaveState {
                state: WaveType::Crash,
                description: "Behind - crash wave to tower and reset".to_string(),
                cs_advantage_needed: 0,
                timer_to_crash: Some(15.0),
            };
        }

        if cs_diff >= 4 {
            return WaveState {
                state: WaveType::SlowPush,
                description: "Building slow push - 3+ minion advantage".to_string(),
                cs_advantage_needed: 3,
                timer_to_crash: Some(30.0),
            };
        }

        WaveState {
            state: WaveType::Reset,
            description: "Even wave - trade or reset".to_string(),
            cs_advantage_needed: 3,
            timer_to_crash: None,
        }
    }

    fn wave_action_text(&self, wave: &WaveState) -> String {
        match wave.state {
            WaveType::Freeze => "FREEZE: Deny CS outside tower".to_string(),
            WaveType::SlowPush => "SLOW PUSH: Build wave, crash in 20-30s".to_string(),
            WaveType::FastPush => "FAST PUSH: Clear and roam".to_string(),
            WaveType::Crash => "CRASH: Shove to tower and back".to_string(),
            WaveType::Reset => "RESET: Match enemy clear".to_string(),
            WaveType::DiveSetup => "DIVE SETUP: 2+ waves stacked".to_string(),
            WaveType::Unknown => "Watch wave".to_string(),
        }
    }

    fn analyze_teleport(
        &self,
        game_time: f64,
        my: &crate::game_analyzer::PlayerStats,
        my_team: &crate::game_analyzer::TeamStats,
        enemy_team: &crate::game_analyzer::TeamStats,
    ) -> TeleportStatus {
        // Check if TP is available from summoner spells
        let has_tp = my.summoner_spells.contains(&12);
        if !has_tp {
            return TeleportStatus {
                available: false,
                cooldown_remaining: 0.0,
                should_use: false,
                target_lane: None,
                reasoning: "No Teleport equipped".to_string(),
            };
        }

        let tp_cooldown = my.summoner_spell_cooldowns.get(&12).copied().unwrap_or(0.0);
        let available = tp_cooldown <= 0.0;

        // TP logic for top laners
        let mut should_use = false;
        let mut target = None;
        let mut reasoning = "Hold TP for objectives".to_string();

        if available {
            // Dragon fight happening (bot side) within 30s
            if game_time > 300.0 && game_time % 300.0 < 30.0 {
                should_use = true;
                target = Some("bot".to_string());
                reasoning = "Dragon spawning - TP bot to contest".to_string();
            }
            // Bot lane double kill opportunity
            else if my_team.total_kills > enemy_team.total_kills + 2 {
                should_use = false;
                reasoning = "Team is ahead - save TP for Baron/Herald".to_string();
            }
            // Enemy top dead, we can TP to objective
            else if game_time > 900.0 {
                should_use = true;
                target = Some("objective".to_string());
                reasoning = "TP to Herald/Baron fight".to_string();
            }
        } else {
            reasoning = format!("TP on cooldown: {:.0}s", tp_cooldown);
        }

        TeleportStatus {
            available,
            cooldown_remaining: tp_cooldown,
            should_use,
            target_lane: target,
            reasoning,
        }
    }

    fn duel_forecast(
        &self,
        my: &crate::game_analyzer::PlayerStats,
        enemy: &crate::game_analyzer::PlayerStats,
        my_champ: i32,
        enemy_champ: i32,
        rt: Option<&RealTimeContext>,
    ) -> DuelForecast {
        // Base power from gold, level, items, champion scaling
        let gold_power = (my.gold as f64 - enemy.gold as f64) / 500.0;
        let level_power = ((my.level - enemy.level) as f64) * 2.5;
        let item_power = (my.items.iter().filter(|&&i| i > 0).count() as f64
            - enemy.items.iter().filter(|&&i| i > 0).count() as f64)
            * 1.5;

        let my_scaling = self.champion_power_curve(my_champ, my.level);
        let enemy_scaling = self.champion_power_curve(enemy_champ, enemy.level);
        let scaling_diff = my_scaling - enemy_scaling;

        // Real-time HP adjustment
        let mut hp_adjustment = 0.0;
        let mut hp_source = String::new();
        if let Some(ctx) = rt {
            let my_hp_pct = if ctx.my_hp_max > 0.0 { ctx.my_hp / ctx.my_hp_max } else { 1.0 };
            let enemy_hp_pct = if let Some(enemy_max) = ctx.enemy_top_hp_max {
                if enemy_max > 0.0 {
                    ctx.enemy_top_hp.unwrap_or(enemy_max) / enemy_max
                } else { 1.0 }
            } else { 1.0 };

            hp_adjustment = (my_hp_pct - enemy_hp_pct) * 15.0;

            if my_hp_pct < 0.3 && enemy_hp_pct > 0.6 {
                hp_source = "You're low HP - DO NOT FIGHT".to_string();
            } else if my_hp_pct > 0.7 && enemy_hp_pct < 0.4 {
                hp_source = "They're low HP - ALL IN".to_string();
                hp_adjustment += 10.0;
            }
        }

        let my_total = 50.0 + gold_power + level_power + item_power + scaling_diff + hp_adjustment;
        let enemy_total = 50.0 - gold_power - level_power - item_power - scaling_diff - hp_adjustment;

        let win_chance = (my_total / (my_total + enemy_total)).clamp(0.05, 0.95);
        let should_fight = win_chance > 0.55 && my.level >= enemy.level;

        let advantage_source = if !hp_source.is_empty() {
            hp_source
        } else if level_power > 2.0 {
            "Level advantage".to_string()
        } else if gold_power > 2.0 {
            "Gold lead".to_string()
        } else if item_power > 1.5 {
            "Item advantage".to_string()
        } else if scaling_diff > 1.0 {
            "Champion power spike".to_string()
        } else {
            "Even".to_string()
        };

        DuelForecast {
            win_chance,
            my_power: my_total,
            enemy_power: enemy_total,
            advantage_source,
            should_fight,
            enemy_champion_id: enemy_champ,
        }
    }

    fn champion_power_curve(&self, champion_id: i32, level: i32) -> f64 {
        // Simplified power curves for common top laners
        match champion_id {
            // Early game bullies
            122 | 86 | 27 => if level < 6 { 3.0 } else { 0.0 }, // Darius, Garen, Singed
            // Level 6 power spikes
            80 | 39 | 91 => if level >= 6 && level < 11 { 4.0 } else { 0.0 }, // Pantheon, Irelia, Zed
            // Late game scalers
            24 | 75 | 11 | 41 => if level >= 11 { 3.0 + (level - 11) as f64 * 0.5 } else { -2.0 }, // Jax, Nasus, Master Yi, Gangplank
            // Item dependent
            114 | 92 | 126 => 1.0, // Fiora, Riven, Jayce
            _ => 0.0,
        }
    }

    fn gank_risk(
        &self,
        game_time: f64,
        my: &crate::game_analyzer::PlayerStats,
        _enemy: &crate::game_analyzer::PlayerStats,
        jungle: &crate::game_analyzer::JungleTracking,
    ) -> GankRisk {
        if game_time < 180.0 {
            return GankRisk {
                level: GankRiskLevel::Safe,
                probability: 0.05,
                enemy_jungler_near: false,
                scuttle_control: "N/A".to_string(),
                advice: "Early game - junglers clearing".to_string(),
            };
        }

        let jg_near_top = jungle.gank_risk_lanes.contains(&"top".to_string());
        let jg_predicted_top = jungle.predicted_camp.as_ref()
            .map(|c| c.contains("Blue") || c.contains("Gromp") || c.contains("Wolves"))
            .unwrap_or(false);

        let no_vision = game_time > 300.0; // Simplified: assume no vision after 5 min

        let (level, prob, advice) = if jg_near_top && no_vision {
            (
                GankRiskLevel::DeathTrap,
                0.75,
                "JUNGLER COMING - WARD AND BACK OFF".to_string(),
            )
        } else if jg_predicted_top && no_vision {
            (
                GankRiskLevel::Danger,
                0.5,
                "Jungler pathing top side - play safe".to_string(),
            )
        } else if jungle.invade_opportunity && no_vision {
            (
                GankRiskLevel::Caution,
                0.3,
                "No vision - could be ganked".to_string(),
            )
        } else {
            (
                GankRiskLevel::Safe,
                0.1,
                "Safe to trade".to_string(),
            )
        };

        GankRisk {
            level,
            probability: prob,
            enemy_jungler_near: jg_near_top || jg_predicted_top,
            scuttle_control: if game_time < 900.0 {
                "Contest scuttle".to_string()
            } else {
                "Not critical".to_string()
            },
            advice,
        }
    }

    fn herald_priority(
        &self,
        game_time: f64,
        my_team: &crate::game_analyzer::TeamStats,
        enemy_team: &crate::game_analyzer::TeamStats,
    ) -> HeraldPriority {
        // Rift Herald spawns at 14:00 (840s), despawns at 19:45 (1185s)
        // Second Herald at 19:45 (if first wasn't taken, it respawns)
        let first_herald_spawn = 840.0;
        let second_herald_spawn = 1185.0;

        let (spawning_soon, time_until, should_contest, prep) = if game_time < first_herald_spawn {
            let time_left = first_herald_spawn - game_time;
            (
                time_left < 60.0,
                time_left,
                time_left < 30.0 && my_team.total_gold >= enemy_team.total_gold - 1000,
                time_left < 90.0,
            )
        } else if game_time < first_herald_spawn + 300.0 {
            // First Herald window active
            (
                true,
                0.0,
                my_team.total_gold >= enemy_team.total_gold - 1500,
                true,
            )
        } else if game_time < second_herald_spawn {
            let time_left = second_herald_spawn - game_time;
            (
                time_left < 60.0,
                time_left,
                time_left < 30.0,
                time_left < 90.0,
            )
        } else {
            (false, 0.0, false, false)
        };

        let reasoning = if spawning_soon && time_until > 0.0 {
            format!("Herald in {:.0}s - top's objective", time_until)
        } else if spawning_soon && time_until <= 0.0 {
            "Herald is UP - contest now".to_string()
        } else {
            "Herald not relevant yet".to_string()
        };

        HeraldPriority {
            spawning_soon,
            time_until_spawn: time_until,
            should_contest,
            prep_needed: prep,
            reasoning,
        }
    }

    fn split_push_analysis(
        &self,
        game_time: f64,
        my: &crate::game_analyzer::PlayerStats,
        enemy_top: &crate::game_analyzer::PlayerStats,
        my_team: &crate::game_analyzer::TeamStats,
        enemy_team: &crate::game_analyzer::TeamStats,
    ) -> SplitPushAdvice {
        if game_time < 1200.0 {
            return SplitPushAdvice {
                should_split: false,
                lane: "top".to_string(),
                can_1v1: false,
                can_1v2: false,
                group_instead_reason: Some("Too early to split".to_string()),
                inhibitors_available: vec![],
            };
        }

        let duel = self.duel_forecast(my, enemy_top, my.champion_id, enemy_top.champion_id, None);
        let can_1v1 = duel.win_chance > 0.6;

        // Can 1v2 if significantly ahead
        let can_1v2 = my.gold > enemy_top.gold + 2000
            && my.level > enemy_top.level
            && my.items.iter().filter(|&&i| i > 0).count() >= 4;

        let inhibs = if my_team.total_towers > enemy_team.total_towers + 2 {
            vec!["top".to_string()]
        } else {
            vec![]
        };

        let should_split = can_1v1
            && game_time > 1500.0
            && my_team.total_towers >= enemy_team.total_towers;

        let group_reason = if !can_1v1 {
            Some("Cannot beat their top - group with team".to_string())
        } else if my_team.total_towers < enemy_team.total_towers {
            Some("Behind on towers - need to group".to_string())
        } else {
            None
        };

        SplitPushAdvice {
            should_split,
            lane: "top".to_string(),
            can_1v1,
            can_1v2,
            group_instead_reason: group_reason,
            inhibitors_available: inhibs,
        }
    }

    fn back_advice(
        &self,
        game_time: f64,
        my: &crate::game_analyzer::PlayerStats,
        wave: &WaveState,
    ) -> BackAdvice {
        let gold_to_next_item = 1300 - (my.gold % 1300); // Approximate component cost
        let wave_ok = matches!(wave.state, WaveType::Crash | WaveType::Reset);
        let mut danger = false;

        let reasoning = if game_time < 180.0 {
            danger = true;
            "Don't back before first 3 waves".to_string()
        } else if wave_ok && gold_to_next_item < 300 {
            "Perfect back timing - item complete".to_string()
        } else if wave_ok && my.gold > 1000 {
            "Crash wave and back".to_string()
        } else if matches!(wave.state, WaveType::Freeze) {
            danger = true;
            "FREEZE: Never back during a freeze".to_string()
        } else if matches!(wave.state, WaveType::SlowPush) {
            danger = true;
            "Don't back - slow push incoming".to_string()
        } else {
            "Farm until item component".to_string()
        };

        BackAdvice {
            should_back: wave_ok && !danger && my.gold > 800,
            gold_to_item: gold_to_next_item.max(0),
            wave_position_ok: wave_ok,
            danger_if_back: danger,
            reasoning,
        }
    }

    fn all_in_window(
        &self,
        game_time: f64,
        my: &crate::game_analyzer::PlayerStats,
        enemy: &crate::game_analyzer::PlayerStats,
        my_champ: i32,
        rt: Option<&RealTimeContext>,
    ) -> AllInWindow {
        let level_advantage = my.level - enemy.level;
        let hp_advantage = my.level > 0; // Simplified - would use actual HP from live client

        // Check real-time ult availability
        let my_ult_up = rt.map(|r| r.my_ult_available).unwrap_or(my.level >= 6);
        let enemy_ult_up = rt.map(|r| r.enemy_ult_available).unwrap_or(enemy.level >= 6);

        let (active, reason, expires) = if my.level == 2 && enemy.level == 1 && game_time < 240.0 {
            (true, "LEVEL 2 POWERSPIKE - All in now".to_string(), 15.0)
        } else if my.level == 6 && enemy.level < 6 && my_ult_up {
            (true, "ULTIMATE AVAILABLE - All in before they hit 6".to_string(), 30.0)
        } else if my.level >= 6 && enemy.level >= 6 && my_ult_up && !enemy_ult_up {
            (true, "Your ult is up, theirs is NOT".to_string(), 30.0)
        } else if level_advantage >= 2 {
            (true, format!("{} level advantage - punish", level_advantage), 60.0)
        } else if game_time > 600.0 {
            match my_champ {
                24 => (my.level >= 11 && my_ult_up, "Jax level 11 spike".to_string(), 120.0),
                75 => (my.level >= 7, "Nasus Q stacked".to_string(), 60.0),
                114 => (my.level >= 6 && my_ult_up, "Fiora ult available".to_string(), 30.0),
                _ => (false, String::new(), 0.0),
            }
        } else {
            (false, String::new(), 0.0)
        };

        AllInWindow {
            active,
            reason,
            expires_in: if active { expires } else { 0.0 },
        }
    }

    fn check_power_spike(&self, game_time: f64, champion_id: i32, level: i32) -> Option<String> {
        match champion_id {
            24 if level == 11 => Some("Jax level 11: Ult rank 2 + 2 items".to_string()),
            75 if level == 7 => Some("Nasus level 7: Q maxed".to_string()),
            86 if level == 11 => Some("Garen level 11: Ult true damage".to_string()),
            122 if level == 6 => Some("Darius level 6: Ult execute".to_string()),
            114 if level == 6 => Some("Fiora level 6: Grand Challenge".to_string()),
            39 if level == 6 => Some("Irelia level 6: Vanguard's Edge".to_string()),
            92 if level == 6 => Some("Riven level 6: Blade of the Exile".to_string()),
            _ if level == 6 && game_time < 420.0 => Some("Level 6 ultimate available".to_string()),
            _ => None,
        }
    }

    fn proxy_safety(
        &self,
        game_time: f64,
        my: &crate::game_analyzer::PlayerStats,
        enemy: &crate::game_analyzer::PlayerStats,
        jungle: &crate::game_analyzer::JungleTracking,
    ) -> bool {
        // Proxy farming = farming between enemy towers
        // Safe if: ahead, enemy top dead, jungler far away, game time > 10 min
        let ahead = my.gold > enemy.gold + 1000;
        let jg_far = !jungle.gank_risk_lanes.contains(&"top".to_string());
        let late_enough = game_time > 600.0;

        ahead && jg_far && late_enough
    }
}
