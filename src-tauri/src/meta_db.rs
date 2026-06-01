use rusqlite::{params, Connection, Result};
use std::path::Path;

#[derive(Clone, Debug)]
pub struct LocalChampMeta {
    pub champion_id: i32,
    pub role: String,
    pub overview_json: String, // serialized ugg_types::overview::OverviewData
    pub matchups_json: String, // serialized ugg_types::matchups::MatchupData
    pub updated_at: i64,
}

pub struct MetaDatabase {
    conn: std::sync::Mutex<Connection>,
}

impl MetaDatabase {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS champion_meta (
                champion_id INTEGER,
                role TEXT,
                overview_json TEXT NOT NULL,
                matchups_json TEXT NOT NULL,
                updated_at INTEGER NOT NULL,
                PRIMARY KEY (champion_id, role)
            )",
            [],
        )?;
        Ok(Self { conn: std::sync::Mutex::new(conn) })
    }

    pub fn insert_meta(&self, meta: &LocalChampMeta) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO champion_meta (champion_id, role, overview_json, matchups_json, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                meta.champion_id,
                meta.role,
                meta.overview_json,
                meta.matchups_json,
                meta.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_meta(&self, champion_id: i32, role: &str) -> Result<Option<LocalChampMeta>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT champion_id, role, overview_json, matchups_json, updated_at 
             FROM champion_meta 
             WHERE champion_id = ?1 AND role = ?2"
        )?;

        let mut rows = stmt.query(params![champion_id, role])?;

        if let Some(row) = rows.next()? {
            Ok(Some(LocalChampMeta {
                champion_id: row.get(0)?,
                role: row.get(1)?,
                overview_json: row.get(2)?,
                matchups_json: row.get(3)?,
                updated_at: row.get(4)?,
            }))
        } else {
            Ok(None)
        }
    }
}
