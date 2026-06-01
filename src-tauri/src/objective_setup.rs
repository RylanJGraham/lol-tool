use serde::{Deserialize, Serialize};
use tracing::{debug, info};

/// High-elo objective timing and setup coordination.
/// Tells you exactly when to move, where to ward, and what to prioritize.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObjectiveSetup {
    pub next_major_objective: MajorObjective,
    pub time_until_spawn: f64,
    pub setup_should_start: bool,
    pub move_now: bool,
    pub ward_calls: Vec<WardCall>,
    pub priority_rank: i32, // 1 = drop everything, 5 = ignore
    pub reasoning: String,
    pub team_action: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum MajorObjective {
    FirstDragon,
    SecondDragon,
    ThirdDragon,
    SoulPoint,
    BaronNashor,
    ElderDragon,
    RiftHerald,
    SecondHerald,
    None,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WardCall {
    pub location: String,
    pub timing: f64, // game_time when to place
    pub ward_type: WardType,
    pub reason: String,
    pub urgency: i32, // 1-3
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum WardType {
    ControlWard,
    StealthWard,
    Totem,
    Farsight,
}

pub struct ObjectiveEngine {
    dragon_kills_my_team: i32,
    dragon_kills_enemy: i32,
    herald_kills_my_team: i32,
    baron_killed: bool,
}

impl ObjectiveEngine {
    pub fn new() -> Self {
        Self {
            dragon_kills_my_team: 0,
            dragon_kills_enemy: 0,
            herald_kills_my_team: 0,
            baron_killed: false,
        }
    }

    pub fn reset(&mut self) {
        self.dragon_kills_my_team = 0;
        self.dragon_kills_enemy = 0;
        self.herald_kills_my_team = 0;
        self.baron_killed = false;
    }

    pub fn analyze(&self, game_time: f64, my_gold: i32, enemy_gold: i32) -> ObjectiveSetup {
        // First Dragon: 5:00
        if game_time < 300.0 {
            let time_left = 300.0 - game_time;
            return self.build_response(
                MajorObjective::FirstDragon,
                time_left,
                time_left < 60.0,
                time_left < 30.0,
                vec![
                    WardCall {
                        location: "River bush (bot side)".to_string(),
                        timing: 270.0,
                        ward_type: WardType::StealthWard,
                        reason: "First Dragon vision".to_string(),
                        urgency: 2,
                    },
                ],
                3,
                "First Dragon spawning. Bot lane should prep.".to_string(),
                "Push top wave and move toward river if your jungler contests".to_string(),
            );
        }

        // Rift Herald: 14:00
        if game_time >= 300.0 && game_time < 840.0 {
            let time_left = 840.0 - game_time;
            return self.build_response(
                MajorObjective::RiftHerald,
                time_left,
                time_left < 90.0,
                time_left < 45.0,
                vec![
                    WardCall {
                        location: "Top river entrance".to_string(),
                        timing: 780.0,
                        ward_type: WardType::ControlWard,
                        reason: "Herald setup - control top side".to_string(),
                        urgency: 1,
                    },
                    WardCall {
                        location: "Enemy raptor camp".to_string(),
                        timing: 810.0,
                        ward_type: WardType::StealthWard,
                        reason: "Track enemy jungler before Herald".to_string(),
                        urgency: 2,
                    },
                ],
                if time_left < 60.0 { 1 } else { 2 },
                "Herald is YOUR objective as top laner".to_string(),
                if time_left < 60.0 { 
                    "MOVE TO TOP RIVER NOW".to_string() 
                } else { 
                    "Push wave, prep to rotate".to_string() 
                },
            );
        }

        // Second Herald: 19:45 (if first wasn't taken, same herald)
        if game_time >= 840.0 && game_time < 1185.0 {
            let time_left = 1185.0 - game_time;
            return self.build_response(
                MajorObjective::SecondHerald,
                time_left,
                time_left < 90.0,
                time_left < 45.0,
                vec![
                    WardCall {
                        location: "Top river / Baron pit".to_string(),
                        timing: 1125.0,
                        ward_type: WardType::ControlWard,
                        reason: "Second Herald or Baron transition".to_string(),
                        urgency: 2,
                    },
                ],
                2,
                "Second Herald or Baron setup window".to_string(),
                "Group mid, pressure top inhibitor turret".to_string(),
            );
        }

        // Baron Nashor: 20:00
        if game_time >= 1185.0 && game_time < 1500.0 {
            let time_since_barron_spawn = game_time - 1200.0;
            let time_until_next = if time_since_barron_spawn < 0.0 {
                time_since_barron_spawn.abs()
            } else {
                0.0 // Baron is up
            };

            return self.build_response(
                MajorObjective::BaronNashor,
                time_until_next,
                time_until_next < 120.0 || time_until_next == 0.0,
                time_until_next < 60.0 || time_until_next == 0.0,
                vec![
                    WardCall {
                        location: "Baron pit (behind wall)".to_string(),
                        timing: 1140.0,
                        ward_type: WardType::ControlWard,
                        reason: "Baron control ward - mandatory".to_string(),
                        urgency: 1,
                    },
                    WardCall {
                        location: "Mid lane bush".to_string(),
                        timing: 1170.0,
                        ward_type: WardType::StealthWard,
                        reason: "Mid priority for Baron rotate".to_string(),
                        urgency: 2,
                    },
                    WardCall {
                        location: "Enemy blue buff".to_string(),
                        timing: 1140.0,
                        ward_type: WardType::StealthWard,
                        reason: "Flank protection".to_string(),
                        urgency: 2,
                    },
                ],
                1,
                if time_until_next == 0.0 {
                    "Baron is UP - contest or deny vision".to_string()
                } else {
                    format!("Baron in {:.0}s - setup starts now", time_until_next)
                },
                if time_until_next < 60.0 || time_until_next == 0.0 {
                    "MOVE TO BARON PIT WITH TEAM".to_string()
                } else {
                    "Clear waves, prep recall, buy pinks".to_string()
                },
            );
        }

        // Late game Baron respawn (every 3:30 after first)
        if game_time >= 1500.0 {
            let barron_cycle = 210.0; // 3:30
            let time_in_cycle = (game_time - 1200.0) % barron_cycle;
            let time_until_next = barron_cycle - time_in_cycle;

            return self.build_response(
                MajorObjective::BaronNashor,
                time_until_next,
                time_until_next < 120.0,
                time_until_next < 60.0,
                vec![
                    WardCall {
                        location: "Baron pit".to_string(),
                        timing: game_time + time_until_next - 60.0,
                        ward_type: WardType::ControlWard,
                        reason: "Baron respawn".to_string(),
                        urgency: 1,
                    },
                ],
                1,
                format!("Baron respawns in {:.0}s", time_until_next),
                if time_until_next < 60.0 {
                    "POSTURE AROUND BARON".to_string()
                } else {
                    "Farm side lane, prep for Baron fight".to_string()
                },
            );
        }

        // Soul Point Dragon (3rd or 4th dragon depending)
        if self.dragon_kills_my_team >= 2 || self.dragon_kills_enemy >= 2 {
            return self.build_response(
                MajorObjective::SoulPoint,
                0.0,
                true,
                true,
                vec![],
                1,
                "SOUL POINT - Next Dragon decides the game".to_string(),
                "GROUP FOR DRAGON NO MATTER WHAT".to_string(),
            );
        }

        self.build_response(
            MajorObjective::None,
            0.0,
            false,
            false,
            vec![],
            5,
            "No major objective imminent".to_string(),
            "Farm and scale".to_string(),
        )
    }

    fn build_response(
        &self,
        objective: MajorObjective,
        time_left: f64,
        setup: bool,
        move_now: bool,
        wards: Vec<WardCall>,
        priority: i32,
        reasoning: String,
        action: String,
    ) -> ObjectiveSetup {
        ObjectiveSetup {
            next_major_objective: objective,
            time_until_spawn: time_left,
            setup_should_start: setup,
            move_now,
            ward_calls: wards,
            priority_rank: priority,
            reasoning,
            team_action: action,
        }
    }

    pub fn update_dragon_kills(&mut self, my_team: i32, enemy: i32) {
        self.dragon_kills_my_team = my_team;
        self.dragon_kills_enemy = enemy;
    }

    pub fn update_herald_kills(&mut self, my_team: i32) {
        self.herald_kills_my_team = my_team;
    }

    pub fn mark_baron_killed(&mut self) {
        self.baron_killed = true;
    }
}

/// Advanced wave mathematics for high-elo recall and push timing.
pub struct WaveMath {
    pub game_time: f64,
}

impl WaveMath {
    pub fn new(game_time: f64) -> Self {
        Self { game_time }
    }

    /// Returns the time of the next cannon wave.
    /// Cannon waves spawn at 3:00 and every 1:30 after.
    pub fn next_cannon_wave(&self) -> f64 {
        let first_cannon = 180.0; // 3:00
        let interval = 90.0; // 1:30

        if self.game_time < first_cannon {
            return first_cannon;
        }

        let elapsed = self.game_time - first_cannon;
        let waves_passed = (elapsed / interval).floor();
        first_cannon + (waves_passed + 1.0) * interval
    }

    /// Time until next cannon wave arrives in lane.
    /// Minions take ~25s to reach lane from spawn.
    pub fn next_cannon_arrives(&self) -> f64 {
        self.next_cannon_wave() + 25.0
    }

    /// Is now a good time to recall?
    /// Best: After crashing wave into enemy tower.
    /// Good: On cannon wave (you miss least CS).
    /// Bad: During freeze or slow push.
    pub fn recall_timing(&self, wave_state: &str) -> RecallAdvice {
        let next_cannon = self.next_cannon_wave();
        let time_to_cannon = next_cannon - self.game_time;
        let cannon_arrives = next_cannon + 25.0;

        match wave_state {
            "Crash" => RecallAdvice {
                should_recall: true,
                reason: "Perfect - wave is crashing. You miss 0 CS.".to_string(),
                return_to_lane_by: self.game_time + 12.0, // 8s recall + 4s walk
            },
            "Reset" => {
                if time_to_cannon < 15.0 {
                    RecallAdvice {
                        should_recall: true,
                        reason: format!("Cannon wave spawning in {:.0}s - recall now, miss 1 melee", time_to_cannon),
                        return_to_lane_by: cannon_arrives - 5.0,
                    }
                } else {
                    RecallAdvice {
                        should_recall: false,
                        reason: "Push wave first, then recall".to_string(),
                        return_to_lane_by: 0.0,
                    }
                }
            }
            "Freeze" => RecallAdvice {
                should_recall: false,
                reason: "NEVER recall during a freeze - you lose 2 waves and tower plates".to_string(),
                return_to_lane_by: 0.0,
            },
            "SlowPush" => RecallAdvice {
                should_recall: false,
                reason: "Crash slow push first, then recall".to_string(),
                return_to_lane_by: 0.0,
            },
            _ => RecallAdvice {
                should_recall: false,
                reason: "Farm until next cannon or crash".to_string(),
                return_to_lane_by: 0.0,
            },
        }
    }

    /// When can you safely leave lane to roam/plat objective?
    /// Depends on wave position and enemy jungler location.
    pub fn roam_window(&self, wave_state: &str, enemy_jg_near: bool) -> RoamAdvice {
        if enemy_jg_near {
            return RoamAdvice {
                can_roam: false,
                max_absence: 0.0,
                cs_at_risk: 12,
                reason: "Enemy jungler near - don't leave lane".to_string(),
            };
        }

        match wave_state {
            "Crash" => RoamAdvice {
                can_roam: true,
                max_absence: 15.0,
                cs_at_risk: 0,
                reason: "Wave crashed - you have 15s to roam before next wave".to_string(),
            },
            "Freeze" => RoamAdvice {
                can_roam: false,
                max_absence: 0.0,
                cs_at_risk: 0,
                reason: "Freezing - leaving breaks it and loses advantage".to_string(),
            },
            "Reset" => RoamAdvice {
                can_roam: true,
                max_absence: 10.0,
                cs_at_risk: 3,
                reason: "Even wave - quick roam only".to_string(),
            },
            _ => RoamAdvice {
                can_roam: false,
                max_absence: 0.0,
                cs_at_risk: 6,
                reason: "Push wave first, then roam".to_string(),
            },
        }
    }

    /// When to proxy farm between enemy towers.
    /// Safe if: ahead by 1+ items, enemy jungler bot, TP available.
    pub fn proxy_timing(&self, ahead_items: i32, enemy_jg_bot: bool, has_tp: bool) -> ProxyAdvice {
        if ahead_items < 1 {
            return ProxyAdvice {
                safe: false,
                reason: "Not ahead enough - they kill you".to_string(),
                escape_route: None,
            };
        }

        if !enemy_jg_bot {
            return ProxyAdvice {
                safe: false,
                reason: "Enemy jungler top side - don't proxy".to_string(),
                escape_route: None,
            };
        }

        if !has_tp {
            return ProxyAdvice {
                safe: false,
                reason: "No TP - if they collapse you're dead".to_string(),
                escape_route: None,
            };
        }

        ProxyAdvice {
            safe: true,
            reason: "Safe to proxy - jungler bot, you're ahead, have TP".to_string(),
            escape_route: Some("Use Blast Cone or walk to tier 2 tower".to_string()),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RecallAdvice {
    pub should_recall: bool,
    pub reason: String,
    pub return_to_lane_by: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoamAdvice {
    pub can_roam: bool,
    pub max_absence: f64,
    pub cs_at_risk: i32,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProxyAdvice {
    pub safe: bool,
    pub reason: String,
    pub escape_route: Option<String>,
}
