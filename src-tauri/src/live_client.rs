use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{debug, error, warn};

const LIVE_CLIENT_BASE: &str = "https://127.0.0.1:2999";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LiveGameData {
    pub active_player: ActivePlayer,
    pub all_players: Vec<LiveClientPlayer>,
    pub events: GameEvents,
    pub game_data: LiveClientGameData,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivePlayer {
    pub summoner_name: String,
    pub level: i32,
    pub gold: f64,
    pub cs: i32,
    pub kills: i32,
    pub deaths: i32,
    pub assists: i32,
    pub champion_stats: ChampionStats,
    pub abilities: Abilities,
    pub full_runes: FullRunes,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChampionStats {
    pub ability_power: f64,
    pub armor: f64,
    pub armor_penetration_flat: f64,
    pub armor_penetration_percent: f64,
    pub attack_damage: f64,
    pub attack_range: f64,
    pub attack_speed: f64,
    pub bonus_armor_penetration_percent: f64,
    pub bonus_magic_penetration_percent: f64,
    pub crit_chance: f64,
    pub crit_damage: f64,
    pub health: f64,
    pub health_max: f64,
    pub health_regen: f64,
    pub lifesteal: f64,
    pub magic_lethality: f64,
    pub magic_penetration_flat: f64,
    pub magic_penetration_percent: f64,
    pub magic_resist: f64,
    pub movement_speed: f64,
    pub omnivamp: f64,
    pub physical_lethality: f64,
    pub physical_vamp: f64,
    pub resource_max: f64,
    pub resource_regen: f64,
    pub resource_type: String,
    pub resource_value: f64,
    pub spell_vamp: f64,
    pub tenacity: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Abilities {
    #[serde(rename = "E")]
    pub e: Ability,
    #[serde(rename = "Q")]
    pub q: Ability,
    #[serde(rename = "R")]
    pub r: Ability,
    #[serde(rename = "W")]
    pub w: Ability,
    #[serde(rename = "Passive")]
    pub passive: Ability,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ability {
    pub ability_level: Option<i32>,
    pub display_name: String,
    pub id: Option<String>,
    pub raw_description: String,
    pub raw_display_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FullRunes {
    pub general_runes: Vec<Rune>,
    pub keystone: Rune,
    pub primary_rune_tree: RuneTree,
    pub secondary_rune_tree: RuneTree,
    pub stat_runes: Vec<StatRune>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rune {
    pub display_name: String,
    pub id: i32,
    pub raw_description: String,
    pub raw_display_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RuneTree {
    pub display_name: String,
    pub id: i32,
    pub raw_display_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StatRune {
    pub id: i32,
    pub raw_description: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LiveClientPlayer {
    pub champion_name: String,
    pub is_bot: bool,
    pub is_dead: bool,
    pub items: Vec<PlayerItem>,
    pub level: i32,
    pub position: String,
    pub raw_champion_name: String,
    pub respawn_timer: f64,
    pub runes: Runes,
    pub scores: Scores,
    pub skin_id: i32,
    pub summoner_name: String,
    pub summoner_spells: SummonerSpells,
    pub team: String,
    #[serde(default)]
    pub current_gold: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerItem {
    pub can_use: bool,
    pub consumable: bool,
    pub count: i32,
    pub display_name: String,
    pub item_id: i32,
    pub price: i32,
    pub raw_description: String,
    pub raw_display_name: String,
    pub slot: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Runes {
    pub keystone: Rune,
    pub primary_rune_tree: RuneTree,
    pub secondary_rune_tree: RuneTree,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scores {
    pub assists: i32,
    pub creep_score: i32,
    pub deaths: i32,
    pub kills: i32,
    pub ward_score: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SummonerSpells {
    #[serde(rename = "summonerSpellOne")]
    pub summoner_spell_one: SummonerSpell,
    #[serde(rename = "summonerSpellTwo")]
    pub summoner_spell_two: SummonerSpell,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SummonerSpell {
    pub display_name: String,
    pub raw_description: String,
    pub raw_display_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameEvents {
    pub events: Vec<GameEvent>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameEvent {
    #[serde(rename = "EventID")]
    pub event_id: i32,
    #[serde(rename = "EventName")]
    pub event_name: String,
    #[serde(rename = "EventTime")]
    pub event_time: f64,
    #[serde(flatten)]
    pub details: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LiveClientGameData {
    pub game_mode: String,
    pub game_time: f64,
    pub map_name: String,
    pub map_number: i32,
    pub map_terrain: String,
}

pub struct LiveClient {
    client: Client,
}

impl LiveClient {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(5))
            .danger_accept_invalid_certs(true) // Live Client uses self-signed cert
            .build()
            .expect("Failed to build HTTP client");

        Self { client }
    }

    pub async fn is_available(&self) -> bool {
        match self.client.get(format!("{}/liveclientdata/gamestats", LIVE_CLIENT_BASE)).send().await {
            Ok(resp) => resp.status().is_success(),
            Err(_) => false,
        }
    }

    pub async fn get_all_data(&self) -> Result<LiveGameData, Box<dyn std::error::Error + Send + Sync>> {
        let url = format!("{}/liveclientdata/allgamedata", LIVE_CLIENT_BASE);
        let resp = self.client.get(&url).send().await?;
        let data: LiveGameData = resp.json().await?;
        Ok(data)
    }

    pub async fn get_player_list(&self) -> Result<Vec<LiveClientPlayer>, Box<dyn std::error::Error + Send + Sync>> {
        let url = format!("{}/liveclientdata/playerlist", LIVE_CLIENT_BASE);
        let resp = self.client.get(&url).send().await?;
        let data: Vec<LiveClientPlayer> = resp.json().await?;
        Ok(data)
    }

    pub async fn get_active_player(&self) -> Result<ActivePlayer, Box<dyn std::error::Error + Send + Sync>> {
        let url = format!("{}/liveclientdata/activeplayer", LIVE_CLIENT_BASE);
        let resp = self.client.get(&url).send().await?;
        let data: ActivePlayer = resp.json().await?;
        Ok(data)
    }

    pub async fn get_game_stats(&self) -> Result<LiveClientGameData, Box<dyn std::error::Error + Send + Sync>> {
        let url = format!("{}/liveclientdata/gamestats", LIVE_CLIENT_BASE);
        let resp = self.client.get(&url).send().await?;
        let data: LiveClientGameData = resp.json().await?;
        Ok(data)
    }

    pub async fn get_event_data(&self) -> Result<GameEvents, Box<dyn std::error::Error + Send + Sync>> {
        let url = format!("{}/liveclientdata/eventdata", LIVE_CLIENT_BASE);
        let resp = self.client.get(&url).send().await?;
        let data: GameEvents = resp.json().await?;
        Ok(data)
    }

    /// Poll live client data at 1Hz during active games.
    /// This is the standard Riot-sanctioned way to get live game data.
    pub async fn poll_game_data(&self) -> Result<LiveGameData, Box<dyn std::error::Error + Send + Sync>> {
        self.get_all_data().await
    }
}
