use rusqlite::{Connection, Result as SqlResult, params};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tracing::{debug, error, info, warn};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MatchRecord {
    pub match_id: String,
    pub summoner_id: String,
    pub champion_id: i32,
    pub lane: String,
    pub win: bool,
    pub kills: i32,
    pub deaths: i32,
    pub assists: i32,
    pub cs: i32,
    pub gold: i32,
    pub damage: i32,
    pub game_duration: i64,
    pub game_version: String,
    pub timestamp: i64,
    pub items: Vec<i32>,
    pub primary_rune: i32,
    pub secondary_rune: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PerformanceStats {
    pub summoner_id: String,
    pub champion_id: i32,
    pub games_played: i32,
    pub wins: i32,
    pub avg_kills: f64,
    pub avg_deaths: f64,
    pub avg_assists: f64,
    pub avg_cs: f64,
    pub avg_gold: f64,
    pub avg_damage: f64,
    pub win_rate: f64,
    pub kda: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildRecord {
    pub champion_id: i32,
    pub lane: String,
    pub item_id: i32,
    pub item_order: i32,
    pub win_rate: f64,
    pub pick_rate: f64,
    pub sample_size: i32,
    pub patch: String,
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let db_path = Self::get_db_path()?;
        info!("Opening database at {:?}", db_path);

        let conn = Connection::open(&db_path)?;
        let db = Self { conn };
        db.initialize_tables()?;

        Ok(db)
    }

    fn get_db_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
        let app_data = dirs::data_dir()
            .ok_or("Could not find app data directory")?;
        let nexus_dir = app_data.join("NexusOverlay");
        std::fs::create_dir_all(&nexus_dir)?;
        Ok(nexus_dir.join("nexus.db"))
    }

    fn initialize_tables(&self) -> SqlResult<()> {
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS match_history (
                match_id TEXT PRIMARY KEY,
                summoner_id TEXT NOT NULL,
                champion_id INTEGER NOT NULL,
                lane TEXT NOT NULL,
                win INTEGER NOT NULL,
                kills INTEGER NOT NULL,
                deaths INTEGER NOT NULL,
                assists INTEGER NOT NULL,
                cs INTEGER NOT NULL,
                gold INTEGER NOT NULL,
                damage INTEGER NOT NULL,
                game_duration INTEGER NOT NULL,
                game_version TEXT NOT NULL,
                timestamp INTEGER NOT NULL,
                items TEXT NOT NULL,
                primary_rune INTEGER NOT NULL,
                secondary_rune INTEGER NOT NULL
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS performance_stats (
                summoner_id TEXT NOT NULL,
                champion_id INTEGER NOT NULL,
                games_played INTEGER NOT NULL,
                wins INTEGER NOT NULL,
                avg_kills REAL NOT NULL,
                avg_deaths REAL NOT NULL,
                avg_assists REAL NOT NULL,
                avg_cs REAL NOT NULL,
                avg_gold REAL NOT NULL,
                avg_damage REAL NOT NULL,
                win_rate REAL NOT NULL,
                kda REAL NOT NULL,
                PRIMARY KEY (summoner_id, champion_id)
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS build_records (
                champion_id INTEGER NOT NULL,
                lane TEXT NOT NULL,
                item_id INTEGER NOT NULL,
                item_order INTEGER NOT NULL,
                win_rate REAL NOT NULL,
                pick_rate REAL NOT NULL,
                sample_size INTEGER NOT NULL,
                patch TEXT NOT NULL,
                PRIMARY KEY (champion_id, lane, item_id, item_order, patch)
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_match_summoner ON match_history(summoner_id)",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_match_champion ON match_history(champion_id)",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_match_timestamp ON match_history(timestamp DESC)",
            [],
        )?;

        info!("Database tables initialized");
        Ok(())
    }

    pub fn insert_match(&self, record: &MatchRecord) -> SqlResult<()> {
        let items_json = serde_json::to_string(&record.items).unwrap_or_default();

        self.conn.execute(
            "INSERT OR REPLACE INTO match_history 
            (match_id, summoner_id, champion_id, lane, win, kills, deaths, assists, cs, gold, damage, 
             game_duration, game_version, timestamp, items, primary_rune, secondary_rune)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            params![
                record.match_id,
                record.summoner_id,
                record.champion_id,
                record.lane,
                record.win as i32,
                record.kills,
                record.deaths,
                record.assists,
                record.cs,
                record.gold,
                record.damage,
                record.game_duration,
                record.game_version,
                record.timestamp,
                items_json,
                record.primary_rune,
                record.secondary_rune,
            ],
        )?;

        debug!("Inserted match record: {}", record.match_id);
        Ok(())
    }

    pub fn get_matches(
        &self,
        summoner_id: &str,
        limit: i32,
    ) -> SqlResult<Vec<MatchRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT match_id, summoner_id, champion_id, lane, win, kills, deaths, assists, cs, gold, 
             damage, game_duration, game_version, timestamp, items, primary_rune, secondary_rune
             FROM match_history 
             WHERE summoner_id = ?1 
             ORDER BY timestamp DESC 
             LIMIT ?2"
        )?;

        let records = stmt.query_map(params![summoner_id, limit], |row| {
            let items_json: String = row.get(14)?;
            let items: Vec<i32> = serde_json::from_str(&items_json).unwrap_or_default();

            Ok(MatchRecord {
                match_id: row.get(0)?,
                summoner_id: row.get(1)?,
                champion_id: row.get(2)?,
                lane: row.get(3)?,
                win: row.get::<_, i32>(4)? != 0,
                kills: row.get(5)?,
                deaths: row.get(6)?,
                assists: row.get(7)?,
                cs: row.get(8)?,
                gold: row.get(9)?,
                damage: row.get(10)?,
                game_duration: row.get(11)?,
                game_version: row.get(12)?,
                timestamp: row.get(13)?,
                items,
                primary_rune: row.get(15)?,
                secondary_rune: row.get(16)?,
            })
        })?;

        records.collect()
    }

    pub fn get_champion_performance(
        &self,
        summoner_id: &str,
        champion_id: i32,
    ) -> SqlResult<Option<PerformanceStats>> {
        let mut stmt = self.conn.prepare(
            "SELECT 
                summoner_id, champion_id,
                COUNT(*) as games_played,
                SUM(CASE WHEN win = 1 THEN 1 ELSE 0 END) as wins,
                AVG(kills) as avg_kills,
                AVG(deaths) as avg_deaths,
                AVG(assists) as avg_assists,
                AVG(cs) as avg_cs,
                AVG(gold) as avg_gold,
                AVG(damage) as avg_damage,
                AVG(CASE WHEN win = 1 THEN 1.0 ELSE 0.0 END) as win_rate,
                AVG(CAST(kills + assists AS REAL) / MAX(deaths, 1)) as kda
             FROM match_history 
             WHERE summoner_id = ?1 AND champion_id = ?2"
        )?;

        let result = stmt.query_row(params![summoner_id, champion_id], |row| {
            Ok(PerformanceStats {
                summoner_id: row.get(0)?,
                champion_id: row.get(1)?,
                games_played: row.get(2)?,
                wins: row.get(3)?,
                avg_kills: row.get(4)?,
                avg_deaths: row.get(5)?,
                avg_assists: row.get(6)?,
                avg_cs: row.get(7)?,
                avg_gold: row.get(8)?,
                avg_damage: row.get(9)?,
                win_rate: row.get(10)?,
                kda: row.get(11)?,
            })
        });

        match result {
            Ok(stats) => Ok(Some(stats)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn get_overall_performance(
        &self,
        summoner_id: &str,
    ) -> SqlResult<Vec<PerformanceStats>> {
        let mut stmt = self.conn.prepare(
            "SELECT 
                summoner_id, champion_id,
                COUNT(*) as games_played,
                SUM(CASE WHEN win = 1 THEN 1 ELSE 0 END) as wins,
                AVG(kills) as avg_kills,
                AVG(deaths) as avg_deaths,
                AVG(assists) as avg_assists,
                AVG(cs) as avg_cs,
                AVG(gold) as avg_gold,
                AVG(damage) as avg_damage,
                AVG(CASE WHEN win = 1 THEN 1.0 ELSE 0.0 END) as win_rate,
                AVG(CAST(kills + assists AS REAL) / MAX(deaths, 1)) as kda
             FROM match_history 
             WHERE summoner_id = ?1
             GROUP BY champion_id
             ORDER BY games_played DESC"
        )?;

        let stats = stmt.query_map(params![summoner_id], |row| {
            Ok(PerformanceStats {
                summoner_id: row.get(0)?,
                champion_id: row.get(1)?,
                games_played: row.get(2)?,
                wins: row.get(3)?,
                avg_kills: row.get(4)?,
                avg_deaths: row.get(5)?,
                avg_assists: row.get(6)?,
                avg_cs: row.get(7)?,
                avg_gold: row.get(8)?,
                avg_damage: row.get(9)?,
                win_rate: row.get(10)?,
                kda: row.get(11)?,
            })
        })?;

        stats.collect()
    }

    pub fn insert_build_record(&self, record: &BuildRecord) -> SqlResult<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO build_records 
            (champion_id, lane, item_id, item_order, win_rate, pick_rate, sample_size, patch)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                record.champion_id,
                record.lane,
                record.item_id,
                record.item_order,
                record.win_rate,
                record.pick_rate,
                record.sample_size,
                record.patch,
            ],
        )?;

        Ok(())
    }

    pub fn get_build_records(
        &self,
        champion_id: i32,
        lane: &str,
        patch: &str,
    ) -> SqlResult<Vec<BuildRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT champion_id, lane, item_id, item_order, win_rate, pick_rate, sample_size, patch
             FROM build_records 
             WHERE champion_id = ?1 AND lane = ?2 AND patch = ?3
             ORDER BY item_order ASC, win_rate DESC"
        )?;

        let records = stmt.query_map(params![champion_id, lane, patch], |row| {
            Ok(BuildRecord {
                champion_id: row.get(0)?,
                lane: row.get(1)?,
                item_id: row.get(2)?,
                item_order: row.get(3)?,
                win_rate: row.get(4)?,
                pick_rate: row.get(5)?,
                sample_size: row.get(6)?,
                patch: row.get(7)?,
            })
        })?;

        records.collect()
    }

    pub fn get_match_count(&self, summoner_id: &str) -> SqlResult<i32> {
        let count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM match_history WHERE summoner_id = ?1",
            params![summoner_id],
            |row| row.get(0),
        )?;
        Ok(count)
    }

    pub fn get_recent_win_rate(&self, summoner_id: &str, last_n: i32) -> SqlResult<f64> {
        let win_rate: f64 = self.conn.query_row(
            "SELECT COALESCE(AVG(CASE WHEN win = 1 THEN 1.0 ELSE 0.0 END), 0.0)
             FROM (
                SELECT win FROM match_history 
                WHERE summoner_id = ?1 
                ORDER BY timestamp DESC 
                LIMIT ?2
             )",
            params![summoner_id, last_n],
            |row| row.get(0),
        )?;
        Ok(win_rate * 100.0)
    }

    pub fn get_tilt_indicator(&self, summoner_id: &str) -> SqlResult<String> {
        let recent_wr: f64 = self.conn.query_row(
            "SELECT COALESCE(AVG(CASE WHEN win = 1 THEN 1.0 ELSE 0.0 END), 0.5)
             FROM (
                SELECT win FROM match_history 
                WHERE summoner_id = ?1 
                ORDER BY timestamp DESC 
                LIMIT 5
             )",
            params![summoner_id],
            |row| row.get(0),
        )?;

        let overall_wr: f64 = self.conn.query_row(
            "SELECT COALESCE(AVG(CASE WHEN win = 1 THEN 1.0 ELSE 0.0 END), 0.5)
             FROM match_history WHERE summoner_id = ?1",
            params![summoner_id],
            |row| row.get(0),
        )?;

        if recent_wr < 0.2 && overall_wr > 0.45 {
            Ok("Tilted".to_string())
        } else if recent_wr < 0.4 && overall_wr > 0.5 {
            Ok("Struggling".to_string())
        } else if recent_wr > 0.7 {
            Ok("Hot Streak".to_string())
        } else {
            Ok("Stable".to_string())
        }
    }
}
