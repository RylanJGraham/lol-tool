use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{debug, error, info, warn};

pub const FAST_MODEL: &str = "google/gemini-3.5-flash";
pub const RICH_MODEL: &str = "google/gemini-3.5-flash";

/// An AI-generated insight card shown on the overlay
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LlmInsight {
    pub id: String,
    pub event_type: String,
    pub title: String,
    pub message: String,
    pub urgency: String, // "info" | "warning" | "danger" | "critical"
    pub icon: String,
    pub game_time: f64,
    pub created_at_wall: u64, // Unix timestamp seconds
    pub ttl_secs: u64,        // How long to show it
}

impl Default for LlmInsight {
    fn default() -> Self {
        Self {
            id: String::new(),
            event_type: String::new(),
            title: String::new(),
            message: String::new(),
            urgency: "info".to_string(),
            icon: "💡".to_string(),
            game_time: 0.0,
            created_at_wall: 0,
            ttl_secs: 12,
        }
    }
}

#[derive(Serialize)]
struct ResponseFormat {
    #[serde(rename = "type")]
    format_type: String,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_completion_tokens: Option<u32>,
    temperature: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<ResponseFormat>,
}

#[derive(Serialize, Clone)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatContent,
}

#[derive(Deserialize)]
struct ChatContent {
    content: String,
}

pub struct LlmClient {
    client: Client,
    api_key: String,
}

impl LlmClient {
    pub fn new(api_key: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(12))
            .build()
            .unwrap_or_else(|_| Client::new());
        Self { client, api_key }
    }

    pub fn is_configured(&self) -> bool {
        !self.api_key.is_empty()
            && !self.api_key.starts_with("your-key")
            && self.api_key.len() > 20
    }

    /// Core async query — sends to OpenRouter and returns response text
    pub async fn query(&self, system: &str, user: &str, model: &str, max_tokens: u32, json_mode: bool) -> Result<String, String> {
        if !self.is_configured() {
            return Err("OpenRouter key not configured".to_string());
        }

        let response_format = if json_mode {
            Some(ResponseFormat {
                format_type: "json_object".to_string(),
            })
        } else {
            None
        };

        // Combine system instructions and user prompt for maximum reliability on all OpenRouter providers
        let combined_user = if system.is_empty() {
            user.to_string()
        } else {
            format!("System Instructions:\n{}\n\nUser Input:\n{}", system, user)
        };

        let request = ChatRequest {
            model,
            messages: vec![
                ChatMessage { role: "system".to_string(), content: system.to_string() },
                ChatMessage { role: "user".to_string(), content: combined_user },
            ],
            max_tokens: Some(max_tokens),
            max_completion_tokens: Some(max_tokens),
            temperature: 0.65,
            response_format,
        };

        let resp = self
            .client
            .post("https://openrouter.ai/api/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .header("HTTP-Referer", "https://nexus-overlay.gg")
            .header("X-Title", "Nexus Overlay")
            .json(&request)
            .timeout(Duration::from_secs(15))
            .send()
            .await
            .map_err(|e| format!("HTTP error: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(300).collect();
            return Err(format!("API {status}: {snippet}"));
        }

        let chat: ChatResponse = resp
            .json()
            .await
            .map_err(|e| format!("Parse error: {e}"))?;

        chat.choices
            .into_iter()
            .next()
            .map(|c| c.message.content.trim().to_string())
            .ok_or_else(|| "Empty response".to_string())
    }

    // ─── Specific insight builders ──────────────────────────────────────────

    pub async fn insight_enemy_item(
        &self,
        enemy_name: &str,
        enemy_champ: i32,
        item_name: &str,
        my_champ: i32,
        my_gold: i32,
        game_time: f64,
    ) -> Result<String, String> {
        let system = "You are a Challenger-tier League of Legends coach giving live in-game advice. \
                      Respond in exactly 1-2 sentences. Be extremely direct and specific. No filler.";
        let user = format!(
            "Game time {:.0}s. {} (champion ID {}) just completed {}. \
             I'm playing champion ID {} with {}g. What should I do RIGHT NOW?",
            game_time, enemy_name, enemy_champ, item_name, my_champ, my_gold
        );
        self.query(system, &user, FAST_MODEL, 160, false).await
    }

    pub async fn insight_cannon_wave(
        &self,
        my_champ: i32,
        enemy_champ: i32,
        wave_state: &str,
        my_gold: i32,
        game_time: f64,
    ) -> Result<String, String> {
        let system = "You are a Challenger-tier LoL coach. Give decisive wave management advice. \
                      1-2 sentences. Tell them exactly: crash/freeze/slow push and whether to back.";
        let user = format!(
            "Cannon wave arriving at {:.0}s. I'm champ {} vs champ {}. \
             Wave state: {}. I have {}g. Optimal play?",
            game_time, my_champ, enemy_champ, wave_state, my_gold
        );
        self.query(system, &user, FAST_MODEL, 160, false).await
    }

    pub async fn insight_flash_used(
        &self,
        enemy_name: &str,
        enemy_champ: i32,
        my_champ: i32,
        game_time: f64,
        nearby_obj: Option<&str>,
    ) -> Result<String, String> {
        let system = "You are a Challenger-tier LoL coach. An enemy just burned Flash. \
                      Tell me how to exploit this IMMEDIATELY. 1-2 sentences max.";
        let obj_ctx = nearby_obj
            .map(|o| format!(" {} is nearby.", o))
            .unwrap_or_default();
        let user = format!(
            "At {:.0}s: {} (champ {}) burned Flash. I'm champ {}.{} How do I punish this?",
            game_time, enemy_name, enemy_champ, my_champ, obj_ctx
        );
        self.query(system, &user, FAST_MODEL, 160, false).await
    }

    pub async fn insight_level_up(
        &self,
        my_champ: i32,
        my_level: i32,
        enemy_champ: i32,
        enemy_level: i32,
        my_hp_pct: f64,
        enemy_hp_pct: f64,
        game_time: f64,
    ) -> Result<String, String> {
        let system = "You are a Challenger LoL coach. A player just hit a key level. \
                      Decide: all-in, trade, or play safe? 1-2 sentences. Be decisive.";
        let user = format!(
            "At {:.0}s I (champ {}) hit level {}. Enemy (champ {}) is level {}. \
             My HP: {:.0}%, their HP: {:.0}%. Should I engage?",
            game_time, my_champ, my_level, enemy_champ, enemy_level,
            my_hp_pct * 100.0, enemy_hp_pct * 100.0
        );
        self.query(system, &user, FAST_MODEL, 160, false).await
    }

    pub async fn insight_objective(
        &self,
        objective: &str,
        time_until: f64,
        my_champ: i32,
        team_gold_diff: i32,
        game_time: f64,
    ) -> Result<String, String> {
        let system = "You are a Challenger LoL coach giving objective setup advice. \
                      1-2 sentences. Tell them exactly what to do right now.";
        let user = format!(
            "At {:.0}s: {} spawning in {:.0}s. I'm champ {}. Team gold diff: {:+}g. Priority?",
            game_time, objective, time_until, my_champ, team_gold_diff
        );
        self.query(system, &user, FAST_MODEL, 160, false).await
    }

    pub async fn insight_shop(
        &self,
        my_champ: i32,
        my_gold: i32,
        my_items: &[i32],
        enemy_champ: i32,
        enemy_items: &[i32],
        game_time: f64,
    ) -> Result<String, String> {
        let system = "You are a Challenger LoL coach advising on item purchases. \
                      Recommend the single best buy. 1-2 sentences, be specific.";
        let user = format!(
            "At {:.0}s I'm champ {} in base with {}g. My items: {:?}. \
             Enemy champ {} has: {:?}. Best purchase?",
            game_time, my_champ, my_gold, my_items, enemy_champ, enemy_items
        );
        self.query(system, &user, FAST_MODEL, 160, false).await
    }

    pub async fn insight_draft(
        &self,
        my_team: &[crate::state_manager::TeamMember],
        enemy_team: &[crate::state_manager::TeamMember],
        my_champ_id: i32,
    ) -> Result<crate::state_manager::DraftAnalysis, String> {
        let mut allies_str = String::new();
        for p in my_team {
            let champ_name = crate::champion_data::get_champion_name(p.champion_id);
            let state_str = if p.is_locked_in { "Locked In" } else { "Hovering" };
            let role_str = if p.lane.is_empty() { "Any" } else { &p.lane };
            allies_str.push_str(&format!(
                "- Summoner: {}, Champion: {} (ID: {}), Role: {}, State: {}\n",
                p.summoner_name, champ_name, p.champion_id, role_str, state_str
            ));
        }

        let mut enemies_str = String::new();
        for p in enemy_team {
            let champ_name = crate::champion_data::get_champion_name(p.champion_id);
            let state_str = if p.is_locked_in { "Locked In" } else { "Hovering" };
            let role_str = if p.lane.is_empty() { "Any" } else { &p.lane };
            enemies_str.push_str(&format!(
                "- Summoner: {}, Champion: {} (ID: {}), Role: {}, State: {}\n",
                p.summoner_name, champ_name, p.champion_id, role_str, state_str
            ));
        }

        let my_champ_id_str = my_champ_id.to_string();

        let system = format!("You are a Challenger League of Legends coach reviewing a live draft. \
                      Analyze the compositions, synergy, counter match-ups, and individual picks. \
                      For the user's hovered champion, give advice on whether it's a good selection or what they should pivot to. \
                      Output ONLY valid JSON matching this exact schema: \
                      {{ \
                        \"overall_advice\": \"Overall team composition advice, win conditions, and match-up overview.\", \
                        \"team_tags\": [\"AP Heavy\", \"No Frontline\", \"Wombo Combo\", \"Poke Comp\"], \
                        \"enemy_tags\": [\"Triple AD\", \"Engage Heavy\", \"Scale Comp\"], \
                        \"champion_analysis\": {{ \
                           \"{}\": {{ \
                              \"damage_type\": \"Magic\", \
                              \"scaling\": \"Mid Game\", \
                              \"key_info\": [\"Strong burst but vulnerable to crowd control.\", \"Synergizes well with Lee Sin's early ganks.\"] \
                           }} \
                        }} \
                      }} \
                      The ONLY key in champion_analysis MUST be the user's champion ID ({}). Do not include any other champions. Do not include markdown formatting or backticks. Return only raw JSON.",
                      my_champ_id_str, my_champ_id_str);

        let user = format!(
            "Analyze the draft composition.\n\nAllies:\n{}\nEnemies:\n{}",
            allies_str, enemies_str
        );

        info!("🔮 Sending draft analysis query to OpenRouter (model: {}, max_tokens: 4000)...", RICH_MODEL);
        let resp = self.query(&system, &user, RICH_MODEL, 4000, true).await?;
        info!("🔮 Received response from OpenRouter: {} chars", resp.len());
        
        let cleaned = if let (Some(start), Some(end)) = (resp.find('{'), resp.rfind('}')) {
            if start < end {
                &resp[start..=end]
            } else {
                resp.trim()
            }
        } else {
            resp.trim()
        };
        let analysis: crate::state_manager::DraftAnalysis = serde_json::from_str(cleaned)
            .map_err(|e| {
                error!("❌ Failed to parse JSON draft analysis. Error: {}. Response: {}", e, resp);
                format!("Failed to parse JSON draft analysis: {e}")
            })?;
            
        Ok(analysis)
    }
}

/// Build a new LlmInsight with wall-clock creation time
pub fn make_insight(
    event_type: &str,
    title: &str,
    message: &str,
    urgency: &str,
    icon: &str,
    game_time: f64,
    ttl_secs: u64,
) -> LlmInsight {
    let created_at_wall = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    LlmInsight {
        id: format!("{}_{}_{}", event_type, created_at_wall, (game_time as u64) % 9999),
        event_type: event_type.to_string(),
        title: title.to_string(),
        message: message.to_string(),
        urgency: urgency.to_string(),
        icon: icon.to_string(),
        game_time,
        created_at_wall,
        ttl_secs,
    }
}
