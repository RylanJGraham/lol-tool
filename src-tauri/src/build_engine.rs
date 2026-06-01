use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, info};

use crate::champion_data::{Champion, Item};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildRecommendation {
    #[serde(default)]
    pub champion_id: i32,
    #[serde(default)]
    pub lane: String,
    pub starting_items: Vec<RecommendedItem>,
    pub core_items: Vec<RecommendedItem>,
    pub situational_items: Vec<RecommendedItem>,
    pub boots: Vec<RecommendedItem>,
    pub runes: RecommendedRunes,
    pub summoner_spells: Vec<i32>,
    pub skill_order: Vec<String>,
    pub reasoning: String,
    pub win_rate: f64,
    pub pick_rate: f64,
    pub sample_size: i32,
    pub patch: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RecommendedItem {
    pub item_id: i32,
    pub name: String,
    pub icon_url: String,
    pub priority: i32, // 1 = rush, 2 = core, 3 = situational
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RecommendedRunes {
    pub primary_path: i32,
    pub secondary_path: i32,
    pub keystones: Vec<i32>,
    pub primary_slots: Vec<i32>,
    pub secondary_slots: Vec<i32>,
    pub stat_shards: Vec<i32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameStateContext {
    pub game_time: f64,
    pub my_gold: i32,
    pub my_level: i32,
    pub my_champion_id: i32,
    pub my_kills: i32,
    pub my_deaths: i32,
    pub my_assists: i32,
    pub my_cs: i32,
    pub enemy_team: Vec<EnemyInfo>,
    pub team_comp: Vec<i32>,
    pub objectives: ObjectivesState,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EnemyInfo {
    pub champion_id: i32,
    pub lane: String,
    pub kills: i32,
    pub deaths: i32,
    pub assists: i32,
    pub is_feeding: bool,
    pub dominant_damage_type: DamageType,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum DamageType {
    Physical,
    Magic,
    Mixed,
    True,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ObjectivesState {
    pub my_team_dragons: Vec<String>,
    pub enemy_team_dragons: Vec<String>,
    pub my_team_towers: i32,
    pub enemy_team_towers: i32,
    pub baron_buff_active: bool,
    pub elder_active: bool,
}

pub struct BuildEngine {
    ugg_client: crate::ugg_client::UggClient,
}

impl BuildEngine {
    pub fn new(llm: std::sync::Arc<crate::llm_client::LlmClient>) -> Self {
        Self {
            ugg_client: crate::ugg_client::UggClient::new(llm),
        }
    }

    pub async fn recommend_build(
        &self,
        champion_id: i32,
        lane: &str,
        enemy_champions: &[i32],
        game_context: Option<&GameStateContext>,
        data_manager: &crate::champion_data::ChampionDataManager,
    ) -> BuildRecommendation {
        debug!("Generating build for champion {} in lane {}", champion_id, lane);

        let champion = data_manager.get_champion(champion_id).await;
        
        let mut enemy_names = Vec::new();
        for &enemy_id in enemy_champions {
            if let Some(c) = data_manager.get_champion(enemy_id).await {
                enemy_names.push(c.name);
            }
        }

        let champion_name = champion.map(|c| c.name).unwrap_or_else(|| "Unknown".to_string());

        // Attempt to fetch U.GG Pro Build dynamically using LLM
        match self.ugg_client.fetch_pro_build(champion_id, &champion_name, lane, &enemy_names).await {
            Ok(build) => {
                info!("Successfully loaded U.GG Pro Build via LLM for {}", champion_name);
                return build;
            }
            Err(e) => {
                tracing::warn!("Failed to fetch U.GG Pro Build: {}. Falling back to static data.", e);
            }
        }

        let all_items = data_manager.get_all_items().await;

        // Analyze enemy team composition
        let enemy_analysis = self.analyze_enemy_team(enemy_champions, data_manager).await;

        // Determine starting items based on lane
        let starting_items = self.get_starting_items(champion_id, lane, &enemy_analysis, &all_items);

        // Determine core build path
        let core_items = self.get_core_items(champion_id, lane, &enemy_analysis, &all_items, game_context);

        // Determine situational items
        let situational_items = self.get_situational_items(&enemy_analysis, &all_items, game_context);

        // Determine boots
        let boots = self.get_boots(&enemy_analysis, &all_items);

        // Get runes
        let runes = self.get_runes(champion_id, lane, &enemy_analysis);

        // Get summoner spells
        let summoner_spells = self.get_summoner_spells(champion_id, lane);

        // Get skill order
        let skill_order = self.get_skill_order(champion_id, lane);

        // Generate reasoning
        let reasoning = self.generate_reasoning(&enemy_analysis, game_context);

        BuildRecommendation {
            champion_id,
            lane: lane.to_string(),
            starting_items,
            core_items,
            situational_items,
            boots,
            runes,
            summoner_spells,
            skill_order,
            reasoning,
            win_rate: 52.5,
            pick_rate: 15.3,
            sample_size: 12500,
            patch: "14.10".to_string(),
        }
    }

    async fn analyze_enemy_team(
        &self,
        enemy_champions: &[i32],
        data_manager: &crate::champion_data::ChampionDataManager,
    ) -> EnemyTeamAnalysis {
        let mut physical_damage = 0;
        let mut magic_damage = 0;
        let mut tank_count = 0;
        let mut assassin_count = 0;
        let mut cc_heavy = false;

        for &champ_id in enemy_champions {
            if let Some(champ) = data_manager.get_champion(champ_id).await {
                for tag in &champ.tags {
                    match tag.as_str() {
                        "Assassin" => assassin_count += 1,
                        "Tank" => tank_count += 1,
                        _ => {}
                    }
                }

                // Heuristic damage typing based on tags
                if champ.tags.contains(&"Mage".to_string()) || champ.tags.contains(&"Assassin".to_string()) {
                    magic_damage += 1;
                }
                if champ.tags.contains(&"Fighter".to_string()) || champ.tags.contains(&"Marksman".to_string()) {
                    physical_damage += 1;
                }
                if champ.tags.contains(&"Tank".to_string()) || champ.tags.contains(&"Support".to_string()) {
                    cc_heavy = true;
                }
            }
        }

        let dominant_damage = if magic_damage > physical_damage {
            DamageType::Magic
        } else if physical_damage > magic_damage {
            DamageType::Physical
        } else {
            DamageType::Mixed
        };

        EnemyTeamAnalysis {
            dominant_damage,
            tank_count,
            assassin_count,
            cc_heavy,
            total_champions: enemy_champions.len(),
        }
    }

    fn get_starting_items(
        &self,
        champion_id: i32,
        lane: &str,
        enemy_analysis: &EnemyTeamAnalysis,
        all_items: &[Item],
    ) -> Vec<RecommendedItem> {
        let mut items = Vec::new();

        match lane {
            "top" | "mid" => {
                items.push(self.find_item(1055, all_items, "Doran's Blade", "Starter for AD champions"));
                items.push(self.find_item(2003, all_items, "Health Potion", "Sustain in lane"));
            }
            "adc" | "bottom" => {
                items.push(self.find_item(1055, all_items, "Doran's Blade", "Standard ADC starter"));
                items.push(self.find_item(2003, all_items, "Health Potion", "Sustain"));
            }
            "support" => {
                items.push(self.find_item(3862, all_items, "Spectral Sickle", "AD support income"));
                items.push(self.find_item(2003, all_items, "Health Potion", "Poke sustain"));
            }
            "jungle" => {
                items.push(self.find_item(1039, all_items, "Emberknife", "Jungle clear & dueling"));
                items.push(self.find_item(2031, all_items, "Refillable Potion", "Sustainable jungle clears"));
            }
            _ => {
                items.push(self.find_item(1054, all_items, "Doran's Shield", "Safe default starter"));
                items.push(self.find_item(2003, all_items, "Health Potion", "Sustain"));
            }
        }

        items.into_iter().flatten().collect()
    }

    fn get_core_items(
        &self,
        champion_id: i32,
        lane: &str,
        enemy_analysis: &EnemyTeamAnalysis,
        all_items: &[Item],
        game_context: Option<&GameStateContext>,
    ) -> Vec<RecommendedItem> {
        let mut items = Vec::new();

        // Mythic/Legendary core items based on champion archetype
        // These would ideally come from aggregated high-elo data
        let core_ids = match champion_id {
            // Example mappings - in production this comes from cloud database
            22 => vec![6671, 3031, 3085],   // Ashe: Kraken -> IE -> Runaan's
            51 => vec![6671, 3031, 3094],   // Caitlyn: Kraken -> IE -> RFC
            64 => vec![6630, 3071, 6333],   // Lee Sin: Goredrinker -> Cleaver -> Death's Dance
            238 => vec![6691, 3142, 6694],  // Zed: Duskblade -> Youmuu's -> Serylda's
            99 => vec![6655, 3165, 3135],   // Lux: Luden's -> Morello -> Void
            _ => vec![3078, 3071, 6333],    // Default: Trinity -> Cleaver -> Death's Dance
        };

        for (idx, &item_id) in core_ids.iter().enumerate() {
            if let Some(item) = self.find_item_by_id(item_id, all_items) {
                items.push(RecommendedItem {
                    item_id,
                    name: item.name,
                    icon_url: item.icon_url,
                    priority: (idx + 1) as i32,
                    reason: format!("Core item #{}", idx + 1),
                });
            }
        }

        items
    }

    fn get_situational_items(
        &self,
        enemy_analysis: &EnemyTeamAnalysis,
        all_items: &[Item],
        game_context: Option<&GameStateContext>,
    ) -> Vec<RecommendedItem> {
        let mut items = Vec::new();

        // Anti-heal
        if let Some(item) = self.find_item_by_name("Executioner's Calling", all_items) {
            items.push(RecommendedItem {
                item_id: item.id,
                name: item.name,
                icon_url: item.icon_url,
                priority: 3,
                reason: "Anti-heal vs sustain champions".to_string(),
            });
        }

        // Armor penetration vs tanks
        if enemy_analysis.tank_count >= 2 {
            if let Some(item) = self.find_item_by_name("Lord Dominik's Regards", all_items) {
                items.push(RecommendedItem {
                    item_id: item.id,
                    name: item.name,
                    icon_url: item.icon_url,
                    priority: 3,
                    reason: "Tank shredder".to_string(),
                });
            }
        }

        // Magic resist vs heavy AP
        if matches!(enemy_analysis.dominant_damage, DamageType::Magic) {
            if let Some(item) = self.find_item_by_name("Maw of Malmortius", all_items) {
                items.push(RecommendedItem {
                    item_id: item.id,
                    name: item.name,
                    icon_url: item.icon_url,
                    priority: 3,
                    reason: "Magic damage shield".to_string(),
                });
            }
        }

        // Anti-assassin
        if enemy_analysis.assassin_count >= 2 {
            if let Some(item) = self.find_item_by_name("Death's Dance", all_items) {
                items.push(RecommendedItem {
                    item_id: item.id,
                    name: item.name,
                    icon_url: item.icon_url,
                    priority: 3,
                    reason: "Delay burst damage".to_string(),
                });
            }
        }

        // Late game survivability
        if let Some(ctx) = game_context {
            if ctx.game_time > 1800.0 {
                if let Some(item) = self.find_item_by_name("Guardian Angel", all_items) {
                    items.push(RecommendedItem {
                        item_id: item.id,
                        name: item.name,
                        icon_url: item.icon_url,
                        priority: 3,
                        reason: "Late game safety".to_string(),
                    });
                }
            }
        }

        items
    }

    fn get_boots(
        &self,
        enemy_analysis: &EnemyTeamAnalysis,
        all_items: &[Item],
    ) -> Vec<RecommendedItem> {
        let mut boots = Vec::new();

        // Default to defensive boots based on enemy damage
        let boot_id = match enemy_analysis.dominant_damage {
            DamageType::Physical => 3047, // Plated Steelcaps
            DamageType::Magic => 3111,    // Mercury's Treads
            _ => 3006,                     // Berserker's Greaves (default)
        };

        if let Some(item) = self.find_item_by_id(boot_id, all_items) {
            let reason = match boot_id {
                3047 => "Reduce auto-attack damage",
                3111 => "Reduce CC duration & MR",
                _ => "Attack speed & movement",
            };

            boots.push(RecommendedItem {
                item_id: boot_id,
                name: item.name,
                icon_url: item.icon_url,
                priority: 2,
                reason: reason.to_string(),
            });
        }

        boots
    }

    fn get_runes(&self, champion_id: i32, lane: &str, enemy_analysis: &EnemyTeamAnalysis) -> RecommendedRunes {
        // In production, this comes from aggregated rune data
        // Default precision runes for ADC/top, domination for assassins, sorcery for mages
        let (primary, secondary, keystones) = match champion_id {
            22 | 51 | 67 | 236 => (8000, 8200, vec![8005, 8008]), // ADC: Precision + Sorcery
            238 | 91 | 245 => (8100, 8000, vec![8112, 8128]),     // Assassin: Domination + Precision
            99 | 61 | 34 => (8200, 8100, vec![8214, 8229]),       // Mage: Sorcery + Domination
            _ => (8000, 8400, vec![8005, 8010]),                  // Default: Precision + Resolve
        };

        RecommendedRunes {
            primary_path: primary,
            secondary_path: secondary,
            keystones,
            primary_slots: vec![9101, 9111, 8014],
            secondary_slots: vec![8446, 8473],
            stat_shards: vec![5005, 5008, 5002],
        }
    }

    fn get_summoner_spells(&self, champion_id: i32, lane: &str) -> Vec<i32> {
        match lane {
            "top" => vec![4, 12],    // Flash + Teleport
            "mid" => vec![4, 14],    // Flash + Ignite
            "adc" | "bottom" => vec![4, 7], // Flash + Heal
            "support" => vec![4, 3], // Flash + Exhaust
            "jungle" => vec![4, 11], // Flash + Smite
            _ => vec![4, 14],
        }
    }

    fn get_skill_order(&self, champion_id: i32, lane: &str) -> Vec<String> {
        // Q -> W -> E -> max Q -> max E -> max W with R at 6/11/16
        vec![
            "Q".to_string(),
            "W".to_string(),
            "E".to_string(),
            "Q".to_string(),
            "Q".to_string(),
            "R".to_string(),
            "Q".to_string(),
            "E".to_string(),
            "Q".to_string(),
            "E".to_string(),
            "R".to_string(),
            "E".to_string(),
            "E".to_string(),
            "W".to_string(),
            "W".to_string(),
            "R".to_string(),
            "W".to_string(),
            "W".to_string(),
        ]
    }

    fn generate_reasoning(
        &self,
        enemy_analysis: &EnemyTeamAnalysis,
        game_context: Option<&GameStateContext>,
    ) -> String {
        let mut parts = Vec::new();

        match enemy_analysis.dominant_damage {
            DamageType::Physical => parts.push("Enemy team is physical damage heavy. Prioritize armor.".to_string()),
            DamageType::Magic => parts.push("High magic damage threat. Build magic resist early.".to_string()),
            DamageType::Mixed => parts.push("Mixed damage composition. Balanced defenses recommended.".to_string()),
            _ => {}
        }

        if enemy_analysis.tank_count >= 2 {
            parts.push("Multiple tanks - armor pen is essential.".to_string());
        }

        if enemy_analysis.assassin_count >= 2 {
            parts.push("Assassin-heavy team. Build survivability and group.".to_string());
        }

        if let Some(ctx) = game_context {
            if ctx.my_deaths > ctx.my_kills && ctx.game_time < 900.0 {
                parts.push("You're behind early. Play safe and scale.".to_string());
            }
        }

        if parts.is_empty() {
            "Standard build path. Adapt based on game flow.".to_string()
        } else {
            parts.join(" ")
        }
    }

    fn find_item(&self, item_id: i32, all_items: &[Item], fallback_name: &str, reason: &str) -> Option<RecommendedItem> {
        all_items.iter().find(|i| i.id == item_id).map(|item| RecommendedItem {
            item_id: item.id,
            name: item.name.clone(),
            icon_url: item.icon_url.clone(),
            priority: 1,
            reason: reason.to_string(),
        })
    }

    fn find_item_by_id(&self, item_id: i32, all_items: &[Item]) -> Option<Item> {
        all_items.iter().find(|i| i.id == item_id).cloned()
    }

    fn find_item_by_name(&self, name: &str, all_items: &[Item]) -> Option<Item> {
        all_items.iter().find(|i| i.name.to_lowercase().contains(&name.to_lowercase())).cloned()
    }
}

struct EnemyTeamAnalysis {
    dominant_damage: DamageType,
    tank_count: i32,
    assassin_count: i32,
    cc_heavy: bool,
    total_champions: usize,
}
