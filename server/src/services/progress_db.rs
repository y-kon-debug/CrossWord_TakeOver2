//! 参加者の進捗の保存先（SQLite、`LOG_DIR/crossword.db`）。
//!
//! 端末の localStorage にあった学習データ（単元・語・解答）、パズル本体、解きかけの盤面を
//! 参加者ごとに保存する。同じ参加者IDなら、別の端末でも続きができる。
//! 一次データは解答（attempts、追記のみ・端末で付けたIDで二重登録を防ぐ）で、到達度はそこから計算する。
//! 中身は画面のデータの形（JSON）のまま保存し、サーバは到達度の計算に要る項目だけを読む。
//!
//! 設計: docs/server-progress-design.md

use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Map, Value};
use std::{collections::HashMap, env, path::PathBuf, sync::Mutex, sync::OnceLock};

use super::mastery::Attempt;

/// 1回で受け付ける解答の最大件数（異常な大量送信の防止）。
pub const MAX_ATTEMPTS_PER_REQUEST: usize = 2000;
/// パズル本体・盤面など、1つの JSON の最大サイズ。
pub const MAX_JSON_BYTES: usize = 2_000_000;

pub struct ProgressDb {
    conn: Mutex<Connection>,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS attempts (
    participant_id TEXT NOT NULL,
    id             TEXT NOT NULL,
    concept_id     TEXT NOT NULL,
    lecture_id     TEXT NOT NULL,
    client_ts      INTEGER NOT NULL,
    received_at    INTEGER NOT NULL,
    body           TEXT NOT NULL,
    PRIMARY KEY (participant_id, id)
);
CREATE TABLE IF NOT EXISTS learning_meta (
    participant_id TEXT PRIMARY KEY,
    lectures       TEXT NOT NULL,
    concepts       TEXT NOT NULL,
    updated_at     INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS puzzles (
    participant_id TEXT NOT NULL,
    id             TEXT NOT NULL,
    body           TEXT NOT NULL,
    saved_at       INTEGER NOT NULL,
    PRIMARY KEY (participant_id, id)
);
CREATE TABLE IF NOT EXISTS progress (
    participant_id TEXT NOT NULL,
    puzzle_id      TEXT NOT NULL,
    progress       TEXT,
    meta           TEXT,
    updated_at     INTEGER NOT NULL,
    PRIMARY KEY (participant_id, puzzle_id)
);
";

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// 画面のIDとして妥当か（パズルID・解答ID。英数字と - _ : . のみ、1〜100文字）。
pub fn valid_key(s: &str) -> bool {
    (1..=100).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_:.".contains(c))
}

impl ProgressDb {
    pub fn open(path: &std::path::Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).ok();
        }
        let conn = Connection::open(path).with_context(|| format!("{} を開けません", path.display()))?;
        Self::init(conn)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        // 書き込みの途中で止まっても壊れにくく、読み書きが重なっても待たされにくい設定
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self { conn: Mutex::new(conn) })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// 解答を追加する。同じIDの解答は二重に入れない。入れた件数を返す。
    /// 形が正しくない解答（ID・概念ID・時刻・正誤が無い）は飛ばす。
    pub fn insert_attempts(&self, participant_id: &str, attempts: &[Value]) -> Result<usize> {
        let mut conn = self.conn();
        let tx = conn.transaction()?;
        let received = now_ms();
        let mut inserted = 0;
        {
            let mut stmt = tx.prepare(
                "INSERT OR IGNORE INTO attempts (participant_id, id, concept_id, lecture_id, client_ts, received_at, body)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            for raw in attempts {
                let Ok(a) = serde_json::from_value::<Attempt>(raw.clone()) else { continue };
                if !valid_key(&a.id) || a.concept_id.is_empty() || a.concept_id.len() > 200 {
                    continue;
                }
                let body = raw.to_string();
                if body.len() > 10_000 {
                    continue;
                }
                inserted += stmt.execute(params![participant_id, a.id, a.concept_id, a.lecture_id, a.timestamp, received, body])?;
            }
        }
        tx.commit()?;
        Ok(inserted)
    }

    /// 単元と語の一覧を保存する（画面が持っている全体で置き換える）。
    pub fn put_learning_meta(&self, participant_id: &str, lectures: &Value, concepts: &Value) -> Result<()> {
        self.conn().execute(
            "INSERT INTO learning_meta (participant_id, lectures, concepts, updated_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(participant_id) DO UPDATE SET lectures = ?2, concepts = ?3, updated_at = ?4",
            params![participant_id, lectures.to_string(), concepts.to_string(), now_ms()],
        )?;
        Ok(())
    }

    /// パズル本体を保存する（同じIDなら置き換える）。
    pub fn put_puzzle(&self, participant_id: &str, puzzle_id: &str, body: &Value) -> Result<()> {
        self.conn().execute(
            "INSERT INTO puzzles (participant_id, id, body, saved_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(participant_id, id) DO UPDATE SET body = ?3, saved_at = ?4",
            params![participant_id, puzzle_id, body.to_string(), now_ms()],
        )?;
        Ok(())
    }

    /// 解きかけの盤面と語ごとの計測値を保存する。保存済みのほうが新しければ何もしない（false を返す）。
    /// progress が null ならリセットされた（盤面が白紙）ことを表す。
    pub fn put_progress(&self, participant_id: &str, puzzle_id: &str, progress: &Value, meta: &Value, updated_at: i64) -> Result<bool> {
        let to_text = |v: &Value| (!v.is_null()).then(|| v.to_string());
        let changed = self.conn().execute(
            "INSERT INTO progress (participant_id, puzzle_id, progress, meta, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(participant_id, puzzle_id) DO UPDATE SET progress = ?3, meta = ?4, updated_at = ?5
             WHERE excluded.updated_at >= progress.updated_at",
            params![participant_id, puzzle_id, to_text(progress), to_text(meta), updated_at],
        )?;
        Ok(changed > 0)
    }

    /// 参加者の保存分をまとめて返す（端末の読み込み用）。
    pub fn state(&self, participant_id: &str) -> Result<Value> {
        let conn = self.conn();
        let parse = |s: String| serde_json::from_str::<Value>(&s).unwrap_or(Value::Null);

        let meta: Option<(String, String)> = conn
            .query_row(
                "SELECT lectures, concepts FROM learning_meta WHERE participant_id = ?1",
                params![participant_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let (lectures, concepts) = match meta {
            Some((l, c)) => (parse(l), parse(c)),
            None => (json!([]), json!([])),
        };

        let mut stmt = conn.prepare("SELECT body FROM attempts WHERE participant_id = ?1 ORDER BY client_ts, rowid")?;
        let attempts: Vec<Value> = stmt
            .query_map(params![participant_id], |r| r.get::<_, String>(0))?
            .filter_map(|r| r.ok().map(parse))
            .collect();

        let mut puzzles = Map::new();
        let mut stmt = conn.prepare("SELECT id, body FROM puzzles WHERE participant_id = ?1")?;
        for row in stmt.query_map(params![participant_id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
            let (id, body) = row?;
            puzzles.insert(id, parse(body));
        }

        let mut progress = Map::new();
        let mut stmt = conn.prepare("SELECT puzzle_id, progress, meta, updated_at FROM progress WHERE participant_id = ?1")?;
        for row in stmt.query_map(params![participant_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, Option<String>>(2)?, r.get::<_, i64>(3)?))
        })? {
            let (id, p, m, at) = row?;
            progress.insert(
                id,
                json!({ "progress": p.map(parse), "meta": m.map(parse), "updatedAt": at }),
            );
        }

        Ok(json!({
            "lectures": lectures,
            "concepts": concepts,
            "attempts": attempts,
            "puzzles": puzzles,
            "progress": progress,
        }))
    }

    /// 到達度の計算用に、参加者の解答と語の長さ（概念ID → 読みの文字数）を返す。
    pub fn attempts_for_mastery(&self, participant_id: &str) -> Result<(Vec<Attempt>, HashMap<String, usize>)> {
        let conn = self.conn();
        let mut stmt = conn.prepare("SELECT body FROM attempts WHERE participant_id = ?1 ORDER BY client_ts, rowid")?;
        let attempts: Vec<Attempt> = stmt
            .query_map(params![participant_id], |r| r.get::<_, String>(0))?
            .filter_map(|r| r.ok().and_then(|s| serde_json::from_str(&s).ok()))
            .collect();
        let concepts: Option<String> = conn
            .query_row("SELECT concepts FROM learning_meta WHERE participant_id = ?1", params![participant_id], |r| r.get(0))
            .optional()?;
        let mut lengths = HashMap::new();
        if let Some(Value::Array(list)) = concepts.and_then(|s| serde_json::from_str(&s).ok()) {
            for c in list {
                if let (Some(id), Some(term)) = (c["id"].as_str(), c["term"].as_str()) {
                    // 画面は term.length（UTF-16 の長さ）。読みはカタカナなので文字数と同じ
                    lengths.insert(id.to_string(), term.encode_utf16().count());
                }
            }
        }
        Ok((attempts, lengths))
    }
}

static GLOBAL: OnceLock<Option<ProgressDb>> = OnceLock::new();

/// サーバの保存先（`LOG_DIR/crossword.db`）。開けなければ None（進捗の保存なしで動き続ける）。
pub fn global() -> Option<&'static ProgressDb> {
    GLOBAL
        .get_or_init(|| {
            let dir = env::var("LOG_DIR").unwrap_or_else(|_| "logs".to_string());
            let path = PathBuf::from(dir).join("crossword.db");
            match ProgressDb::open(&path) {
                Ok(db) => {
                    println!("[進捗] 保存先: {}", path.display());
                    Some(db)
                }
                Err(e) => {
                    eprintln!("[進捗] 保存先を開けません（進捗はサーバに保存されません）: {:#}", e);
                    None
                }
            }
        })
        .as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt(id: &str, concept: &str, ts: i64) -> Value {
        json!({ "id": id, "userId": "P01", "conceptId": concept, "lectureId": "u", "timestamp": ts,
                "correct": true, "mistakeCount": 0, "usedAdditionalHint": false, "revealedAnswer": false })
    }

    #[test]
    fn stores_and_returns_participant_state() {
        let db = ProgressDb::open_in_memory().unwrap();
        // 同じIDは二重に入らない。形の悪いものは飛ばす。参加者ごとに分かれる
        let n = db
            .insert_attempts("P01", &[attempt("a1", "u::タンサク", 2), attempt("a2", "u::ノード", 1), attempt("a1", "u::タンサク", 2), json!({"id": "x"})])
            .unwrap();
        assert_eq!(n, 2);
        assert_eq!(db.insert_attempts("P01", &[attempt("a1", "u::タンサク", 2)]).unwrap(), 0);
        db.insert_attempts("P02", &[attempt("a1", "u::タンサク", 5)]).unwrap();

        db.put_learning_meta("P01", &json!([{"id": "u", "puzzleIds": ["z1"]}]), &json!([{"id": "u::タンサク", "term": "タンサク"}])).unwrap();
        db.put_puzzle("P01", "z1", &json!({"id": "z1", "title": "t"})).unwrap();
        assert!(db.put_progress("P01", "z1", &json!({"grid": []}), &json!({"wordMistakes": {}}), 100).unwrap());
        // 古い保存は新しい保存を上書きしない
        assert!(!db.put_progress("P01", "z1", &json!(null), &json!(null), 50).unwrap());

        let s = db.state("P01").unwrap();
        assert_eq!(s["attempts"].as_array().unwrap().len(), 2);
        assert_eq!(s["attempts"][0]["id"], "a2"); // 時刻順
        assert_eq!(s["lectures"][0]["puzzleIds"][0], "z1");
        assert_eq!(s["puzzles"]["z1"]["title"], "t");
        assert_eq!(s["progress"]["z1"]["updatedAt"], 100);
        assert!(s["progress"]["z1"]["progress"]["grid"].is_array());

        let (attempts, lengths) = db.attempts_for_mastery("P01").unwrap();
        assert_eq!(attempts.len(), 2);
        assert_eq!(lengths["u::タンサク"], 4);
        assert_eq!(db.state("P03").unwrap()["attempts"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn keys_are_checked() {
        assert!(valid_key("generated-1797951884902-w9rbira5d"));
        assert!(valid_key("att-1797951884902-abc"));
        assert!(!valid_key(""));
        assert!(!valid_key("../x"));
    }
}
