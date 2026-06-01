use std::collections::{HashMap, HashSet};
use tracing::{debug, info};

use crate::game_analyzer::{GameAnalysis, LiveGameState};

/// A discrete in-game event that triggers an LLM insight
#[derive(Clone, Debug)]
pub enum GameEvent {
    EnemyItemBought {
        summoner_name: String,
        champion_id: i32,
        item_name: String,
        game_time: f64,
        my_gold: i32,
        my_champion_id: i32,
        my_items: Vec<i32>,
        enemy_items: Vec<i32>,
    },
    CannonWaveArriving {
        game_time: f64,
        wave_state: String,
        my_gold: i32,
        my_champion_id: i32,
        enemy_champion_id: i32,
    },
    EnemyFlashUsed {
        summoner_name: String,
        champion_id: i32,
        game_time: f64,
        my_champion_id: i32,
        nearby_objective: Option<String>,
    },
    PlayerLeveledUp {
        my_champion_id: i32,
        new_level: i32,
        enemy_champion_id: i32,
        enemy_level: i32,
        my_hp_pct: f64,
        enemy_hp_pct: f64,
        game_time: f64,
    },
    ObjectiveApproaching {
        objective: String,
        time_until_spawn: f64,
        my_champion_id: i32,
        team_gold_diff: i32,
        game_time: f64,
    },
    PlayerBacked {
        my_champion_id: i32,
        my_gold: i32,
        my_items: Vec<i32>,
        enemy_champion_id: i32,
        enemy_items: Vec<i32>,
        game_time: f64,
    },
}

pub struct EventDetector {
    seen_items: HashSet<(String, i32)>,
    last_levels: HashMap<String, i32>,
    last_flash_available: HashMap<String, bool>,
    last_cannon_event_time: f64,
    last_objective_key: String,
    last_event_times: HashMap<String, f64>,
    last_player_gold: i32,
    last_back_time: f64,
}

impl EventDetector {
    pub fn new() -> Self {
        Self {
            seen_items: HashSet::new(),
            last_levels: HashMap::new(),
            last_flash_available: HashMap::new(),
            last_cannon_event_time: 0.0,
            last_objective_key: String::new(),
            last_event_times: HashMap::new(),
            last_player_gold: 0,
            last_back_time: 0.0,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    fn can_fire(&mut self, key: &str, game_time: f64, min_interval: f64) -> bool {
        let last = self.last_event_times.get(key).copied().unwrap_or(0.0);
        if game_time - last >= min_interval {
            self.last_event_times.insert(key.to_string(), game_time);
            true
        } else {
            false
        }
    }

    /// Detect events from the current game tick. Returns events to process with LLM.
    pub fn detect(
        &mut self,
        live_game: &LiveGameState,
        analysis: &GameAnalysis,
        my_champion_id: i32,
        enemy_champion_id: i32,
    ) -> Vec<GameEvent> {
        let mut events = Vec::new();
        let game_time = live_game.game_time;

        // Skip the opening seconds — data can be noisy
        if game_time < 25.0 {
            return events;
        }

        // ── 1. Enemy item purchases ────────────────────────────────────────────
        for player in &live_game.enemy_team.players {
            for &item_id in &player.items {
                if item_id <= 0 {
                    continue;
                }
                let key = (player.summoner_name.clone(), item_id);
                if !self.seen_items.contains(&key) {
                    self.seen_items.insert(key);
                    // Rate-limit: max 1 item alert every 20s
                    if self.can_fire("item_bought", game_time, 20.0) {
                        let my_player = live_game.my_team.players.first();
                        events.push(GameEvent::EnemyItemBought {
                            summoner_name: player.summoner_name.clone(),
                            champion_id: player.champion_id,
                            item_name: item_id_to_name(item_id),
                            game_time,
                            my_gold: my_player.map(|p| p.gold).unwrap_or(0),
                            my_champion_id,
                            my_items: my_player
                                .map(|p| p.items.clone())
                                .unwrap_or_default(),
                            enemy_items: player.items.clone(),
                        });
                    }
                }
            }
        }

        // ── 2. Cannon wave approaching ─────────────────────────────────────────
        // Cannon waves: 3:00, 4:30, 6:00 … every 90s
        if game_time > 185.0 {
            let cycle = 90.0;
            let time_in_cycle = (game_time - 180.0) % cycle;
            let near_cannon = time_in_cycle >= cycle - 8.0 || time_in_cycle < 4.0;

            if near_cannon && game_time - self.last_cannon_event_time > cycle - 5.0 {
                self.last_cannon_event_time = game_time;
                let wave_state = analysis
                    .top_lane_analysis
                    .as_ref()
                    .map(|t| format!("{:?}", t.wave_state.state))
                    .unwrap_or_else(|| "Unknown".to_string());
                let my_player = live_game.my_team.players.first();
                events.push(GameEvent::CannonWaveArriving {
                    game_time,
                    wave_state,
                    my_gold: my_player.map(|p| p.gold).unwrap_or(0),
                    my_champion_id,
                    enemy_champion_id,
                });
            }
        }

        // ── 3. Enemy Flash used ────────────────────────────────────────────────
        for fs in &analysis.enemy_flash_statuses {
            let last_avail = self
                .last_flash_available
                .get(&fs.summoner_name)
                .copied()
                .unwrap_or(true);

            if last_avail && !fs.available {
                // Flash just went on cooldown
                let nearby_obj = analysis
                    .objective_setup
                    .as_ref()
                    .filter(|o| o.setup_should_start)
                    .map(|o| format!("{:?}", o.next_major_objective));

                let fire_key = format!("flash_{}", fs.summoner_name);
                if self.can_fire(&fire_key, game_time, 240.0) {
                    events.push(GameEvent::EnemyFlashUsed {
                        summoner_name: fs.summoner_name.clone(),
                        champion_id: fs.champion_id,
                        game_time,
                        my_champion_id,
                        nearby_objective: nearby_obj,
                    });
                }
            }
            self.last_flash_available
                .insert(fs.summoner_name.clone(), fs.available);
        }

        // ── 4. Key level-ups ───────────────────────────────────────────────────
        const KEY_LEVELS: &[i32] = &[2, 6, 9, 11, 16];
        if let Some(my_player) = live_game.my_team.players.first() {
            let last_lvl = self
                .last_levels
                .get(&my_player.summoner_name)
                .copied()
                .unwrap_or(0);

            if my_player.level > last_lvl && KEY_LEVELS.contains(&my_player.level) {
                let enemy = live_game.enemy_team.players.first();
                if self.can_fire("level_up", game_time, 60.0) {
                    events.push(GameEvent::PlayerLeveledUp {
                        my_champion_id,
                        new_level: my_player.level,
                        enemy_champion_id,
                        enemy_level: enemy.map(|e| e.level).unwrap_or(1),
                        my_hp_pct: if my_player.hp_max > 0.0 {
                            (my_player.hp / my_player.hp_max).clamp(0.0, 1.0)
                        } else {
                            1.0
                        },
                        enemy_hp_pct: enemy
                            .map(|e| {
                                if e.hp_max > 0.0 {
                                    (e.hp / e.hp_max).clamp(0.0, 1.0)
                                } else {
                                    1.0
                                }
                            })
                            .unwrap_or(1.0),
                        game_time,
                    });
                }
            }
            self.last_levels
                .insert(my_player.summoner_name.clone(), my_player.level);
        }

        // ── 5. Objective approaching ───────────────────────────────────────────
        if let Some(setup) = &analysis.objective_setup {
            if setup.setup_should_start
                && setup.time_until_spawn > 0.0
                && setup.time_until_spawn < 90.0
            {
                // Bucket into 30s windows so we only fire once per window
                let bucket = (setup.time_until_spawn / 30.0).floor() as u32;
                let obj_key = format!("{:?}_{}", setup.next_major_objective, bucket);

                if obj_key != self.last_objective_key {
                    self.last_objective_key = obj_key;
                    let gold_diff =
                        live_game.my_team.total_gold - live_game.enemy_team.total_gold;
                    events.push(GameEvent::ObjectiveApproaching {
                        objective: format!("{:?}", setup.next_major_objective),
                        time_until_spawn: setup.time_until_spawn,
                        my_champion_id,
                        team_gold_diff: gold_diff,
                        game_time,
                    });
                }
            }
        }

        // ── 6. Player backed (gold drop = items bought) ────────────────────────
        if let Some(my_player) = live_game.my_team.players.first() {
            let gold_delta = self.last_player_gold - my_player.gold;
            // More than 400g spent = bought meaningful items
            if gold_delta > 400 && game_time - self.last_back_time > 90.0 {
                self.last_back_time = game_time;
                let enemy = live_game.enemy_team.players.first();
                events.push(GameEvent::PlayerBacked {
                    my_champion_id,
                    my_gold: my_player.gold,
                    my_items: my_player.items.clone(),
                    enemy_champion_id,
                    enemy_items: enemy.map(|e| e.items.clone()).unwrap_or_default(),
                    game_time,
                });
            }
            self.last_player_gold = my_player.gold;
        }

        if !events.is_empty() {
            debug!("EventDetector: {} event(s) at t={:.0}s", events.len(), game_time);
        }

        events
    }
}

/// Map common item IDs to human-readable names for LLM context
pub fn item_id_to_name(id: i32) -> String {
    let name = match id {
        3057 => "Sheen",
        3078 => "Trinity Force",
        3071 => "Black Cleaver",
        3068 => "Sunfire Aegis",
        3075 => "Thornmail",
        3053 => "Sterak's Gage",
        3748 => "Titanic Hydra",
        3074 => "Ravenous Hydra",
        6632 => "Divine Sunderer",
        6631 => "Stridebreaker",
        6630 => "Goredrinker",
        3153 => "Blade of the Ruined King",
        6333 => "Death's Dance",
        3026 => "Guardian Angel",
        3157 => "Zhonya's Hourglass",
        3111 => "Mercury's Treads",
        3047 => "Plated Steelcaps",
        6665 => "Jak'Sho, The Protean",
        3084 => "Heartsteel",
        4401 => "Force of Nature",
        3091 => "Wit's End",
        3156 => "Maw of Malmortius",
        3143 => "Randuin's Omen",
        3083 => "Warmog's Armor",
        1055 => "Doran's Blade",
        1054 => "Doran's Shield",
        6029 => "Ironspike Whip",
        3751 => "Bami's Cinder",
        _ => return format!("Item#{}", id),
    };
    name.to_string()
}
