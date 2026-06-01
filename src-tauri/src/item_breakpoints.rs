use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Detects when enemies complete key item breakpoints and alerts you.
/// High-elo players track enemy item completions to know when trades change.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ItemBreakpointAlert {
    pub summoner_name: String,
    pub champion_id: i32,
    pub item_name: String,
    pub item_id: i32,
    pub completed_at: f64,
    pub threat_level: ThreatLevel,
    pub advice: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum ThreatLevel {
    Low,
    Medium,
    High,
    Critical,
}

pub struct ItemBreakpointEngine {
    known_items: HashSet<(String, i32)>, // (summoner_name, item_id)
}

impl ItemBreakpointEngine {
    pub fn new() -> Self {
        Self {
            known_items: HashSet::new(),
        }
    }

    pub fn check_enemy_items(
        &mut self,
        enemy_team: &[(String, i32, Vec<i32>)], // (name, champ_id, items)
        game_time: f64,
    ) -> Vec<ItemBreakpointAlert> {
        let mut alerts = Vec::new();

        for (name, champ_id, items) in enemy_team {
            for &item_id in items {
                let key = (name.clone(), item_id);
                if !self.known_items.contains(&key) && item_id > 0 {
                    self.known_items.insert(key);

                    if let Some(bp) = self.get_breakpoint(*champ_id, item_id, game_time) {
                        alerts.push(ItemBreakpointAlert {
                            summoner_name: name.clone(),
                            champion_id: *champ_id,
                            item_name: bp.name,
                            item_id,
                            completed_at: game_time,
                            threat_level: bp.threat,
                            advice: bp.advice,
                        });
                    }
                }
            }
        }

        alerts
    }

    fn get_breakpoint(&self, _champion_id: i32, item_id: i32, _game_time: f64) -> Option<Breakpoint> {
        match item_id {
            // Sheen items - massive damage spike
            3057 => Some(Breakpoint {
                name: "Sheen".to_string(),
                threat: ThreatLevel::Medium,
                advice: "Enemy has Sheen - respect Q/auto damage".to_string(),
            }),
            // Ironspike Whip
            6029 => Some(Breakpoint {
                name: "Ironspike Whip".to_string(),
                threat: ThreatLevel::Medium,
                advice: "Enemy building Goredrinker/Stridebreaker - respect active".to_string(),
            }),
            // Bami's Cinder
            3751 => Some(Breakpoint {
                name: "Bami's Cinder".to_string(),
                threat: ThreatLevel::Medium,
                advice: "Tank has waveclear now - don't let them roam for free".to_string(),
            }),
            // Divine Sunderer
            6632 => Some(Breakpoint {
                name: "Divine Sunderer".to_string(),
                threat: ThreatLevel::High,
                advice: "Divine Sunderer completed - their Q/sheen procs heal massively".to_string(),
            }),
            // Trinity Force
            3078 => Some(Breakpoint {
                name: "Trinity Force".to_string(),
                threat: ThreatLevel::High,
                advice: "Trinity completed - huge damage spike, avoid extended trades".to_string(),
            }),
            // Goredrinker
            6630 => Some(Breakpoint {
                name: "Goredrinker".to_string(),
                threat: ThreatLevel::High,
                advice: "Goredrinker active heals them in multi-man fights - burst them".to_string(),
            }),
            // Stridebreaker
            6631 => Some(Breakpoint {
                name: "Stridebreaker".to_string(),
                threat: ThreatLevel::High,
                advice: "Stridebreaker active slows you - keep distance or flash the active".to_string(),
            }),
            // Blade of the Ruined King
            3153 => Some(Breakpoint {
                name: "Blade of the Ruined King".to_string(),
                threat: ThreatLevel::Critical,
                advice: "Bork completed - they win every duel vs tanks. Do not 1v1.".to_string(),
            }),
            // Ravenous Hydra
            3074 => Some(Breakpoint {
                name: "Ravenous Hydra".to_string(),
                threat: ThreatLevel::High,
                advice: "Hydra completed - they have omnivamp and waveclear. Respect sustain.".to_string(),
            }),
            // Sunfire Aegis
            3068 => Some(Breakpoint {
                name: "Sunfire Aegis".to_string(),
                threat: ThreatLevel::Medium,
                advice: "Sunfire completed - tank can clear waves and split push. Track them.".to_string(),
            }),
            // Jak'Sho, The Protean
            6665 => Some(Breakpoint {
                name: "Jak'Sho".to_string(),
                threat: ThreatLevel::High,
                advice: "Jak'Sho completed - tank gets resistances in fights. Burst early.".to_string(),
            }),
            // Heartsteel
            3084 => Some(Breakpoint {
                name: "Heartsteel".to_string(),
                threat: ThreatLevel::Medium,
                advice: "Heartsteel completed - they scale HP fast. Avoid letting them proc it.".to_string(),
            }),
            // Sterak's Gage
            3053 => Some(Breakpoint {
                name: "Sterak's Gage".to_string(),
                threat: ThreatLevel::High,
                advice: "Sterak's completed - shield at 30% HP. Save burst for after shield.".to_string(),
            }),
            // Death's Dance
            6333 => Some(Breakpoint {
                name: "Death's Dance".to_string(),
                threat: ThreatLevel::High,
                advice: "Death's Dance completed - delayed burst damage. Need sustained DPS.".to_string(),
            }),
            // Guardian Angel
            3026 => Some(Breakpoint {
                name: "Guardian Angel".to_string(),
                threat: ThreatLevel::Critical,
                advice: "GA completed - they revive at 50% HP. Don't overcommit.".to_string(),
            }),
            // Zhonya's Hourglass
            3157 => Some(Breakpoint {
                name: "Zhonya's Hourglass".to_string(),
                threat: ThreatLevel::High,
                advice: "Zhonya's completed - they can stasis your all-in. Bait it first.".to_string(),
            }),
            // Stopwatch (one-time)
            2420 => Some(Breakpoint {
                name: "Stopwatch".to_string(),
                threat: ThreatLevel::Medium,
                advice: "Enemy has Stopwatch - they can stasis once. Force it early.".to_string(),
            }),
            // Mercury's Treads
            3111 => Some(Breakpoint {
                name: "Mercury's Treads".to_string(),
                threat: ThreatLevel::Medium,
                advice: "Merc Treads - Tenacity + MR. CC duration reduced.".to_string(),
            }),
            // Plated Steelcaps
            3047 => Some(Breakpoint {
                name: "Plated Steelcaps".to_string(),
                threat: ThreatLevel::Medium,
                advice: "Steelcaps completed - auto-attack damage reduced 12%.".to_string(),
            }),
            // Wit's End
            3091 => Some(Breakpoint {
                name: "Wit's End".to_string(),
                threat: ThreatLevel::High,
                advice: "Wit's End completed - massive MR + on-hit magic damage.".to_string(),
            }),
            // Maw of Malmortius
            3156 => Some(Breakpoint {
                name: "Maw of Malmortius".to_string(),
                threat: ThreatLevel::High,
                advice: "Maw completed - magic shield at 30% HP. Burst through it.".to_string(),
            }),
            _ => None,
        }
    }

    pub fn reset(&mut self) {
        self.known_items.clear();
    }
}

struct Breakpoint {
    name: String,
    threat: ThreatLevel,
    advice: String,
}
