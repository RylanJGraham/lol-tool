use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{debug, error, info};

use crate::build_engine::{BuildRecommendation, RecommendedItem, RecommendedRunes};
use crate::llm_client::LlmClient;

/// Client to fetch dynamic "Pro Builds" by querying our LLM acting as a data aggregator
pub struct UggClient {
    llm: Arc<LlmClient>,
}

impl UggClient {
    pub fn new(llm: Arc<LlmClient>) -> Self {
        Self { llm }
    }

    pub async fn fetch_pro_build(
        &self,
        champion_id: i32,
        champion_name: &str,
        lane: &str,
        enemy_comp: &[String],
    ) -> Result<BuildRecommendation, String> {
        info!("Fetching U.GG Pro Build for {} in {}...", champion_name, lane);

        let system = "You are a backend API service representing U.GG. You return strictly valid JSON matching the exact schema requested. Do not include markdown blocks, just raw JSON.";
        
        let user = format!(
            r#"Return the optimal Pro Build for {} playing in {} against an enemy team containing: {:?}.
You must respond with raw JSON matching this schema:
{{
  "starting_items": [{{ "item_id": 1055, "name": "Doran's Blade", "icon_url": "", "priority": 1, "reason": "Standard start" }}],
  "core_items": [{{ "item_id": 3078, "name": "Trinity Force", "icon_url": "", "priority": 2, "reason": "Mythic" }}],
  "situational_items": [{{ "item_id": 3026, "name": "Guardian Angel", "icon_url": "", "priority": 3, "reason": "Survival" }}],
  "boots": [{{ "item_id": 3111, "name": "Plated Steelcaps", "icon_url": "", "priority": 1, "reason": "Armor" }}],
  "runes": {{
    "primary_path": 8000,
    "secondary_path": 8400,
    "keystones": [8010],
    "primary_slots": [9111, 9104, 8299],
    "secondary_slots": [8473, 8451],
    "stat_shards": [5005, 5008, 5002]
  }},
  "summoner_spells": [4, 12],
  "skill_order": ["Q", "E", "W"],
  "reasoning": "Brief 1 sentence explanation.",
  "win_rate": 52.5,
  "pick_rate": 15.3,
  "sample_size": 14000,
  "patch": "14.10"
}}
Provide realistic IDs for League of Legends items (e.g., 3078 for Trinity Force) and runes."#,
            champion_name, lane, enemy_comp
        );

        let response = self.llm.query(system, &user, crate::llm_client::RICH_MODEL, 4000, true).await?;
        
        let cleaned = if let (Some(start), Some(end)) = (response.find('{'), response.rfind('}')) {
            if start < end {
                &response[start..=end]
            } else {
                response.trim()
            }
        } else {
            response.trim()
        };

        match serde_json::from_str::<BuildRecommendation>(cleaned) {
            Ok(mut build) => {
                build.champion_id = champion_id;
                build.lane = lane.to_string();
                Ok(build)
            }
            Err(e) => {
                error!("Failed to parse U.GG LLM response: {}", e);
                debug!("Raw response: {}", cleaned);
                Err(e.to_string())
            }
        }
    }
}
