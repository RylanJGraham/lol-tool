use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Challenger-tier matchup knowledge base.
/// Every top lane 1v1 with specific win conditions, spike timings, and trading patterns.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MatchupInfo {
    pub my_champion: i32,
    pub enemy_champion: i32,
    pub difficulty: MatchupDifficulty,
    pub early_game: String,      // Levels 1-5
    pub mid_game: String,        // Levels 6-11
    pub late_game: String,       // Level 11+
    pub key_abilities: Vec<String>, // Enemy abilities to respect
    pub all_in_levels: Vec<i32>, // When YOU can all-in
    pub respect_levels: Vec<i32>, // When THEY spike
    pub item_breakpoints: Vec<ItemBreakpoint>,
    pub rune_advice: String,
    pub summoner_spells: String, // Optimal summs
    pub wave_strategy: String,
    pub proxy_safe: bool,
    pub freeze_ok: bool,
    pub level_1_cheese: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum MatchupDifficulty {
    Free,
    Favorable,
    Even,
    Unfavorable,
    Unwinnable,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ItemBreakpoint {
    pub item_name: String,
    pub item_id: i32,
    pub when_enemy_completes: String,
    pub when_you_complete: String,
}

pub struct MatchupDatabase {
    matchups: HashMap<(i32, i32), MatchupInfo>,
}

impl MatchupDatabase {
    pub fn new() -> Self {
        let mut db = HashMap::new();
        Self::load_all_matchups(&mut db);
        Self { matchups: db }
    }

    pub fn get_matchup(&self, my_champ: i32, enemy_champ: i32) -> Option<MatchupInfo> {
        self.matchups.get(&(my_champ, enemy_champ)).cloned()
    }

    pub fn get_difficulty(&self, my_champ: i32, enemy_champ: i32) -> MatchupDifficulty {
        self.matchups
            .get(&(my_champ, enemy_champ))
            .map(|m| m.difficulty.clone())
            .unwrap_or(MatchupDifficulty::Even)
    }

    pub fn get_all_in_levels(&self, my_champ: i32, enemy_champ: i32) -> Vec<i32> {
        self.matchups
            .get(&(my_champ, enemy_champ))
            .map(|m| m.all_in_levels.clone())
            .unwrap_or_default()
    }

    pub fn get_respect_levels(&self, my_champ: i32, enemy_champ: i32) -> Vec<i32> {
        self.matchups
            .get(&(my_champ, enemy_champ))
            .map(|m| m.respect_levels.clone())
            .unwrap_or_default()
    }

    fn load_all_matchups(db: &mut HashMap<(i32, i32), MatchupInfo>) {
        // ==================== JAX (24) MATCHUPS ====================
        db.insert(
            (24, 122), // Jax vs Darius
            MatchupInfo {
                my_champion: 24,
                enemy_champion: 122,
                difficulty: MatchupDifficulty::Unfavorable,
                early_game: "Don't trade before level 6. Darius wins every extended trade. Use E to dodge Q outer edge.".to_string(),
                mid_game: "At 6, you can short trade with Q-W-E out. Never let him stack 5 passive.".to_string(),
                late_game: "2-3 items you outscale. Split push, don't group fight him.".to_string(),
                key_abilities: vec!["Apprehend (E)".to_string(), "Decimate (Q)".to_string(), "Noxian Guillotine (R)".to_string()],
                all_in_levels: vec![6, 11],
                respect_levels: vec![1, 3, 6],
                item_breakpoints: vec![
                    ItemBreakpoint { item_name: "Divine Sunderer".to_string(), item_id: 6632, when_enemy_completes: "He outsustains you - play safe".to_string(), when_you_complete: "You can now trade".to_string() },
                ],
                rune_advice: "Grasp or Lethal Tempo. Resolve secondary for Second Wind.".to_string(),
                summoner_spells: "Flash + TP".to_string(),
                wave_strategy: "Let him push, farm under tower. Crash wave and recall at 6.".to_string(),
                proxy_safe: true,
                freeze_ok: false,
                level_1_cheese: false,
            },
        );

        db.insert(
            (24, 114), // Jax vs Fiora
            MatchupInfo {
                my_champion: 24,
                enemy_champion: 114,
                difficulty: MatchupDifficulty::Even,
                early_game: "Respect level 1-2. Her vitals hurt. Stand against wall to deny vital procs.".to_string(),
                mid_game: "At 6, your ult beats hers if she doesn't Riposte your stun.".to_string(),
                late_game: "Split push race. You teamfight better, she duels better.".to_string(),
                key_abilities: vec!["Riposte (W)".to_string(), "Grand Challenge (R)".to_string()],
                all_in_levels: vec![3, 6, 11],
                respect_levels: vec![1, 6],
                item_breakpoints: vec![
                    ItemBreakpoint { item_name: "Divine Sunderer".to_string(), item_id: 6632, when_enemy_completes: "She can Q vital and run - don't chase".to_string(), when_you_complete: "Your sheen proc wins trades".to_string() },
                ],
                rune_advice: "Grasp for sustain. Do NOT go Lethal Tempo - she kites too well.".to_string(),
                summoner_spells: "Flash + TP".to_string(),
                wave_strategy: "Freeze if ahead. She can't break it without taking bad trades.".to_string(),
                proxy_safe: true,
                freeze_ok: true,
                level_1_cheese: false,
            },
        );

        db.insert(
            (24, 54), // Jax vs Malphite
            MatchupInfo {
                my_champion: 24,
                enemy_champion: 54,
                difficulty: MatchupDifficulty::Favorable,
                early_game: "He pokes with Q. Trade back with Q-W. He has no sustain.".to_string(),
                mid_game: "Dodge his R with your Q or you lose the trade. Merc Treads rush.".to_string(),
                late_game: "You split, he teamfights. Never group against him.".to_string(),
                key_abilities: vec!["Unstoppable Force (R)".to_string()],
                all_in_levels: vec![3, 6],
                respect_levels: vec![6],
                item_breakpoints: vec![
                    ItemBreakpoint { item_name: "Sunfire Aegis".to_string(), item_id: 3068, when_enemy_completes: "He clears waves fast - don't let him roam".to_string(), when_you_complete: " irrelevant".to_string() },
                ],
                rune_advice: "Grasp. Take Overgrowth + Conditioning for late game.".to_string(),
                summoner_spells: "Flash + TP".to_string(),
                wave_strategy: "Push and proxy. He can't stop your split.".to_string(),
                proxy_safe: true,
                freeze_ok: true,
                level_1_cheese: true,
            },
        );

        // ==================== FIORA (114) MATCHUPS ====================
        db.insert(
            (114, 86), // Fiora vs Garen
            MatchupInfo {
                my_champion: 114,
                enemy_champion: 86,
                difficulty: MatchupDifficulty::Favorable,
                early_game: "Q vital and run. He can't trade back. Respect silence at level 2.".to_string(),
                mid_game: "Riposte his Q silence. Ult when he tries to run.".to_string(),
                late_game: "You destroy him 1v1. Split push, draw pressure.".to_string(),
                key_abilities: vec!["Decisive Strike (Q)".to_string(), "Demacian Justice (R)".to_string()],
                all_in_levels: vec![1, 3, 6],
                respect_levels: vec![6],
                item_breakpoints: vec![
                    ItemBreakpoint { item_name: "Stridebreaker".to_string(), item_id: 6631, when_enemy_completes: "He can stick to you - kite harder".to_string(), when_you_complete: "You have no escape - position better".to_string() },
                ],
                rune_advice: "Grasp or Conqueror. Resolve secondary for bone plating.".to_string(),
                summoner_spells: "Flash + TP".to_string(),
                wave_strategy: "Freeze and zone. He can't farm under tower well.".to_string(),
                proxy_safe: true,
                freeze_ok: true,
                level_1_cheese: true,
            },
        );

        db.insert(
            (114, 122), // Fiora vs Darius
            MatchupInfo {
                my_champion: 114,
                enemy_champion: 122,
                difficulty: MatchupDifficulty::Unfavorable,
                early_game: "NEVER let him hook you. Q vital and immediately E away.".to_string(),
                mid_game: "Riposte his W or R. If you miss Riposte you die.".to_string(),
                late_game: "With 2 items you can duel. Before that, respect.".to_string(),
                key_abilities: vec!["Apprehend (E)".to_string(), "Crippling Strike (W)".to_string(), "Noxian Guillotine (R)".to_string()],
                all_in_levels: vec![6, 9],
                respect_levels: vec![1, 3, 6],
                item_breakpoints: vec![
                    ItemBreakpoint { item_name: "Stridebreaker".to_string(), item_id: 6631, when_enemy_completes: "He can hook + slow + run you down".to_string(), when_you_complete: "Your gap closer helps but he still wins extended".to_string() },
                ],
                rune_advice: "Grasp for safety. Second Wind mandatory.".to_string(),
                summoner_spells: "Ghost + Flash".to_string(),
                wave_strategy: "Let him push. Farm under tower. NEVER freeze against Darius - he dives you.".to_string(),
                proxy_safe: false,
                freeze_ok: false,
                level_1_cheese: false,
            },
        );

        // ==================== DARIUS (122) MATCHUPS ====================
        db.insert(
            (122, 39), // Darius vs Irelia
            MatchupInfo {
                my_champion: 122,
                enemy_champion: 39,
                difficulty: MatchupDifficulty::Even,
                early_game: "Level 1-2 you win. Stand in wave so she can't stun without taking minion aggro.".to_string(),
                mid_game: "At 6, if she ults you E her immediately. Stack passive before ulting.".to_string(),
                late_game: "She outscales if she hits 4 items. Force fights before then.".to_string(),
                key_abilities: vec!["Flawless Duet (E)".to_string(), "Vanguard's Edge (R)".to_string()],
                all_in_levels: vec![1, 2, 6],
                respect_levels: vec![3, 6, 9],
                item_breakpoints: vec![
                    ItemBreakpoint { item_name: "Blade of the Ruined King".to_string(), item_id: 3153, when_enemy_completes: "She wins every trade now - play for team".to_string(), when_you_complete: "Stridebreaker lets you stick to her".to_string() },
                ],
                rune_advice: "Conqueror. Triumph + Tenacity.".to_string(),
                summoner_spells: "Ghost + Flash".to_string(),
                wave_strategy: "Push and crash. She can't freeze against you.".to_string(),
                proxy_safe: true,
                freeze_ok: false,
                level_1_cheese: true,
            },
        );

        // ==================== CAMILLE (164) MATCHUPS ====================
        db.insert(
            (164, 24), // Camille vs Jax
            MatchupInfo {
                my_champion: 164,
                enemy_champion: 24,
                difficulty: MatchupDifficulty::Even,
                early_game: "Level 1-2 you win with passive shield. Don't let him stack passive for free.".to_string(),
                mid_game: "Hookshot in, proc passive, hookshot out. Never extended trade.".to_string(),
                late_game: "Split push race. You have better TP plays, he has better duel.".to_string(),
                key_abilities: vec!["Counter Strike (E)".to_string(), "Relentless Assault (Passive)".to_string()],
                all_in_levels: vec![2, 3, 6],
                respect_levels: vec![6, 11],
                item_breakpoints: vec![
                    ItemBreakpoint { item_name: "Divine Sunderer".to_string(), item_id: 6632, when_enemy_completes: "He outduels you - play for team objectives".to_string(), when_you_complete: "You can short trade and win".to_string() },
                ],
                rune_advice: "Grasp. Shield Bash + Bone Plating.".to_string(),
                summoner_spells: "Flash + TP".to_string(),
                wave_strategy: "Freeze if ahead. He can't break it pre-6.".to_string(),
                proxy_safe: true,
                freeze_ok: true,
                level_1_cheese: true,
            },
        );

        db.insert(
            (164, 122), // Camille vs Darius
            MatchupInfo {
                my_champion: 164,
                enemy_champion: 122,
                difficulty: MatchupDifficulty::Unfavorable,
                early_game: "Respect level 1-2. His passive beats your shield.".to_string(),
                mid_game: "Short trades only. Hookshot in, Q2 true damage, hookshot out.".to_string(),
                late_game: "You teamfight better. Force skirmishes, don't 1v1.".to_string(),
                key_abilities: vec!["Apprehend (E)".to_string(), "Decimate (Q)".to_string(), "Noxian Guillotine (R)".to_string()],
                all_in_levels: vec![6],
                respect_levels: vec![1, 3, 6],
                item_breakpoints: vec![
                    ItemBreakpoint { item_name: "Stridebreaker".to_string(), item_id: 6631, when_enemy_completes: "He can slow you and run you down".to_string(), when_you_complete: "You can escape after trading".to_string() },
                ],
                rune_advice: "Fleet Footwork for sustain. Resolve secondary.".to_string(),
                summoner_spells: "Flash + TP".to_string(),
                wave_strategy: "Let him push. Farm under tower. Crash at 6 and recall.".to_string(),
                proxy_safe: false,
                freeze_ok: false,
                level_1_cheese: false,
            },
        );

        // ==================== GANGPLANK (41) MATCHUPS ====================
        db.insert(
            (41, 24), // GP vs Jax
            MatchupInfo {
                my_champion: 41,
                enemy_champion: 24,
                difficulty: MatchupDifficulty::Favorable,
                early_game: "Q him on cooldown. Grasp procs win trades. Barrel chains zone him.".to_string(),
                mid_game: "At 6, your ult zones his all-in. Barrel + Q poke from distance.".to_string(),
                late_game: "Level 13 you destroy waves. Split push, ult other lanes.".to_string(),
                key_abilities: vec!["Counter Strike (E)".to_string(), "Leap Strike (Q)".to_string()],
                all_in_levels: vec![1, 6, 13],
                respect_levels: vec![6, 11],
                item_breakpoints: vec![
                    ItemBreakpoint { item_name: "Trinity Force".to_string(), item_id: 3078, when_enemy_completes: " irrelevant".to_string(), when_you_complete: "Your Q2 barrels one-shot waves".to_string() },
                ],
                rune_advice: "Grasp. Resolve secondary for Second Wind.".to_string(),
                summoner_spells: "Flash + TP".to_string(),
                wave_strategy: "Push and harass under tower. He can't farm under turret well.".to_string(),
                proxy_safe: true,
                freeze_ok: true,
                level_1_cheese: true,
            },
        );

        db.insert(
            (41, 114), // GP vs Fiora
            MatchupInfo {
                my_champion: 41,
                enemy_champion: 114,
                difficulty: MatchupDifficulty::Unfavorable,
                early_game: "She Q's through your barrels for free. Place them defensively.".to_string(),
                mid_game: "Never let her parry your barrel. She wins every all-in.".to_string(),
                late_game: "Group and ult. Don't split against her.".to_string(),
                key_abilities: vec!["Lunge (Q)".to_string(), "Riposte (W)".to_string(), "Grand Challenge (R)".to_string()],
                all_in_levels: vec![13],
                respect_levels: vec![1, 3, 6],
                item_breakpoints: vec![
                    ItemBreakpoint { item_name: "Ravenous Hydra".to_string(), item_id: 3074, when_enemy_completes: "She heals your poke - play safe".to_string(), when_you_complete: " irrelevant".to_string() },
                ],
                rune_advice: "Grasp. Biscuits for mana sustain.".to_string(),
                summoner_spells: "Flash + TP".to_string(),
                wave_strategy: "Push and group. She destroys you in side lanes.".to_string(),
                proxy_safe: false,
                freeze_ok: false,
                level_1_cheese: false,
            },
        );

        // ==================== KENNEN (85) MATCHUPS ====================
        db.insert(
            (85, 24), // Kennen vs Jax
            MatchupInfo {
                my_champion: 85,
                enemy_champion: 24,
                difficulty: MatchupDifficulty::Favorable,
                early_game: "Poke with W passive. Don't let him leap on you.".to_string(),
                mid_game: "At 6, your ult wins the all-in if he engages.".to_string(),
                late_game: "Group for 5v5s. You teamfight, he splits.".to_string(),
                key_abilities: vec!["Leap Strike (Q)".to_string(), "Counter Strike (E)".to_string()],
                all_in_levels: vec![3, 6],
                respect_levels: vec![6, 11],
                item_breakpoints: vec![
                    ItemBreakpoint { item_name: "Divine Sunderer".to_string(), item_id: 6632, when_enemy_completes: "He outduels you - never 1v1".to_string(), when_you_complete: " irrelevant".to_string() },
                ],
                rune_advice: "Summon Aery or Phase Rush. Domination secondary.".to_string(),
                summoner_spells: "Flash + TP".to_string(),
                wave_strategy: "Push and roam. Your ult is too valuable in skirmishes.".to_string(),
                proxy_safe: false,
                freeze_ok: false,
                level_1_cheese: false,
            },
        );

        // ==================== ORNN (516) MATCHUPS ====================
        db.insert(
            (516, 114), // Ornn vs Fiora
            MatchupInfo {
                my_champion: 516,
                enemy_champion: 114,
                difficulty: MatchupDifficulty::Unfavorable,
                early_game: "She Q's through your W auto. Play safe and scale.".to_string(),
                mid_game: "Your teamfight is better. Group at 6.".to_string(),
                late_game: "Upgrade your team's items. Be the tank.".to_string(),
                key_abilities: vec!["Lunge (Q)".to_string(), "Riposte (W)".to_string(), "Grand Challenge (R)".to_string()],
                all_in_levels: vec![6],
                respect_levels: vec![1, 3, 6],
                item_breakpoints: vec![
                    ItemBreakpoint { item_name: "Divine Sunderer".to_string(), item_id: 6632, when_enemy_completes: "She destroys you 1v1".to_string(), when_you_complete: " irrelevant".to_string() },
                ],
                rune_advice: "Grasp. Inspiration secondary for biscuits.".to_string(),
                summoner_spells: "Flash + TP".to_string(),
                wave_strategy: "Push and group. Never split against Fiora.".to_string(),
                proxy_safe: false,
                freeze_ok: false,
                level_1_cheese: false,
            },
        );

        // Add more matchups as needed...
        // This is a seed database — in production it would be loaded from the cloud API
    }
}
