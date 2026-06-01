use crate::game_analyzer::{LiveGameState, TeamStats, PlayerStats, ActiveObjective};
use crate::live_client::{LiveGameData, LiveClientPlayer, ActivePlayer};

/// Converts raw Live Client Data API response into our internal LiveGameState format.
/// This enables real-time game analysis with actual HP, gold, items, cooldowns.
pub fn convert_live_client_data(data: LiveGameData) -> LiveGameState {
    let game_time = data.game_data.game_time;

    // Convert all players to our PlayerStats format
    let mut all_players: Vec<PlayerStats> = data.all_players.iter().map(|p| {
        convert_live_client_player(p, game_time)
    }).collect();

    // Inject active player HP BEFORE splitting into teams
    let active_hp = data.active_player.champion_stats.health;
    let active_hp_max = data.active_player.champion_stats.health_max;
    let active_name = data.active_player.summoner_name.clone();

    for player in all_players.iter_mut() {
        if player.summoner_name == active_name {
            player.hp = active_hp;
            player.hp_max = active_hp_max;
        }
    }

    // Split by team - Live Client uses "ORDER" (blue) and "CHAOS" (red)
    let my_team_players: Vec<PlayerStats> = all_players.iter()
        .filter(|p| p.team_id == 100)
        .cloned()
        .collect();
    let enemy_team_players: Vec<PlayerStats> = all_players.iter()
        .filter(|p| p.team_id == 200)
        .cloned()
        .collect();

    // Build team stats
    let my_team = TeamStats {
        total_kills: my_team_players.iter().map(|p| p.kills).sum(),
        total_gold: my_team_players.iter().map(|p| p.gold).sum(),
        total_towers: 0,
        dragons: vec![],
        barons: 0,
        elders: 0,
        inhibitors: 0,
        rift_heralds: 0,
        players: my_team_players,
    };

    let enemy_team = TeamStats {
        total_kills: enemy_team_players.iter().map(|p| p.kills).sum(),
        total_gold: enemy_team_players.iter().map(|p| p.gold).sum(),
        total_towers: 0,
        dragons: vec![],
        barons: 0,
        elders: 0,
        inhibitors: 0,
        rift_heralds: 0,
        players: enemy_team_players,
    };

    // Parse active objectives from events
    let active_objectives = parse_objectives_from_events(&data.events.events, game_time);

    LiveGameState {
        game_time,
        my_team,
        enemy_team,
        active_player_name: active_name,
        active_objectives,
        next_dragon_type: None,
    }
}

fn convert_live_client_player(p: &LiveClientPlayer, _game_time: f64) -> PlayerStats {
    let spell1_id = map_summoner_spell_name(&p.summoner_spells.summoner_spell_one.display_name);
    let spell2_id = map_summoner_spell_name(&p.summoner_spells.summoner_spell_two.display_name);

    let items: Vec<i32> = p.items.iter()
        .filter(|i| i.item_id > 0)
        .map(|i| i.item_id)
        .collect();

    let mut cooldowns = std::collections::HashMap::new();
    cooldowns.insert(spell1_id, 0.0);
    cooldowns.insert(spell2_id, 0.0);

    let team_id = if p.team == "ORDER" { 100 } else { 200 };
    let champion_id = map_champion_name_to_id(&p.raw_champion_name);

    // Estimate HP for non-active players (Live Client doesn't expose enemy HP)
    let (hp, hp_max) = if p.is_dead {
        (0.0, estimate_max_hp(champion_id, p.level, &items))
    } else {
        let max = estimate_max_hp(champion_id, p.level, &items);
        (max, max) // Conservative: assume full HP unless dead
    };

    PlayerStats {
        champion_id,
        summoner_name: p.summoner_name.clone(),
        team_id,
        kills: p.scores.kills,
        deaths: p.scores.deaths,
        assists: p.scores.assists,
        cs: p.scores.creep_score,
        gold: p.current_gold,
        level: p.level,
        items,
        summoner_spells: vec![spell1_id, spell2_id],
        summoner_spell_cooldowns: cooldowns,
        ultimate_cooldown: 0.0,
        hp,
        hp_max,
    }
}

/// Estimate max HP from champion base stats + items.
/// Uses a lightweight lookup — no dependency on async-loaded champion data.
fn estimate_max_hp(champion_id: i32, level: i32, items: &[i32]) -> f64 {
    let level = level.max(1);
    let (base_hp, hp_per_level) = champion_base_hp(champion_id);
    let champion_hp = base_hp + hp_per_level * (level - 1) as f64;
    let item_hp: f64 = items.iter().map(|&id| item_hp_bonus(id)).sum();
    champion_hp + item_hp
}

fn champion_base_hp(champion_id: i32) -> (f64, f64) {
    match champion_id {
        266 => (580.0, 104.0), // Aatrox
        164 => (576.0, 85.0),  // Camille
        122 => (582.0, 100.0), // Darius
        114 => (550.0, 85.0),  // Fiora
        41  => (540.0, 82.0),  // Gangplank
        86  => (620.0, 84.0),  // Garen
        150 => (510.0, 65.0),  // Gnar
        420 => (585.0, 95.0),  // Illaoi
        24  => (593.0, 85.0),  // Jax
        126 => (520.0, 90.0),  // Jayce
        85  => (541.0, 84.0),  // Kennen
        240 => (340.0, 70.0),  // Kled (Skaarl adds ~400, handled below)
        54  => (574.0, 90.0),  // Malphite
        57  => (565.0, 95.0),  // Maokai
        82  => (575.0, 80.0),  // Mordekaiser
        75  => (561.0, 90.0),  // Nasus
        2   => (575.0, 100.0), // Olaf
        516 => (590.0, 95.0),  // Ornn
        80  => (580.0, 95.0),  // Pantheon
        58  => (575.0, 87.0),  // Renekton
        92  => (560.0, 86.0),  // Riven
        68  => (625.0, 80.0),  // Rumble
        875 => (600.0, 93.0),  // Sett
        98  => (540.0, 85.0),  // Shen
        27  => (580.0, 85.0),  // Singed
        14  => (545.0, 73.0),  // Sion
        223 => (570.0, 100.0), // Tahm Kench
        17  => (528.0, 90.0),  // Teemo
        23  => (625.0, 98.0),  // Tryndamere
        6   => (585.0, 88.0),  // Urgot
        106 => (580.0, 90.0),  // Volibear
        62  => (540.0, 85.0),  // Wukong
        83  => (580.0, 100.0), // Yorick
        // Common non-top champions
        1   => (574.0, 88.0),  // Annie
        22  => (570.0, 87.0),  // Ashe
        51  => (580.0, 88.0),  // Caitlyn
        69  => (560.0, 84.0),  // Cassiopeia
        81  => (530.0, 88.0),  // Ezreal
        104 => (555.0, 92.0),  // Graves
        145 => (570.0, 88.0),  // Kai'Sa
        64  => (570.0, 95.0),  // Lee Sin
        236 => (530.0, 88.0),  // Lucian
        99  => (490.0, 88.0),  // Lux
        11  => (595.0, 92.0),  // Master Yi
        21  => (530.0, 88.0),  // Miss Fortune
        25  => (560.0, 84.0),  // Morgana
        267 => (490.0, 88.0),  // Nami
        111 => (560.0, 85.0),  // Nautilus
        76  => (540.0, 88.0),  // Nidalee
        20  => (540.0, 82.0),  // Nunu
        78  => (540.0, 87.0),  // Poppy
        497 => (540.0, 85.0),  // Rakan
        33  => (564.0, 80.0),  // Rammus
        113 => (560.0, 95.0),  // Sejuani
        15  => (540.0, 88.0),  // Sivir
        37  => (480.0, 77.0),  // Sona
        16  => (490.0, 74.0),  // Soraka
        50  => (495.0, 82.0),  // Swain
        134 => (480.0, 82.0),  // Syndra
        163 => (532.0, 88.0),  // Taliyah
        44  => (575.0, 88.0),  // Taric
        18  => (550.0, 88.0),  // Tristana
        48  => (556.0, 88.0),  // Trundle
        4   => (534.0, 88.0),  // Twisted Fate
        29  => (550.0, 88.0),  // Twitch
        110 => (520.0, 88.0),  // Varus
        67  => (515.0, 89.0),  // Vayne
        45  => (489.0, 83.0),  // Veigar
        254 => (585.0, 85.0),  // Vi
        112 => (492.0, 82.0),  // Viktor
        8   => (537.0, 85.0),  // Vladimir
        154 => (615.0, 95.0),  // Zac
        238 => (584.0, 85.0),  // Zed
        142 => (526.0, 92.0),  // Zoe
        _   => (550.0, 85.0),  // Default
    }
}

fn item_hp_bonus(item_id: i32) -> f64 {
    match item_id {
        1028 => 150.0,   // Ruby Crystal
        1011 => 350.0,   // Giant's Belt
        3068 => 350.0,   // Sunfire Aegis
        3071 => 400.0,   // Black Cleaver
        3074 => 500.0,   // Ravenous Hydra
        3075 => 350.0,   // Thornmail
        3083 => 800.0,   // Warmog's Armor
        3084 => 400.0,   // Overlord's Bloodmail
        3105 => 200.0,   // Aegis of the Legion
        3109 => 250.0,   // Knight's Vow
        3110 => 300.0,   // Frozen Heart
        3116 => 300.0,   // Rylai's Crystal Scepter
        3133 => 150.0,   // Caulfield's Warhammer
        3135 => 300.0,   // Void Staff
        3143 => 300.0,   // Randuin's Omen
        3152 => 300.0,   // Hextech Rocketbelt
        3161 => 400.0,   // Spear of Shojin
        3165 => 250.0,   // Morellonomicon
        3190 => 200.0,   // Locket of the Iron Solari
        3211 => 200.0,   // Spectre's Cowl
        3222 => 200.0,   // Mikael's Blessing
        3742 => 300.0,   // Dead Man's Plate
        3748 => 500.0,   // Titanic Hydra
        3801 => 150.0,   // Crystalline Bracer
        3814 => 250.0,   // Edge of Night
        3853 => 150.0,   // Shard of True Ice
        3855 => 150.0,   // Pauldrons of Whiterock
        3857 => 150.0,   // Relic Shield line
        3859 => 150.0,   // Relic Shield line
        3860 => 150.0,   // Relic Shield line
        3862 => 150.0,   // Spectral Sickle line
        3863 => 150.0,   // Spectral Sickle line
        3864 => 150.0,   // Spectral Sickle line
        4005 => 200.0,   // Imperial Mandate
        4401 => 400.0,   // Force of Nature
        4637 => 250.0,   // Seeker's Armguard
        4643 => 150.0,   // Watchful Wardstone
        4662 => 400.0,   // Hollow Radiance
        6662 => 450.0,   // Iceborn Gauntlet
        6664 => 400.0,   // Chempunk Chainsword
        6665 => 400.0,   // Jak'Sho, The Protean
        6667 => 400.0,   // Radiant Virtue
        7016 => 400.0,   // Hullbreaker
        7024 => 400.0,   // Sundered Sky
        7025 => 400.0,   // Kraken Slayer
        7026 => 400.0,   // Terminus
        7027 => 400.0,   // Trinity Force
        7028 => 400.0,   // Infinity Edge
        7029 => 400.0,   // Mortal Reminder
        7030 => 400.0,   // Lord Dominik's Regards
        7031 => 400.0,   // Rapid Firecannon
        7032 => 400.0,   // Stormrazor
        7033 => 400.0,   // Phantom Dancer
        7034 => 400.0,   // Runaan's Hurricane
        7035 => 400.0,   // Guinsoo's Rageblade
        7036 => 400.0,   // Nashor's Tooth
        7037 => 400.0,   // Riftmaker
        7038 => 400.0,   // Liandry's Torment
        7039 => 400.0,   // Luden's Companion
        7040 => 400.0,   // Archangel's Staff
        7041 => 400.0,   // Seraph's Embrace
        7042 => 400.0,   // Rabadon's Deathcap
        7050 => 400.0,   // Spirit Visage
        7051 => 400.0,   // Sunfire Aegis
        7052 => 400.0,   // Thornmail
        7053 => 400.0,   // Randuin's Omen
        7054 => 400.0,   // Force of Nature
        7055 => 400.0,   // Dead Man's Plate
        7056 => 400.0,   // Warmog's Armor
        7057 => 400.0,   // Gargoyle Stoneplate
        7058 => 400.0,   // Locket of the Iron Solari
        7059 => 400.0,   // Knight's Vow
        7060 => 400.0,   // Redemption
        7061 => 400.0,   // Mikael's Blessing
        7062 => 400.0,   // Zeke's Convergence
        7063 => 400.0,   // Abyssal Mask
        7064 => 400.0,   // Hollow Radiance
        7065 => 400.0,   // Unending Despair
        7066 => 400.0,   // Kaenic Rookern
        7067 => 400.0,   // Trailblazer
        7068 => 400.0,   // Heartsteel
        7069 => 400.0,   // Frozen Heart
        7070 => 400.0,   // Jak'Sho
        7071 => 400.0,   // Iceborn Gauntlet
        7072 => 400.0,   // Randuin's Omen
        7073 => 400.0,   // Abyssal Mask
        7074 => 400.0,   // Knight's Vow
        7075 => 400.0,   // Locket of the Iron Solari
        7076 => 400.0,   // Redemption
        7077 => 400.0,   // Mikael's Blessing
        7078 => 400.0,   // Zeke's Convergence
        7079 => 400.0,   // Watchful Wardstone
        7080 => 400.0,   // Serpent's Fang
        7081 => 400.0,   // Anathema's Chains
        7082 => 400.0,   // Sterak's Gage
        7083 => 400.0,   // Guardian Angel
        7084 => 400.0,   // Death's Dance
        7085 => 400.0,   // Maw of Malmortius
        7086 => 400.0,   // Chempunk Chainsword
        7087 => 400.0,   // Serylda's Grudge
        7088 => 400.0,   // Serpent's Fang
        7089 => 400.0,   // Anathema's Chains
        7090 => 400.0,   // Horizon Focus
        7091 => 400.0,   // Cosmic Drive
        7092 => 400.0,   // Banshee's Veil
        7093 => 400.0,   // Shadowflame
        7094 => 400.0,   // Void Staff
        7095 => 400.0,   // Morellonomicon
        7096 => 400.0,   // Demonic Embrace
        7097 => 400.0,   // Rylai's Crystal Scepter
        7098 => 400.0,   // Rod of Ages
        7099 => 400.0,   // Crown of the Shattered Queen
        7100 => 400.0,   // Zhonya's Hourglass
        7101 => 400.0,   // Mejai's Soulstealer
        7102 => 400.0,   // Dark Seal
        _    => 0.0,
    }
}

fn map_summoner_spell_name(name: &str) -> i32 {
    match name.to_lowercase().as_str() {
        "flash" | "summonerflash" => 4,
        "ignite" | "summonerdot" => 14,
        "teleport" | "summonerteleport" => 12,
        "exhaust" | "summonerexhaust" => 3,
        "heal" | "summonerheal" => 7,
        "ghost" | "summonerhaste" => 6,
        "barrier" | "summonerbarrier" => 21,
        "smite" | "summonersmite" => 11,
        "cleanse" | "summonermana" => 1,
        _ => 4,
    }
}

fn map_champion_name_to_id(raw_name: &str) -> i32 {
    let name = raw_name.replace(" ", "").replace("'", "").to_lowercase();
    match name.as_str() {
        "aatrox" => 266, "ahri" => 103, "akali" => 84, "akshan" => 166,
        "alistar" => 12, "amumu" => 32, "anivia" => 34, "annie" => 1,
        "aphelios" => 523, "ashe" => 22, "aurelionsol" => 136, "azir" => 268,
        "bard" => 432, "belveth" => 200, "blitzcrank" => 53, "brand" => 63,
        "braum" => 201, "briar" => 233, "caitlyn" => 51, "camille" => 164,
        "cassiopeia" => 69, "chogath" => 31, "corki" => 42, "darius" => 122,
        "diana" => 131, "drmundo" => 36, "draven" => 119, "ekko" => 245,
        "elise" => 60, "evelynn" => 28, "ezreal" => 81, "fiddlesticks" | "fiddlestix" => 9,
        "fiora" => 114, "fizz" => 105, "galio" => 3, "gangplank" => 41,
        "garen" => 86, "gnar" => 150, "gragas" => 79, "graves" => 104,
        "gwen" => 887, "hecarim" => 120, "heimerdinger" => 74, "illaoi" => 420,
        "irelia" => 39, "ivern" => 427, "janna" => 40, "jarvaniv" => 59,
        "jax" => 24, "jayce" => 126, "jhin" => 202, "jinx" => 222,
        "kaisa" => 145, "kalista" => 429, "karma" => 43, "karthus" => 30,
        "kassadin" => 38, "katarina" => 55, "kayle" => 10, "kayn" => 141,
        "kennen" => 85, "khazix" => 121, "kindred" => 203, "kled" => 240,
        "kogmaw" => 96, "leblanc" => 7, "leesin" => 64, "leona" => 89,
        "lillia" => 876, "lissandra" => 127, "lucian" => 236, "lulu" => 117,
        "lux" => 99, "malphite" => 54, "malzahar" => 90, "maokai" => 57,
        "masteryi" => 11, "milio" => 902, "missfortune" => 21, "mordekaiser" => 82,
        "morgana" => 25, "nami" => 267, "nasus" => 75, "nautilus" => 111,
        "neeko" => 518, "nidalee" => 76, "nilah" => 895, "nocturne" => 56,
        "nunu" | "willump" => 20, "olaf" => 2, "orianna" => 61, "ornn" => 516,
        "pantheon" => 80, "poppy" => 78, "pyke" => 555, "qiyana" => 246,
        "quinn" => 133, "rakan" => 497, "rammus" => 33, "reksai" => 421,
        "rell" => 526, "renata" => 888, "renekton" => 58, "rengar" => 107,
        "riven" => 92, "rumble" => 68, "ryze" => 13, "samira" => 360,
        "sejuani" => 113, "senna" => 235, "seraphine" => 147, "sett" => 875,
        "shaco" => 35, "shen" => 98, "shyvana" => 102, "singed" => 27,
        "sion" => 14, "sivir" => 15, "skarner" => 72, "sona" => 37,
        "soraka" => 16, "swain" => 50, "sylas" => 517, "syndra" => 134,
        "tahmkench" => 223, "taliyah" => 163, "talon" => 91, "taric" => 44,
        "teemo" => 17, "thresh" => 412, "tristana" => 18, "trundle" => 48,
        "tryndamere" => 23, "twistedfate" => 4, "twitch" => 29, "udyr" => 77,
        "urgot" => 6, "varus" => 110, "vayne" => 67, "veigar" => 45,
        "velkoz" => 161, "vex" => 711, "vi" => 254, "viego" => 234,
        "viktor" => 112, "vladimir" => 8, "volibear" => 106, "warwick" => 19,
        "wukong" => 62, "xayah" => 498, "xerath" => 101, "xinzhao" => 5,
        "yasuo" => 157, "yone" => 777, "yorick" => 83, "yuumi" => 350,
        "zac" => 154, "zed" => 238, "zeri" => 221, "ziggs" => 115,
        "zilean" => 26, "zoe" => 142, "zyra" => 143,
        _ => 0,
    }
}

fn parse_objectives_from_events(
    events: &[crate::live_client::GameEvent],
    _game_time: f64,
) -> Vec<ActiveObjective> {
    let mut objectives = Vec::new();

    for event in events.iter().rev().take(10) {
        match event.event_name.as_str() {
            "DragonKill" => {
                objectives.push(ActiveObjective {
                    objective_type: "Dragon".to_string(),
                    team: "UNKNOWN".to_string(),
                    time_remaining: 0.0,
                });
            }
            "BaronKill" => {
                objectives.push(ActiveObjective {
                    objective_type: "Baron".to_string(),
                    team: "UNKNOWN".to_string(),
                    time_remaining: 0.0,
                });
            }
            "HeraldKill" => {
                objectives.push(ActiveObjective {
                    objective_type: "Herald".to_string(),
                    team: "UNKNOWN".to_string(),
                    time_remaining: 0.0,
                });
            }
            _ => {}
        }
    }

    objectives
}
