use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Champion {
    pub id: i32,
    pub key: String,
    pub name: String,
    pub title: String,
    pub tags: Vec<String>,
    pub stats: ChampionBaseStats,
    pub info: ChampionDifficultyInfo,
    pub icon_url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChampionBaseStats {
    pub hp: f64,
    pub hp_per_level: f64,
    pub mp: f64,
    pub mp_per_level: f64,
    pub armor: f64,
    pub armor_per_level: f64,
    pub spell_block: f64,
    pub spell_block_per_level: f64,
    pub attack_damage: f64,
    pub attack_damage_per_level: f64,
    pub attack_speed: f64,
    pub attack_speed_per_level: f64,
    pub move_speed: f64,
    pub attack_range: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChampionDifficultyInfo {
    pub attack: i32,
    pub defense: i32,
    pub magic: i32,
    pub difficulty: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub id: i32,
    pub name: String,
    pub description: String,
    pub plaintext: String,
    pub gold_base: i32,
    pub gold_total: i32,
    pub tags: Vec<String>,
    pub stats: HashMap<String, f64>,
    pub icon_url: String,
    pub from: Vec<i32>,       // item IDs this builds from
    pub into: Vec<i32>,       // item IDs this builds into
    pub depth: i32,
    pub maps: HashMap<String, bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rune {
    pub id: i32,
    pub key: String,
    pub name: String,
    pub short_desc: String,
    pub long_desc: String,
    pub icon: String,
    pub slot: RuneSlot,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RuneSlot {
    pub row: i32,
    pub column: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunePath {
    pub id: i32,
    pub key: String,
    pub name: String,
    pub icon: String,
    pub slots: Vec<Vec<Rune>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SummonerSpell {
    pub id: i32,
    pub key: String,
    pub name: String,
    pub description: String,
    pub cooldown: Vec<f64>,
    pub icon_url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChampionCounter {
    pub champion_id: i32,
    pub counter_id: i32,
    pub win_rate: f64,
    pub sample_size: i32,
    pub lane: String,
}

pub struct ChampionDataManager {
    champions: Arc<RwLock<HashMap<i32, Champion>>>,
    items: Arc<RwLock<HashMap<i32, Item>>>,
    rune_paths: Arc<RwLock<Vec<RunePath>>>,
    summoner_spells: Arc<RwLock<HashMap<i32, SummonerSpell>>>,
    counters: Arc<RwLock<Vec<ChampionCounter>>>,
    api_client: crate::api_client::RiotApiClient,
}

impl ChampionDataManager {
    pub fn new(api_client: crate::api_client::RiotApiClient) -> Self {
        Self {
            champions: Arc::new(RwLock::new(HashMap::new())),
            items: Arc::new(RwLock::new(HashMap::new())),
            rune_paths: Arc::new(RwLock::new(Vec::new())),
            summoner_spells: Arc::new(RwLock::new(HashMap::new())),
            counters: Arc::new(RwLock::new(Vec::new())),
            api_client,
        }
    }

    pub async fn initialize(&self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Initializing champion data from Data Dragon...");

        // Fetch Data Dragon version
        self.api_client.fetch_data_dragon_version().await?;

        // Load champions
        let dd_champions = self.api_client.get_champions().await?;
        let mut champions = HashMap::new();

        for (key, dd_champ) in dd_champions {
            let id = dd_champ.key.parse::<i32>().unwrap_or(0);
            if id == 0 {
                continue;
            }

            let stats = ChampionBaseStats {
                hp: *dd_champ.stats.get("hp").unwrap_or(&0.0),
                hp_per_level: *dd_champ.stats.get("hpperlevel").unwrap_or(&0.0),
                mp: *dd_champ.stats.get("mp").unwrap_or(&0.0),
                mp_per_level: *dd_champ.stats.get("mpperlevel").unwrap_or(&0.0),
                armor: *dd_champ.stats.get("armor").unwrap_or(&0.0),
                armor_per_level: *dd_champ.stats.get("armorperlevel").unwrap_or(&0.0),
                spell_block: *dd_champ.stats.get("spellblock").unwrap_or(&0.0),
                spell_block_per_level: *dd_champ.stats.get("spellblockperlevel").unwrap_or(&0.0),
                attack_damage: *dd_champ.stats.get("attackdamage").unwrap_or(&0.0),
                attack_damage_per_level: *dd_champ.stats.get("attackdamageperlevel").unwrap_or(&0.0),
                attack_speed: *dd_champ.stats.get("attackspeed").unwrap_or(&0.0),
                attack_speed_per_level: *dd_champ.stats.get("attackspeedperlevel").unwrap_or(&0.0),
                move_speed: *dd_champ.stats.get("movespeed").unwrap_or(&0.0),
                attack_range: *dd_champ.stats.get("attackrange").unwrap_or(&0.0),
            };

            let icon_url = self.api_client.get_champion_icon_url(&key).await;

            champions.insert(
                id,
                Champion {
                    id,
                    key: key.clone(),
                    name: dd_champ.name,
                    title: dd_champ.title,
                    tags: dd_champ.tags,
                    stats,
                    info: ChampionDifficultyInfo {
                        attack: dd_champ.info.attack,
                        defense: dd_champ.info.defense,
                        magic: dd_champ.info.magic,
                        difficulty: dd_champ.info.difficulty,
                    },
                    icon_url,
                },
            );
        }

        let champion_count = champions.len();
        *self.champions.write().await = champions;
        info!("Loaded {} champions", champion_count);

        // Load items
        let dd_items = self.api_client.get_items().await?;
        let mut items = HashMap::new();

        for (id_str, dd_item) in dd_items {
            let id = id_str.parse::<i32>().unwrap_or(0);
            if id == 0 {
                continue;
            }

            let from: Vec<i32> = dd_item.from.as_ref()
                .map(|arr| arr.iter().filter_map(|s| s.parse().ok()).collect())
                .unwrap_or_default();

            let into: Vec<i32> = dd_item.into.as_ref()
                .map(|arr| arr.iter().filter_map(|s| s.parse().ok()).collect())
                .unwrap_or_default();

            let depth = dd_item.depth.unwrap_or(1);

            let icon_url = self.api_client.get_item_icon_url(id).await;

            items.insert(
                id,
                Item {
                    id,
                    name: dd_item.name,
                    description: dd_item.description,
                    plaintext: dd_item.plaintext,
                    gold_base: dd_item.gold.base,
                    gold_total: dd_item.gold.total,
                    tags: dd_item.tags,
                    stats: dd_item.stats,
                    icon_url,
                    from,
                    into,
                    depth,
                    maps: dd_item.maps,
                },
            );
        }

        let item_count = items.len();
        *self.items.write().await = items;
        info!("Loaded {} items", item_count);

        // Load static runes (hardcoded for now, can fetch from DD)
        self.load_static_runes().await;

        // Load static summoner spells
        self.load_static_summoner_spells().await;

        // Load counter data (would come from cloud API in production)
        self.load_counter_data().await;

        Ok(())
    }

    async fn load_static_runes(&self) {
        // Simplified rune data - in production this comes from Data Dragon runesReforged.json
        let paths = vec![
            RunePath {
                id: 8000,
                key: "Precision".to_string(),
                name: "Precision".to_string(),
                icon: "perk-images/Styles/7201_Precision.png".to_string(),
                slots: vec![vec![], vec![], vec![], vec![]],
            },
            RunePath {
                id: 8100,
                key: "Domination".to_string(),
                name: "Domination".to_string(),
                icon: "perk-images/Styles/7200_Domination.png".to_string(),
                slots: vec![vec![], vec![], vec![], vec![]],
            },
            RunePath {
                id: 8200,
                key: "Sorcery".to_string(),
                name: "Sorcery".to_string(),
                icon: "perk-images/Styles/7202_Sorcery.png".to_string(),
                slots: vec![vec![], vec![], vec![], vec![]],
            },
            RunePath {
                id: 8300,
                key: "Inspiration".to_string(),
                name: "Inspiration".to_string(),
                icon: "perk-images/Styles/7203_Inspiration.png".to_string(),
                slots: vec![vec![], vec![], vec![], vec![]],
            },
            RunePath {
                id: 8400,
                key: "Resolve".to_string(),
                name: "Resolve".to_string(),
                icon: "perk-images/Styles/7204_Resolve.png".to_string(),
                slots: vec![vec![], vec![], vec![], vec![]],
            },
        ];

        *self.rune_paths.write().await = paths;
        info!("Loaded 5 rune paths");
    }

    async fn load_static_summoner_spells(&self) {
        let mut spells = HashMap::new();
        spells.insert(
            4,
            SummonerSpell {
                id: 4,
                key: "SummonerFlash".to_string(),
                name: "Flash".to_string(),
                description: "Teleports your champion a short distance toward your cursor's location.".to_string(),
                cooldown: vec![300.0],
                icon_url: "spell/SummonerFlash.png".to_string(),
            },
        );
        spells.insert(
            14,
            SummonerSpell {
                id: 14,
                key: "SummonerDot".to_string(),
                name: "Ignite".to_string(),
                description: "Ignites target enemy champion, dealing true damage.".to_string(),
                cooldown: vec![180.0],
                icon_url: "spell/SummonerDot.png".to_string(),
            },
        );
        spells.insert(
            12,
            SummonerSpell {
                id: 12,
                key: "SummonerTeleport".to_string(),
                name: "Teleport".to_string(),
                description: "After channeling, teleports your champion to target allied structure.".to_string(),
                cooldown: vec![360.0],
                icon_url: "spell/SummonerTeleport.png".to_string(),
            },
        );
        spells.insert(
            3,
            SummonerSpell {
                id: 3,
                key: "SummonerExhaust".to_string(),
                name: "Exhaust".to_string(),
                description: "Exhausts target enemy champion, reducing their damage dealt.".to_string(),
                cooldown: vec![210.0],
                icon_url: "spell/SummonerExhaust.png".to_string(),
            },
        );
        spells.insert(
            7,
            SummonerSpell {
                id: 7,
                key: "SummonerHeal".to_string(),
                name: "Heal".to_string(),
                description: "Restores Health to your champion and an ally.".to_string(),
                cooldown: vec![240.0],
                icon_url: "spell/SummonerHeal.png".to_string(),
            },
        );
        spells.insert(
            6,
            SummonerSpell {
                id: 6,
                key: "SummonerHaste".to_string(),
                name: "Ghost".to_string(),
                description: "Your champion gains increased Movement Speed.".to_string(),
                cooldown: vec![210.0],
                icon_url: "spell/SummonerHaste.png".to_string(),
            },
        );
        spells.insert(
            21,
            SummonerSpell {
                id: 21,
                key: "SummonerBarrier".to_string(),
                name: "Barrier".to_string(),
                description: "Shields your champion from damage.".to_string(),
                cooldown: vec![180.0],
                icon_url: "spell/SummonerBarrier.png".to_string(),
            },
        );
        spells.insert(
            11,
            SummonerSpell {
                id: 11,
                key: "SummonerSmite".to_string(),
                name: "Smite".to_string(),
                description: "Deals true damage to target epic, large, or medium monster or minion.".to_string(),
                cooldown: vec![90.0],
                icon_url: "spell/SummonerSmite.png".to_string(),
            },
        );

        let count = spells.len();
        *self.summoner_spells.write().await = spells;
        info!("Loaded {} summoner spells", count);
    }

    async fn load_counter_data(&self) {
        // In production, this comes from aggregated match data in the cloud
        // For now, empty - will be populated from cloud API
        info!("Counter data ready for cloud sync");
    }

    pub async fn get_champion(&self, id: i32) -> Option<Champion> {
        self.champions.read().await.get(&id).cloned()
    }

    pub async fn get_champion_by_name(&self, name: &str) -> Option<Champion> {
        let champions = self.champions.read().await;
        champions.values().find(|c| c.name.eq_ignore_ascii_case(name)).cloned()
    }

    pub async fn get_item(&self, id: i32) -> Option<Item> {
        self.items.read().await.get(&id).cloned()
    }

    pub async fn get_all_items(&self) -> Vec<Item> {
        self.items.read().await.values().cloned().collect()
    }

    pub async fn get_summoner_spell(&self, id: i32) -> Option<SummonerSpell> {
        self.summoner_spells.read().await.get(&id).cloned()
    }

    pub async fn get_counters(&self, champion_id: i32, lane: &str) -> Vec<ChampionCounter> {
        self.counters
            .read()
            .await
            .iter()
            .filter(|c| c.champion_id == champion_id && c.lane == lane)
            .cloned()
            .collect()
    }

    pub async fn search_items(&self, query: &str) -> Vec<Item> {
        let items = self.items.read().await;
        items
            .values()
            .filter(|i| i.name.to_lowercase().contains(&query.to_lowercase()))
            .cloned()
            .collect()
    }
}

pub fn get_champion_name(id: i32) -> &'static str {
    match id {
        1 => "Annie",
        2 => "Olaf",
        3 => "Galio",
        4 => "Twisted Fate",
        5 => "Xin Zhao",
        6 => "Urgot",
        7 => "LeBlanc",
        8 => "Vladimir",
        9 => "Fiddlesticks",
        10 => "Kayle",
        11 => "Master Yi",
        12 => "Alistar",
        13 => "Ryze",
        14 => "Sion",
        15 => "Sivir",
        16 => "Soraka",
        17 => "Teemo",
        18 => "Tristana",
        19 => "Warwick",
        20 => "Nunu & Willump",
        21 => "Miss Fortune",
        22 => "Ashe",
        23 => "Tryndamere",
        24 => "Jax",
        25 => "Morgana",
        26 => "Zilean",
        27 => "Singed",
        28 => "Evelynn",
        29 => "Twitch",
        30 => "Karthus",
        31 => "Cho'Gath",
        32 => "Amumu",
        33 => "Rammus",
        34 => "Anivia",
        35 => "Shaco",
        36 => "Dr. Mundo",
        37 => "Sona",
        38 => "Kassadin",
        39 => "Irelia",
        40 => "Janna",
        41 => "Gangplank",
        42 => "Corki",
        43 => "Karma",
        44 => "Taric",
        45 => "Veigar",
        48 => "Trundle",
        50 => "Swain",
        51 => "Caitlyn",
        53 => "Blitzcrank",
        54 => "Malphite",
        55 => "Katarina",
        56 => "Nocturne",
        57 => "Maokai",
        58 => "Renekton",
        59 => "Jarvan IV",
        60 => "Elise",
        61 => "Orianna",
        62 => "Wukong",
        63 => "Brand",
        64 => "Lee Sin",
        67 => "Vayne",
        68 => "Rumble",
        69 => "Cassiopeia",
        72 => "Skarner",
        74 => "Heimerdinger",
        75 => "Nasus",
        76 => "Nidalee",
        77 => "Udyr",
        78 => "Poppy",
        79 => "Gragas",
        80 => "Pantheon",
        81 => "Ezreal",
        82 => "Mordekaiser",
        83 => "Yorick",
        84 => "Akali",
        85 => "Kennen",
        86 => "Garen",
        89 => "Leona",
        90 => "Malzahar",
        91 => "Talon",
        92 => "Riven",
        96 => "Kog'Maw",
        98 => "Shen",
        99 => "Lux",
        101 => "Xerath",
        102 => "Shyvana",
        103 => "Ahri",
        104 => "Graves",
        105 => "Fizz",
        106 => "Volibear",
        107 => "Rengar",
        110 => "Varus",
        111 => "Nautilus",
        112 => "Viktor",
        113 => "Sejuani",
        114 => "Fiora",
        115 => "Ziggs",
        117 => "Lulu",
        119 => "Draven",
        120 => "Hecarim",
        121 => "Kha'Zix",
        122 => "Darius",
        126 => "Jayce",
        127 => "Lissandra",
        131 => "Diana",
        133 => "Quinn",
        134 => "Syndra",
        136 => "Aurelion Sol",
        141 => "Kayn",
        142 => "Zoe",
        143 => "Zyra",
        145 => "Kai'Sa",
        147 => "Seraphine",
        150 => "Gnar",
        154 => "Zac",
        157 => "Yasuo",
        161 => "Vel'Koz",
        163 => "Taliyah",
        164 => "Camille",
        166 => "Akshan",
        200 => "Bel'Veth",
        201 => "Braum",
        202 => "Jhin",
        203 => "Kindred",
        221 => "Zeri",
        222 => "Jinx",
        223 => "Tahm Kench",
        234 => "Viego",
        235 => "Senna",
        236 => "Lucian",
        238 => "Zed",
        240 => "Kled",
        245 => "Ekko",
        246 => "Qiyana",
        266 => "Aatrox",
        267 => "Nami",
        268 => "Azir",
        350 => "Yuumi",
        360 => "Samira",
        412 => "Thresh",
        420 => "Illaoi",
        421 => "Rek'Sai",
        427 => "Ivern",
        429 => "Kalista",
        432 => "Bard",
        497 => "Rakan",
        498 => "Xayah",
        516 => "Ornn",
        517 => "Sylas",
        518 => "Neeko",
        523 => "Aphelios",
        526 => "Rell",
        555 => "Pyke",
        711 => "Vex",
        777 => "Yone",
        875 => "Sett",
        876 => "Lillia",
        887 => "Gwen",
        888 => "Renata Glasc",
        893 => "Nilah",
        895 => "K'Sante",
        896 => "Ambessa",
        897 => "Briar",
        901 => "Smolder",
        902 => "Milio",
        910 => "Hwei",
        940 => "Naafiri",
        _ => "Unknown Champion",
    }
}
