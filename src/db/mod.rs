use anyhow::Result;
use chrono::Utc;
use rusqlite::{Connection, params};

use crate::data::kazrus_words::KAZRUS_WORDS;

pub fn init(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS words (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            kazakh          TEXT NOT NULL,
            kaz_transcript  TEXT NOT NULL,
            russian         TEXT NOT NULL,
            rus_transcript  TEXT NOT NULL,
            english         TEXT NOT NULL,
            eng_transcript  TEXT NOT NULL,
            level           INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS progress (
            word_id         INTEGER PRIMARY KEY REFERENCES words(id),
            ease_factor     REAL    NOT NULL DEFAULT 2.5,
            interval        INTEGER NOT NULL DEFAULT 1,
            repetitions     INTEGER NOT NULL DEFAULT 0,
            due_at          TEXT    NOT NULL  -- ISO 8601 UTC
        );
    ",
    )?;
    Ok(())
}

pub fn seed(conn: &Connection) -> Result<()> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM words", [], |row| row.get(0))?;

    if count > 0 {
        return Ok(());
    }

    let now = Utc::now().to_rfc3339();

    for (kaz, kaz_tr, ru, ru_tr, en, en_tr, level) in KAZRUS_WORDS {
        let word_id: i64 = conn.query_row(
            "INSERT INTO words
                (kazakh, kaz_transcript, russian, rus_transcript, english, eng_transcript, level)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             RETURNING id",
            params![kaz, kaz_tr, ru, ru_tr, en, en_tr, level],
            |row| row.get(0),
        )?;

        conn.execute(
            "INSERT INTO progress (word_id, ease_factor, interval, repetitions, due_at)
             VALUES (?1, 2.5, 1, 0, ?2)",
            params![word_id, now],
        )?;
    }

    Ok(())
}

#[derive(Debug, Clone)]
pub struct Word {
    pub id: i64,
    pub kazakh: String,
    pub kaz_transcript: String,
    pub russian: String,
    pub rus_transcript: String,
    pub english: String,
    pub eng_transcript: String,
    pub level: u8,
}

#[derive(Debug, Clone)]
pub struct Progress {
    pub word_id: i64,
    pub ease_factor: f64,
    pub interval: i64,
    pub repetitions: i64,
    pub due_at: String,
}

#[derive(Debug, Clone)]
pub struct Card {
    pub word: Word,
    pub progress: Progress,
}

pub fn get_due_cards(conn: &Connection, levels: &[u8], limit: usize) -> Result<Vec<Card>> {
    let now = Utc::now().to_rfc3339();

    let level_filter = if levels.is_empty() {
        "1=1".to_string()
    } else {
        let placeholders = levels
            .iter()
            .enumerate()
            .map(|(i, _)| format!("?{}", i + 3))
            .collect::<Vec<_>>()
            .join(", ");
        format!("w.level IN ({})", placeholders)
    };

    let sql = format!(
        "SELECT
            w.id, w.kazakh, w.kaz_transcript,
            w.russian, w.rus_transcript,
            w.english, w.eng_transcript, w.level,
            p.ease_factor, p.interval, p.repetitions, p.due_at
         FROM words w
         JOIN progress p ON p.word_id = w.id
         WHERE p.due_at <= ?1
           AND {}
         ORDER BY p.due_at ASC
         LIMIT ?2",
        level_filter
    );

    let mut stmt = conn.prepare(&sql)?;

    let mut values: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(now), Box::new(limit as i64)];
    for &lvl in levels {
        values.push(Box::new(lvl as i64));
    }

    let params: Vec<&dyn rusqlite::ToSql> = values.iter().map(|v| v.as_ref()).collect();

    let cards = stmt
        .query_map(params.as_slice(), |row| {
            Ok(Card {
                word: Word {
                    id: row.get(0)?,
                    kazakh: row.get(1)?,
                    kaz_transcript: row.get(2)?,
                    russian: row.get(3)?,
                    rus_transcript: row.get(4)?,
                    english: row.get(5)?,
                    eng_transcript: row.get(6)?,
                    level: row.get::<_, u8>(7)?,
                },
                progress: Progress {
                    word_id: row.get(0)?,
                    ease_factor: row.get(8)?,
                    interval: row.get(9)?,
                    repetitions: row.get(10)?,
                    due_at: row.get(11)?,
                },
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(cards)
}

pub fn update_card(
    conn: &Connection,
    word_id: i64,
    ease_factor: f64,
    interval: i64,
    repetitions: i64,
) -> Result<()> {
    let due_at = (Utc::now() + chrono::Duration::days(interval)).to_rfc3339();

    conn.execute(
        "UPDATE progress
         SET ease_factor  = ?1,
             interval     = ?2,
             repetitions  = ?3,
             due_at       = ?4
         WHERE word_id    = ?5",
        params![ease_factor, interval, repetitions, due_at, word_id],
    )?;

    Ok(())
}

pub fn stats_by_level(conn: &Connection) -> Result<Vec<(u8, i64, i64)>> {
    let mut stmt = conn.prepare(
        "SELECT w.level, COUNT(*) as total,
                SUM(CASE WHEN p.repetitions > 0 THEN 1 ELSE 0 END) as seen
         FROM words w
         JOIN progress p ON p.word_id = w.id
         GROUP BY w.level
         ORDER BY w.level",
    )?;

    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, u8>(0)?, row.get(1)?, row.get(2)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(rows)
}
