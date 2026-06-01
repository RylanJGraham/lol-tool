use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, info, warn};

use crate::role_engine::{TopLaneAnalysis, PlayerRole};
use crate::summoner_tracker::{FlashStatus, TPStatus};
use crate::objective_setup::{ObjectiveSetup, RecallAdvice};
use crate::matchup_database::MatchupInfo;
use crate::item_breakpoints::ItemBreakpointAlert;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameAnalysis {
    pub win_probability: f64,
    pub my_team_power_spike: String,
    pub enemy_team_power_spike: String,
    pub next_objective_priority: String,
    pub lane_advantages: HashMap<String, LaneAdvantage>,
    pub key_threats: Vec<EnemyThreat>,
    pub recommendations: Vec<String>,
    pub ward_suggestions: Vec<WardSuggestion>,
    pub jungle_tracking: JungleTracking,
    pub role: String,
    pub top_lane_analysis: Option<TopLaneAnalysis>,
    // High-elo additions
    pub enemy_flash_statuses: Vec<FlashStatus>,
    pub enemy_tp_statuses: Vec<TPStatus>,
    pub objective_setup: Option<ObjectiveSetup>,
    pub matchup_info: Option<MatchupInfo>,
    pub item_breakpoints: Vec<ItemBreakpointAlert>,
    pub recall_advice: Option<RecallAdvice>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LaneAdvantage {
    pub lane: String,
    pub my_champion: i32,
    pub enemy_champion: i32,
    pub gold_diff: i32,
    pub cs_diff: i32,
    pub kill_advantage: i32,
    pub is_winning: bool,
    pub advantage_level: AdvantageLevel,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum AdvantageLevel {
    HeavyDisadvantage,
    Disadvantage,
    Even,
    Advantage,
    HeavyAdvantage,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EnemyThreat {
    pub champion_id: i32,
    pub threat_level: ThreatLevel,
    pub reason: String,
    pub shutdown_gold: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ThreatLevel {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WardSuggestion {
    pub x: f32,
    pub y: f32,
    pub priority: i32,
    pub reason: String,
    pub timer: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JungleTracking {
    pub enemy_jungler_id: i32,
    pub last_seen_x: f32,
    pub last_seen_y: f32,
    pub last_seen_time: f64,
    pub predicted_position: Option<(f32, f32)>,
    pub predicted_camp: Option<String>,
    pub gank_risk_lanes: Vec<String>,
    pub invade_opportunity: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerStats {
    pub champion_id: i32,
    pub summoner_name: String,
    pub team_id: i32,
    pub kills: i32,
    pub deaths: i32,
    pub assists: i32,
    pub cs: i32,
    pub gold: i32,
    pub level: i32,
    pub items: Vec<i32>,
    pub summoner_spells: Vec<i32>,
    pub summoner_spell_cooldowns: HashMap<i32, f64>, // spell_id -> seconds remaining
    pub ultimate_cooldown: f64,
    pub hp: f64,
    pub hp_max: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TeamStats {
    pub total_kills: i32,
    pub total_gold: i32,
    pub total_towers: i32,
    pub dragons: Vec<String>,
    pub barons: i32,
    pub elders: i32,
    pub inhibitors: i32,
    pub rift_heralds: i32,
    pub players: Vec<PlayerStats>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LiveGameState {
    pub game_time: f64,
    pub my_team: TeamStats,
    pub enemy_team: TeamStats,
    pub active_player_name: String,
    pub active_objectives: Vec<ActiveObjective>,
    pub next_dragon_type: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActiveObjective {
    pub objective_type: String,
    pub team: String,
    pub time_remaining: f64,
}

pub struct GameAnalyzer {
    power_spike_cache: HashMap<i32, Vec<f64>>, // champion_id -> game_times when strong
}

impl GameAnalyzer {
    pub fn new() -> Self {
        let mut cache = HashMap::new();
        // Power spikes at item completions (approximate game times)
        cache.insert(22, vec![600.0, 1800.0, 3000.0]); // Ashe: first item, 2 items, 3 items
        cache.insert(64, vec![300.0, 900.0, 1800.0]);  // Lee Sin: early game spikes
        cache.insert(238, vec![600.0, 1500.0, 2400.0]); // Zed: item spikes
        cache.insert(99, vec![900.0, 1800.0, 3000.0]); // Lux: Luden's, 2 items, 3 items

        Self {
            power_spike_cache: cache,
        }
    }

    pub fn analyze(&self, game_state: &LiveGameState, role: PlayerRole) -> GameAnalysis {
        debug!("Analyzing game state at {} seconds for role {:?}", game_state.game_time, role);

        let win_prob = self.calculate_win_probability(game_state);
        let lane_advantages = self.calculate_lane_advantages(game_state);
        let key_threats = self.identify_threats(game_state);
        let recommendations = self.generate_recommendations(game_state, &lane_advantages, &key_threats);
        let ward_suggestions = self.generate_ward_suggestions(game_state);
        let jungle_tracking = self.track_enemy_jungler(game_state);

        let my_spike = self.get_team_power_spike(&game_state.my_team, game_state.game_time);
        let enemy_spike = self.get_team_power_spike(&game_state.enemy_team, game_state.game_time);
        let next_obj = self.get_next_objective_priority(game_state);

        // Role-specific analysis
        let top_lane_analysis = if role == PlayerRole::Top {
            // Find the active player by summoner name, fallback to slot 0
            let my_idx = game_state.my_team.players.iter()
                .position(|p| p.summoner_name == game_state.active_player_name)
                .unwrap_or(0);
            let my_top = game_state.my_team.players.get(my_idx).cloned();
            // Enemy laner is at the same slot index (standard lane alignment)
            let enemy_top = game_state.enemy_team.players.get(my_idx).cloned();
            
            if let (Some(my), Some(enemy)) = (my_top, enemy_top) {
                let mut engine = crate::role_engine::RoleEngine::new(role.clone());
                let rt = crate::role_engine::RealTimeContext {
                    my_hp: my.hp,
                    my_hp_max: my.hp_max,
                    my_mana: 0.0,
                    my_mana_max: 0.0,
                    enemy_top_hp: if enemy.hp > 0.0 { Some(enemy.hp) } else { None },
                    enemy_top_hp_max: if enemy.hp_max > 0.0 { Some(enemy.hp_max) } else { None },
                    my_ult_available: my.ultimate_cooldown <= 0.0,
                    enemy_ult_available: enemy.ultimate_cooldown <= 0.0,
                    my_abilities: vec![],
                };
                Some(engine.analyze_top_lane(
                    game_state.game_time,
                    &my,
                    &enemy,
                    &game_state.my_team,
                    &game_state.enemy_team,
                    &jungle_tracking,
                    my.champion_id,
                    Some(&rt),
                ))
            } else {
                None
            }
        } else {
            None
        };

        GameAnalysis {
            win_probability: win_prob,
            my_team_power_spike: my_spike,
            enemy_team_power_spike: enemy_spike,
            next_objective_priority: next_obj,
            lane_advantages,
            key_threats,
            recommendations,
            ward_suggestions,
            jungle_tracking,
            role: format!("{:?}", role),
            top_lane_analysis,
            enemy_flash_statuses: vec![],
            enemy_tp_statuses: vec![],
            objective_setup: None,
            matchup_info: None,
            item_breakpoints: vec![],
            recall_advice: None,
        }
    }

    fn calculate_win_probability(&self, game_state: &LiveGameState) -> f64 {
        let mut score = 50.0;

        // Gold difference
        let gold_diff = game_state.my_team.total_gold - game_state.enemy_team.total_gold;
        let gold_weight = (gold_diff as f64 / 1000.0).clamp(-15.0, 15.0);
        score += gold_weight;

        // Kill difference
        let kill_diff = game_state.my_team.total_kills - game_state.enemy_team.total_kills;
        score += (kill_diff as f64 * 2.0).clamp(-10.0, 10.0);

        // Objective control
        let dragon_diff = game_state.my_team.dragons.len() as i32 - game_state.enemy_team.dragons.len() as i32;
        score += (dragon_diff as f64 * 3.0).clamp(-9.0, 9.0);

        let tower_diff = game_state.my_team.total_towers - game_state.enemy_team.total_towers;
        score += (tower_diff as f64 * 2.5).clamp(-7.5, 7.5);

        // Baron/Elder buffs
        if game_state.my_team.barons > game_state.enemy_team.barons {
            score += 8.0;
        } else if game_state.enemy_team.barons > game_state.my_team.barons {
            score -= 8.0;
        }

        // Scale with game time (early leads matter less)
        if game_state.game_time > 1800.0 {
            score = 50.0 + (score - 50.0) * 0.8; // Late game, normalize towards 50
        }

        score.clamp(5.0, 95.0)
    }

    fn calculate_lane_advantages(&self, game_state: &LiveGameState) -> HashMap<String, LaneAdvantage> {
        let mut advantages = HashMap::new();
        let lanes = vec!["top", "jungle", "mid", "adc", "support"];

        for (idx, lane) in lanes.iter().enumerate() {
            let my_player = game_state.my_team.players.get(idx);
            let enemy_player = game_state.enemy_team.players.get(idx);

            if let (Some(my), Some(enemy)) = (my_player, enemy_player) {
                let gold_diff = my.gold - enemy.gold;
                let cs_diff = my.cs - enemy.cs;
                let kill_diff = (my.kills + my.assists) - (enemy.kills + enemy.assists);

                let level_diff = my.level - enemy.level;
                let advantage_score = (gold_diff as f64 / 500.0)
                    + (cs_diff as f64 / 10.0)
                    + (kill_diff as f64 * 2.0)
                    + (level_diff as f64 * 3.0);

                let advantage_level = if advantage_score > 10.0 {
                    AdvantageLevel::HeavyAdvantage
                } else if advantage_score > 4.0 {
                    AdvantageLevel::Advantage
                } else if advantage_score > -4.0 {
                    AdvantageLevel::Even
                } else if advantage_score > -10.0 {
                    AdvantageLevel::Disadvantage
                } else {
                    AdvantageLevel::HeavyDisadvantage
                };

                advantages.insert(
                    lane.to_string(),
                    LaneAdvantage {
                        lane: lane.to_string(),
                        my_champion: my.champion_id,
                        enemy_champion: enemy.champion_id,
                        gold_diff,
                        cs_diff,
                        kill_advantage: my.kills - enemy.kills,
                        is_winning: advantage_score > 0.0,
                        advantage_level,
                    },
                );
            }
        }

        advantages
    }

    fn identify_threats(&self, game_state: &LiveGameState) -> Vec<EnemyThreat> {
        let mut threats = Vec::new();

        for player in &game_state.enemy_team.players {
            let kda = if player.deaths == 0 {
                (player.kills + player.assists) as f64
            } else {
                (player.kills + player.assists) as f64 / player.deaths as f64
            };

            let gold_efficiency = if game_state.game_time > 0.0 {
                player.gold as f64 / (game_state.game_time / 60.0)
            } else {
                0.0
            };

            let (threat_level, reason) = if kda >= 5.0 && player.kills >= 5 {
                (
                    ThreatLevel::Critical,
                    format!("{:.1} KDA with {} kills - shutdown priority", kda, player.kills),
                )
            } else if kda >= 3.0 || player.kills >= 4 {
                (
                    ThreatLevel::High,
                    format!("{:.1} KDA - strong performance", kda),
                )
            } else if gold_efficiency > 400.0 {
                (
                    ThreatLevel::Medium,
                    "High gold income - scaling well".to_string(),
                )
            } else {
                continue; // Not a significant threat
            };

            let shutdown_gold = (player.kills * 150).min(1000);

            threats.push(EnemyThreat {
                champion_id: player.champion_id,
                threat_level,
                reason,
                shutdown_gold,
            });
        }

        // Sort by threat level (Critical first)
        threats.sort_by(|a, b| {
            let a_val = match a.threat_level {
                ThreatLevel::Critical => 3,
                ThreatLevel::High => 2,
                ThreatLevel::Medium => 1,
                ThreatLevel::Low => 0,
            };
            let b_val = match b.threat_level {
                ThreatLevel::Critical => 3,
                ThreatLevel::High => 2,
                ThreatLevel::Medium => 1,
                ThreatLevel::Low => 0,
            };
            b_val.cmp(&a_val)
        });

        threats.truncate(3); // Top 3 threats only
        threats
    }

    fn generate_recommendations(
        &self,
        game_state: &LiveGameState,
        lane_advantages: &HashMap<String, LaneAdvantage>,
        threats: &[EnemyThreat],
    ) -> Vec<String> {
        let mut recs = Vec::new();

        // Objective recommendations
        if game_state.game_time > 1200.0 {
            let dragon_diff = game_state.my_team.dragons.len() as i32 - game_state.enemy_team.dragons.len() as i32;
            if dragon_diff < -1 {
                recs.push("You're behind on dragons. Contest next one.".to_string());
            }
        }

        if game_state.game_time > 1200.0 && game_state.my_team.barons == 0 && game_state.enemy_team.barons == 0 {
            recs.push("Baron spawns soon. Establish vision control.".to_string());
        }

        // Lane recommendations
        let losing_lanes: Vec<_> = lane_advantages
            .values()
            .filter(|la| matches!(la.advantage_level, AdvantageLevel::Disadvantage | AdvantageLevel::HeavyDisadvantage))
            .collect();

        if !losing_lanes.is_empty() {
            let lane_names: Vec<_> = losing_lanes.iter().map(|la| la.lane.clone()).collect();
            recs.push(format!("Help losing lanes: {}", lane_names.join(", ")));
        }

        // Threat recommendations
        for threat in threats.iter().take(2) {
            match threat.threat_level {
                ThreatLevel::Critical => {
                    recs.push(format!("Shutdown enemy champion ({} gold bounty)", threat.shutdown_gold));
                }
                ThreatLevel::High => {
                    recs.push("Group up - enemy has strong fed player".to_string());
                }
                _ => {}
            }
        }

        // Time-based recommendations
        if game_state.game_time < 600.0 {
            recs.push("Focus on farming. Don't force fights.".to_string());
        } else if game_state.game_time > 2400.0 {
            recs.push("Late game - don't get caught out alone.".to_string());
        }

        // Scaling recommendation
        if let Some(my_adc) = game_state.my_team.players.get(3) {
            if my_adc.cs > game_state.game_time as i32 / 120 {
                recs.push("Your ADC is farming well. Play around them.".to_string());
            }
        }

        recs
    }

    fn generate_ward_suggestions(&self, game_state: &LiveGameState) -> Vec<WardSuggestion> {
        let mut wards = Vec::new();
        let game_time = game_state.game_time;

        // Dragon pit ward (after 5 min)
        if game_time > 300.0 {
            wards.push(WardSuggestion {
                x: 0.45,
                y: 0.55,
                priority: 1,
                reason: "Dragon pit vision".to_string(),
                timer: game_time + 90.0,
            });
        }

        // Baron pit ward (after 20 min)
        if game_time > 1200.0 {
            wards.push(WardSuggestion {
                x: 0.55,
                y: 0.35,
                priority: 1,
                reason: "Baron pit vision".to_string(),
                timer: game_time + 90.0,
            });
        }

        // River wards
        wards.push(WardSuggestion {
            x: 0.50,
            y: 0.50,
            priority: 2,
            reason: "Mid river control".to_string(),
            timer: game_time + 90.0,
        });

        // Jungle entrance wards
        wards.push(WardSuggestion {
            x: 0.25,
            y: 0.35,
            priority: 3,
            reason: "Enemy blue side jungle entrance".to_string(),
            timer: game_time + 90.0,
        });

        wards.push(WardSuggestion {
            x: 0.75,
            y: 0.65,
            priority: 3,
            reason: "Enemy red side jungle entrance".to_string(),
            timer: game_time + 90.0,
        });

        wards
    }

    fn track_enemy_jungler(&self, game_state: &LiveGameState) -> JungleTracking {
        // Find enemy jungler (usually index 1)
        let enemy_jungler = game_state.enemy_team.players.get(1).cloned();

        if let Some(jg) = enemy_jungler {
            // Predict based on game time and last known position
            let predicted = if game_state.game_time < 300.0 {
                Some((0.65, 0.65)) // Red buff side start
            } else if game_state.game_time < 600.0 {
                Some((0.50, 0.50)) // Scuttle crabs
            } else {
                None
            };

            let gank_risk = vec!["mid".to_string(), "bot".to_string()];

            JungleTracking {
                enemy_jungler_id: jg.champion_id,
                last_seen_x: 0.65,
                last_seen_y: 0.65,
                last_seen_time: game_state.game_time - 45.0,
                predicted_position: predicted,
                predicted_camp: Some("Red Buff".to_string()),
                gank_risk_lanes: gank_risk,
                invade_opportunity: game_state.my_team.total_gold > game_state.enemy_team.total_gold + 2000,
            }
        } else {
            JungleTracking {
                enemy_jungler_id: 0,
                last_seen_x: 0.0,
                last_seen_y: 0.0,
                last_seen_time: 0.0,
                predicted_position: None,
                predicted_camp: None,
                gank_risk_lanes: vec![],
                invade_opportunity: false,
            }
        }
    }

    fn get_team_power_spike(&self, team: &TeamStats, game_time: f64) -> String {
        let mut spike_score = 0.0;

        for player in &team.players {
            if let Some(spikes) = self.power_spike_cache.get(&player.champion_id) {
                for spike_time in spikes {
                    if game_time >= *spike_time {
                        spike_score += 1.0;
                    }
                }
            }
        }

        if spike_score >= 8.0 {
            "Very Strong".to_string()
        } else if spike_score >= 5.0 {
            "Strong".to_string()
        } else if spike_score >= 3.0 {
            "Moderate".to_string()
        } else {
            "Weak".to_string()
        }
    }

    fn get_next_objective_priority(&self, game_state: &LiveGameState) -> String {
        let time = game_state.game_time;

        if time < 300.0 {
            "Farm and establish vision".to_string()
        } else if time < 900.0 {
            "First Dragon / Rift Herald".to_string()
        } else if time < 1200.0 {
            "Second Dragon / Turret plates".to_string()
        } else if time < 1800.0 {
            "Baron setup / Third Dragon".to_string()
        } else if time < 2400.0 {
            "Baron Nashor".to_string()
        } else {
            "Elder Dragon / Baron / Siege".to_string()
        }
    }
}
