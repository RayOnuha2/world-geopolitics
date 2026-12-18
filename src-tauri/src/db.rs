//! Fast, low-RAM SQLite save layer replacing giant world.json snapshots.

use rusqlite::{params, Connection, Result};
use crate::llm::rostra_worker::RostraPost;
use crate::sim::diplomacy_ai::WorldState;

pub struct GameDb {
    conn: Connection,
}

impl GameDb {
    pub fn open(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            CREATE TABLE IF NOT EXISTS meta (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS world_snapshots (
                turn INTEGER PRIMARY KEY,
                year INTEGER NOT NULL,
                month INTEGER NOT NULL,
                payload_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS rostra_posts (
                id INTEGER PRIMARY KEY,
                turn INTEGER NOT NULL,
                author_code TEXT NOT NULL,
                author_handle TEXT NOT NULL,
                reply_to_id INTEGER,
                body TEXT NOT NULL,
                sentiment TEXT NOT NULL
            );
            ",
        )?;
        Ok(Self { conn })
    }

    pub fn save_turn(&self, world: &WorldState) -> Result<()> {
        let json = serde_json::to_string(world).unwrap_or_default();
        self.conn.execute(
            "INSERT OR REPLACE INTO world_snapshots (turn, year, month, payload_json) VALUES (?1, ?2, ?3, ?4)",
            params![world.turn, world.year, world.month, json],
        )?;
        Ok(())
    }

    pub fn insert_rostra_post(&self, post: &RostraPost) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO rostra_posts (id, turn, author_code, author_handle, reply_to_id, body, sentiment) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                post.id,
                post.turn,
                post.author_code,
                post.author_handle,
                post.reply_to_id,
                post.body,
                post.sentiment
            ],
        )?;
        Ok(())
    }

    pub fn recent_rostra_posts(&self, limit: usize) -> Result<Vec<RostraPost>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, turn, author_code, author_handle, reply_to_id, body, sentiment
             FROM rostra_posts ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(RostraPost {
                id: row.get(0)?,
                turn: row.get(1)?,
                author_code: row.get(2)?,
                author_handle: row.get(3)?,
                reply_to_id: row.get(4)?,
                body: row.get(5)?,
                sentiment: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }
}
