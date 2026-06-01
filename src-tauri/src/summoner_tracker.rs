use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Tracks summoner spell cooldowns for all 10 players.
/// Accounts for runes (Cosmic Insight, Unsealed Spellbook) and items (Ionian Boots).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SummonerTracker {
    pub spells: HashMap<String, PlayerSummonerSpells>, // summoner_name -> spells
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerSummonerSpells {
    pub summoner_name: String,
    pub champion_id: i32,
    pub spell1: TrackedSpell,
    pub spell2: TrackedSpell,
    pub has_cosmic_insight: bool,
    pub has_ionian_boots: bool,
    pub has_unsealed_spellbook: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrackedSpell {
    pub spell_id: i32,
    pub name: String,
    pub base_cooldown: f64,
    pub used_at: Option<f64>, // game_time when used
    pub available_at: Option<f64>, // game_time when back up
}

impl SummonerTracker {
    pub fn new() -> Self {
        Self {
            spells: HashMap::new(),
        }
    }

    pub fn reset(&mut self) {
        self.spells.clear();
    }

    pub fn track_player(&mut self, name: &str, champion_id: i32, spell1_id: i32, spell2_id: i32, _game_time: f64) {
        let spell1_name = spell_id_to_name(spell1_id);
        let spell2_name = spell_id_to_name(spell2_id);
        let spell1_cd = base_cooldown(spell1_id);
        let spell2_cd = base_cooldown(spell2_id);

        self.spells.insert(
            name.to_string(),
            PlayerSummonerSpells {
                summoner_name: name.to_string(),
                champion_id,
                spell1: TrackedSpell {
                    spell_id: spell1_id,
                    name: spell1_name,
                    base_cooldown: spell1_cd,
                    used_at: None,
                    available_at: None,
                },
                spell2: TrackedSpell {
                    spell_id: spell2_id,
                    name: spell2_name,
                    base_cooldown: spell2_cd,
                    used_at: None,
                    available_at: None,
                },
                has_cosmic_insight: false, // Would detect from runes
                has_ionian_boots: false,   // Would detect from items
                has_unsealed_spellbook: false,
            },
        );
    }

    pub fn mark_spell_used(&mut self, name: &str, spell_id: i32, game_time: f64) {
        let reduction = self.spells.get(name).map(|p| Self::calculate_reduction(p)).unwrap_or(0.0);
        if let Some(player) = self.spells.get_mut(name) {
            if player.spell1.spell_id == spell_id {
                let cd = player.spell1.base_cooldown * (1.0 - reduction);
                player.spell1.used_at = Some(game_time);
                player.spell1.available_at = Some(game_time + cd);
            } else if player.spell2.spell_id == spell_id {
                let cd = player.spell2.base_cooldown * (1.0 - reduction);
                player.spell2.used_at = Some(game_time);
                player.spell2.available_at = Some(game_time + cd);
            }
        }
    }

    pub fn get_remaining_cooldown(&self, name: &str, spell_id: i32, current_game_time: f64) -> Option<f64> {
        let player = self.spells.get(name)?;
        let spell = if player.spell1.spell_id == spell_id {
            &player.spell1
        } else if player.spell2.spell_id == spell_id {
            &player.spell2
        } else {
            return None;
        };

        match spell.available_at {
            Some(available) => {
                let remaining = available - current_game_time;
                if remaining > 0.0 {
                    Some(remaining)
                } else {
                    None // Available now
                }
            }
            None => None, // Never used
        }
    }

    pub fn is_available(&self, name: &str, spell_id: i32, current_game_time: f64) -> bool {
        self.get_remaining_cooldown(name, spell_id, current_game_time).is_none()
    }

    pub fn get_enemy_flash_status(&self, current_game_time: f64) -> Vec<FlashStatus> {
        let mut statuses = Vec::new();

        for (name, player) in &self.spells {
            // Check both spells for Flash (id 4)
            for spell in [&player.spell1, &player.spell2] {
                if spell.spell_id == 4 {
                    let remaining = self.get_remaining_cooldown(name, 4, current_game_time);
                    statuses.push(FlashStatus {
                        champion_id: player.champion_id,
                        summoner_name: name.clone(),
                        available: remaining.is_none(),
                        cooldown_remaining: remaining.unwrap_or(0.0),
                        total_cooldown: spell.base_cooldown,
                    });
                }
            }
        }

        statuses
    }

    pub fn get_enemy_tp_status(&self, current_game_time: f64) -> Vec<TPStatus> {
        let mut statuses = Vec::new();

        for (name, player) in &self.spells {
            for spell in [&player.spell1, &player.spell2] {
                if spell.spell_id == 12 {
                    let remaining = self.get_remaining_cooldown(name, 12, current_game_time);
                    statuses.push(TPStatus {
                        champion_id: player.champion_id,
                        summoner_name: name.clone(),
                        available: remaining.is_none(),
                        cooldown_remaining: remaining.unwrap_or(0.0),
                        total_cooldown: spell.base_cooldown,
                    });
                }
            }
        }

        statuses
    }

    fn calculate_reduction(player: &PlayerSummonerSpells) -> f64 {
        let mut reduction = 0.0;
        if player.has_cosmic_insight {
            reduction += 0.18; // Cosmic Insight = 18% summoner spell CDR
        }
        if player.has_ionian_boots {
            reduction += 0.12; // Ionian Boots = 12% summoner spell CDR
        }
        if player.has_unsealed_spellbook {
            reduction += 0.25; // Unsealed Spellbook = 25% summoner spell CDR
        }
        reduction
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FlashStatus {
    pub champion_id: i32,
    pub summoner_name: String,
    pub available: bool,
    pub cooldown_remaining: f64,
    pub total_cooldown: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TPStatus {
    pub champion_id: i32,
    pub summoner_name: String,
    pub available: bool,
    pub cooldown_remaining: f64,
    pub total_cooldown: f64,
}

fn spell_id_to_name(id: i32) -> String {
    match id {
        4 => "Flash".to_string(),
        14 => "Ignite".to_string(),
        12 => "Teleport".to_string(),
        3 => "Exhaust".to_string(),
        7 => "Heal".to_string(),
        6 => "Ghost".to_string(),
        21 => "Barrier".to_string(),
        11 => "Smite".to_string(),
        1 => "Cleanse".to_string(),
        _ => "Unknown".to_string(),
    }
}

fn base_cooldown(id: i32) -> f64 {
    match id {
        4 => 300.0,   // Flash
        14 => 180.0,  // Ignite
        12 => 360.0,  // Teleport
        3 => 210.0,   // Exhaust
        7 => 240.0,   // Heal
        6 => 210.0,   // Ghost
        21 => 180.0,  // Barrier
        11 => 90.0,   // Smite
        1 => 210.0,   // Cleanse
        _ => 300.0,
    }
}
