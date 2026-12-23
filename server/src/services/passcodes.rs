//! 参加者IDごとの合言葉（新しい端末で続きをするときの本人確認）。
//!
//! 実験担当者が `cargo run --release --bin passcodes -- P01..P20` で作り、IDカードに印刷して配る。
//! 保存先: LOG_DIR（未設定なら起動したフォルダの `logs`）の `passcodes.csv`（参加者ID,合言葉）。
//! 合言葉が登録されているIDは、まだ登録されていない端末で使い始めるときに合言葉が要る（1台目も含む）。
//! 合言葉が無いIDは、これまでどおり最初の1台だけで使える。

// 一部は合言葉を作るコマンド（src/bin/passcodes.rs）だけが使う
#![allow(dead_code)]

use rand::Rng;
use std::{
    collections::HashMap,
    env,
    path::PathBuf,
    sync::Mutex,
    sync::OnceLock,
    time::{Duration, Instant},
};

use crate::handlers::participants::normalize_id;

pub const CSV_HEADER: &str = "参加者ID,合言葉";
/// 合言葉の桁数（数字）。
pub const PASSCODE_DIGITS: usize = 6;
/// この回数だけ続けて間違えたら、しばらくそのIDの合言葉を受け付けない（総当たりの防止）。
const MAX_FAILURES: usize = 10;
const LOCK_WINDOW: Duration = Duration::from_secs(60 * 60);

pub fn passcodes_path() -> PathBuf {
    let dir = env::var("LOG_DIR").unwrap_or_else(|_| "logs".to_string());
    PathBuf::from(dir).join("passcodes.csv")
}

/// 合言葉の表（CSV の中身）を読む。見出し・空行・BOM・形の悪い行は飛ばす。同じIDは後の行を使う。
pub fn parse_passcodes(text: &str) -> HashMap<String, String> {
    text.trim_start_matches('\u{feff}')
        .lines()
        .filter_map(|line| {
            let mut cells = line.split(',');
            let id = normalize_id(cells.next()?)?;
            let code = cells.next()?.trim();
            (!code.is_empty() && code != "合言葉").then(|| (id, code.to_string()))
        })
        .collect()
}

/// このIDの合言葉（登録されていなければ None）。ファイルは毎回読み直す（担当者が書き換えてもすぐ反映）。
pub async fn passcode_for(id: &str) -> Option<String> {
    let text = tokio::fs::read_to_string(passcodes_path()).await.ok()?;
    parse_passcodes(&text).remove(id)
}

/// 入力された合言葉が合っているか（前後の空白と全角数字は許す）。
pub fn passcode_matches(on_file: &str, given: &str) -> bool {
    let normalize = |s: &str| -> String {
        s.trim()
            .chars()
            .map(|c| match c {
                '０'..='９' => char::from_u32(c as u32 - '０' as u32 + '0' as u32).unwrap_or(c),
                _ => c,
            })
            .collect()
    };
    let (a, b) = (normalize(on_file), normalize(given));
    // 長さと中身を、途中で打ち切らずに比べる
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn generate_passcode() -> String {
    let mut rng = rand::thread_rng();
    (0..PASSCODE_DIGITS).map(|_| char::from(b'0' + rng.gen_range(0..10u8))).collect()
}

static FAILURES: OnceLock<Mutex<HashMap<String, Vec<Instant>>>> = OnceLock::new();

fn failures() -> std::sync::MutexGuard<'static, HashMap<String, Vec<Instant>>> {
    FAILURES.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|e| e.into_inner())
}

/// このIDが、間違いが続いて一時的に締め出されているか。
pub fn is_locked(id: &str) -> bool {
    let mut map = failures();
    let list = map.entry(id.to_string()).or_default();
    list.retain(|t| t.elapsed() < LOCK_WINDOW);
    list.len() >= MAX_FAILURES
}

pub fn record_failure(id: &str) {
    failures().entry(id.to_string()).or_default().push(Instant::now());
}

pub fn clear_failures(id: &str) {
    failures().remove(id);
}

/// "P01..P20" のような範囲、または "P05" のような1つのIDを、IDの並びにする。
pub fn expand_ids(arg: &str) -> Option<Vec<String>> {
    if let Some((from, to)) = arg.split_once("..") {
        let split = |s: &str| {
            let digits = s.chars().rev().take_while(|c| c.is_ascii_digit()).count();
            let (prefix, num) = s.split_at(s.len() - digits);
            Some((prefix.to_string(), num.parse::<u32>().ok()?, digits))
        };
        let (p1, a, width) = split(from.trim())?;
        let (p2, b, _) = split(to.trim())?;
        if p1 != p2 || a > b || b - a > 1000 {
            return None;
        }
        (a..=b).map(|n| normalize_id(&format!("{}{:0width$}", p1, n, width = width))).collect()
    } else {
        normalize_id(arg).map(|id| vec![id])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_matches_passcodes() {
        let table = parse_passcodes("\u{feff}参加者ID,合言葉\r\np01, 123456 \r\n\r\nP02,654321\nbad id,1\nP03,\n");
        assert_eq!(table.len(), 2);
        assert_eq!(table["P01"], "123456");
        assert!(passcode_matches("123456", " 123456"));
        assert!(passcode_matches("123456", "１２３４５６"));
        assert!(!passcode_matches("123456", "12345"));
        assert!(!passcode_matches("123456", "123457"));
        let code = generate_passcode();
        assert_eq!(code.len(), PASSCODE_DIGITS);
        assert!(code.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn expands_id_ranges() {
        assert_eq!(expand_ids("P01..P03").unwrap(), vec!["P01", "P02", "P03"]);
        assert_eq!(expand_ids("lab-9..lab-10").unwrap(), vec!["LAB-9", "LAB-10"]);
        assert_eq!(expand_ids("p07").unwrap(), vec!["P07"]);
        assert!(expand_ids("P03..Q04").is_none());
        assert!(expand_ids("P05..P01").is_none());
    }

    #[test]
    fn locks_after_repeated_failures() {
        let id = "LOCKTEST";
        clear_failures(id);
        for _ in 0..MAX_FAILURES {
            assert!(!is_locked(id));
            record_failure(id);
        }
        assert!(is_locked(id));
        clear_failures(id);
        assert!(!is_locked(id));
    }
}
