use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

const RIOT_API_BASE: &str = "https://{region}.api.riotgames.com";
const DATA_DRAGON_BASE: &str = "https://ddragon.leagueoflegends.com";
const CACHE_TTL_SECS: u64 = 300;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Summoner {
    pub id: String,
    pub account_id: String,
    pub puuid: String,
    pub name: String,
    pub profile_icon_id: i32,
    pub revision_date: i64,
    pub summoner_level: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MatchInfo {
    pub match_id: String,
    pub game_duration: i64,
    pub game_version: String,
    pub participants: Vec<MatchParticipant>,
    pub teams: Vec<MatchTeam>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MatchParticipant {
    pub puuid: String,
    pub summoner_name: String,
    pub champion_id: i32,
    pub team_id: i32,
    pub win: bool,
    pub kills: i32,
    pub deaths: i32,
    pub assists: i32,
    pub cs: i32,
    pub gold_earned: i32,
    pub damage_to_champions: i32,
    pub wards_placed: i32,
    pub item0: i32,
    pub item1: i32,
    pub item2: i32,
    pub item3: i32,
    pub item4: i32,
    pub item5: i32,
    pub item6: i32,
    pub primary_rune: i32,
    pub secondary_rune: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MatchTeam {
    pub team_id: i32,
    pub win: bool,
    pub baron_kills: i32,
    pub dragon_kills: i32,
    pub tower_kills: i32,
    pub inhibitor_kills: i32,
    pub rift_herald_kills: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChampionMastery {
    pub champion_id: i64,
    pub champion_level: i32,
    pub champion_points: i64,
    pub last_play_time: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LiveGameParticipant {
    pub summoner_id: String,
    pub summoner_name: String,
    pub champion_id: i32,
    pub team_id: i32,
    pub spell1_id: i32,
    pub spell2_id: i32,
    pub perks: LiveGamePerks,
    pub stats: HashMap<String, serde_json::Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LiveGamePerks {
    pub perk_ids: Vec<i32>,
    pub perk_style: i32,
    pub perk_sub_style: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LiveGameInfo {
    pub game_id: i64,
    pub game_mode: String,
    pub game_type: String,
    pub map_id: i32,
    pub participants: Vec<LiveGameParticipant>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DataDragonChampion {
    pub id: String,
    pub key: String,
    pub name: String,
    pub title: String,
    pub blurb: String,
    pub info: ChampionInfo,
    pub image: ChampionImage,
    pub tags: Vec<String>,
    pub partype: String,
    pub stats: HashMap<String, f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChampionInfo {
    pub attack: i32,
    pub defense: i32,
    pub magic: i32,
    pub difficulty: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChampionImage {
    pub full: String,
    pub sprite: String,
    pub group: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DataDragonItem {
    pub name: String,
    pub description: String,
    pub plaintext: String,
    pub gold: ItemGold,
    pub tags: Vec<String>,
    pub maps: HashMap<String, bool>,
    pub stats: HashMap<String, f64>,
    #[serde(default)]
    pub from: Option<Vec<String>>,
    #[serde(default)]
    pub into: Option<Vec<String>>,
    #[serde(default)]
    pub depth: Option<i32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ItemGold {
    pub base: i32,
    pub total: i32,
    pub sell: i32,
    pub purchasable: bool,
}

struct CacheEntry<T> {
    data: T,
    timestamp: Instant,
}

pub struct RiotApiClient {
    client: Client,
    api_key: String,
    region: String,
    cache: Arc<RwLock<HashMap<String, CacheEntry<serde_json::Value>>>>,
    dd_version: Arc<RwLock<String>>,
}

impl RiotApiClient {
    pub fn new(api_key: String, region: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("Failed to build HTTP client");

        Self {
            client,
            api_key,
            region,
            cache: Arc::new(RwLock::new(HashMap::new())),
            dd_version: Arc::new(RwLock::new("14.1.1".to_string())),
        }
    }

    fn base_url(&self) -> String {
        RIOT_API_BASE.replace("{region}", &self.region)
    }

    async fn get_cached<T: serde::de::DeserializeOwned>(
        &self,
        cache_key: String,
        url: String,
    ) -> Result<T, Box<dyn std::error::Error>> {
        // Check cache first
        {
            let cache = self.cache.read().await;
            if let Some(entry) = cache.get(&cache_key) {
                if entry.timestamp.elapsed().as_secs() < CACHE_TTL_SECS {
                    debug!("Cache hit for {}", cache_key);
                    return Ok(serde_json::from_value(entry.data.clone())?);
                }
            }
        }

        // Fetch from API
        let response = self
            .client
            .get(&url)
            .header("X-Riot-Token", &self.api_key)
            .send()
            .await?;

        match response.status() {
            StatusCode::OK => {
                let json: serde_json::Value = response.json().await?;
                let data: T = serde_json::from_value(json.clone())?;

                // Store in cache
                let mut cache = self.cache.write().await;
                cache.insert(
                    cache_key,
                    CacheEntry {
                        data: json,
                        timestamp: Instant::now(),
                    },
                );

                Ok(data)
            }
            StatusCode::NOT_FOUND => Err("Summoner or match not found".into()),
            StatusCode::TOO_MANY_REQUESTS => {
                warn!("Rate limited by Riot API");
                Err("Rate limited".into())
            }
            status => Err(format!("Riot API error: {}", status).into()),
        }
    }

    pub async fn get_summoner_by_name(&self, name: &str) -> Result<Summoner, Box<dyn std::error::Error>> {
        let encoded = urlencoding::encode(name);
        let url = format!("{}/lol/summoner/v4/summoners/by-name/{}", self.base_url(), encoded);
        self.get_cached(format!("summoner:{}", name), url).await
    }

    pub async fn get_summoner_by_puuid(&self, puuid: &str) -> Result<Summoner, Box<dyn std::error::Error>> {
        let url = format!("{}/lol/summoner/v4/summoners/by-puuid/{}", self.base_url(), puuid);
        self.get_cached(format!("summoner_puuid:{}", puuid), url).await
    }

    pub async fn get_match_history(&self, puuid: &str, count: i32) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let url = format!(
            "https://americas.api.riotgames.com/lol/match/v5/matches/by-puuid/{}/ids?start=0&count={}",
            puuid, count
        );
        self.get_cached(format!("match_history:{}:{}", puuid, count), url).await
    }

    pub async fn get_match(&self, match_id: &str) -> Result<MatchInfo, Box<dyn std::error::Error>> {
        let url = format!("https://americas.api.riotgames.com/lol/match/v5/matches/{}", match_id);
        self.get_cached(format!("match:{}", match_id), url).await
    }

    pub async fn get_champion_mastery(&self, summoner_id: &str) -> Result<Vec<ChampionMastery>, Box<dyn std::error::Error>> {
        let url = format!("{}/lol/champion-mastery/v4/champion-masteries/by-summoner/{}", self.base_url(), summoner_id);
        self.get_cached(format!("mastery:{}", summoner_id), url).await
    }

    pub async fn get_live_game(&self, summoner_id: &str) -> Result<Option<LiveGameInfo>, Box<dyn std::error::Error>> {
        let url = format!("{}/lol/spectator/v4/active-games/by-summoner/{}", self.base_url(), summoner_id);

        let response = self
            .client
            .get(&url)
            .header("X-Riot-Token", &self.api_key)
            .send()
            .await?;

        match response.status() {
            StatusCode::OK => {
                let info: LiveGameInfo = response.json().await?;
                Ok(Some(info))
            }
            StatusCode::NOT_FOUND => Ok(None),
            status => Err(format!("Spectator API error: {}", status).into()),
        }
    }

    // Data Dragon methods (no API key needed)
    pub async fn fetch_data_dragon_version(&self) -> Result<String, Box<dyn std::error::Error>> {
        let url = format!("{}/api/versions.json", DATA_DRAGON_BASE);
        let versions: Vec<String> = self.client.get(&url).send().await?.json().await?;
        let version = versions.first().cloned().unwrap_or_else(|| "14.1.1".to_string());

        let mut dd = self.dd_version.write().await;
        *dd = version.clone();

        Ok(version)
    }

    pub async fn get_champions(&self) -> Result<HashMap<String, DataDragonChampion>, Box<dyn std::error::Error>> {
        let version = self.dd_version.read().await.clone();
        let url = format!("{}/cdn/{}/data/en_US/champion.json", DATA_DRAGON_BASE, version);

        let response: serde_json::Value = self.client.get(&url).send().await?.json().await?;
        let data = response["data"].clone();
        let champions: HashMap<String, DataDragonChampion> = serde_json::from_value(data)?;

        Ok(champions)
    }

    pub async fn get_items(&self) -> Result<HashMap<String, DataDragonItem>, Box<dyn std::error::Error>> {
        let version = self.dd_version.read().await.clone();
        let url = format!("{}/cdn/{}/data/en_US/item.json", DATA_DRAGON_BASE, version);

        let response: serde_json::Value = self.client.get(&url).send().await?.json().await?;
        let data = response["data"].clone();
        let items: HashMap<String, DataDragonItem> = serde_json::from_value(data)?;

        Ok(items)
    }

    pub async fn get_champion_icon_url(&self, champion_id: &str) -> String {
        let version = self.dd_version.read().await.clone();
        format!("{}/cdn/{}/img/champion/{}.png", DATA_DRAGON_BASE, version, champion_id)
    }

    pub async fn get_item_icon_url(&self, item_id: i32) -> String {
        let version = self.dd_version.read().await.clone();
        format!("{}/cdn/{}/img/item/{}.png", DATA_DRAGON_BASE, version, item_id)
    }
}
