//! 評価実験の条件（参加者ごとの出題方式）。
//!
//! - 適応（adaptive）: 学習者の語ごとの到達度に合わせて出題する語を選ぶ。単元ごとのおすすめ難易度も表示する。
//! - 固定（fixed）: 到達度を使わずに出題する（出題語リストと難易度だけで選ぶ）。
//!
//! 割り当ては実験担当者が LOG_DIR（未設定なら起動したフォルダの `logs`）の `conditions.csv` に書く:
//!
//! ```text
//! 参加者ID,出題方式
//! P01,適応
//! P02,固定
//! ```
//!
//! 出題方式は「適応」「固定」（または adaptive / fixed）。ファイルが無い・書かれていない参加者は「適応」。
//! 生成のたびに読み直すので、書き換えてもサーバを起動し直す必要はない。

use std::{env, path::PathBuf};

use crate::handlers::participants::normalize_id;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudyCondition {
    Adaptive,
    Fixed,
}

impl StudyCondition {
    /// 画面・リクエストでの表記。
    pub fn as_str(self) -> &'static str {
        match self {
            StudyCondition::Adaptive => "adaptive",
            StudyCondition::Fixed => "fixed",
        }
    }

    /// CSV に書く表記。
    pub fn label(self) -> &'static str {
        match self {
            StudyCondition::Adaptive => "適応",
            StudyCondition::Fixed => "固定",
        }
    }
}

/// 割り当てが無い参加者の出題方式。
pub const DEFAULT_CONDITION: StudyCondition = StudyCondition::Adaptive;

fn conditions_path() -> PathBuf {
    let dir = env::var("LOG_DIR").unwrap_or_else(|_| "logs".to_string());
    PathBuf::from(dir).join("conditions.csv")
}

fn parse_condition(raw: &str) -> Option<StudyCondition> {
    match raw.trim().to_lowercase().as_str() {
        "適応" | "adaptive" => Some(StudyCondition::Adaptive),
        "固定" | "fixed" => Some(StudyCondition::Fixed),
        _ => None,
    }
}

/// conditions.csv の中身から (参加者ID, 出題方式) を取り出す。見出し・空行・BOM・読めない行は飛ばす。
pub fn parse_conditions(text: &str) -> Vec<(String, StudyCondition)> {
    text.trim_start_matches('\u{feff}')
        .lines()
        .filter_map(|line| {
            let mut cells = line.split(',');
            let id = normalize_id(cells.next()?)?;
            let condition = parse_condition(cells.next()?)?;
            Some((id, condition))
        })
        .collect()
}

/// 割り当て表から、この参加者の出題方式を引く。
pub fn lookup(table: &[(String, StudyCondition)], participant_id: &str) -> StudyCondition {
    let Some(id) = normalize_id(participant_id) else {
        return DEFAULT_CONDITION;
    };
    table
        .iter()
        .rev() // 同じIDが何度も書かれていたら、最後の行を使う
        .find(|(rid, _)| *rid == id)
        .map(|(_, c)| *c)
        .unwrap_or(DEFAULT_CONDITION)
}

/// この参加者の出題方式（conditions.csv を読み直して決める）。
pub async fn condition_for(participant_id: &str) -> StudyCondition {
    match tokio::fs::read_to_string(conditions_path()).await {
        Ok(text) => lookup(&parse_conditions(&text), participant_id),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => DEFAULT_CONDITION,
        Err(e) => {
            eprintln!("[実験条件] conditions.csv を読めないため「{}」にします: {}", DEFAULT_CONDITION.label(), e);
            DEFAULT_CONDITION
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_table_and_looks_up() {
        let text = "\u{feff}参加者ID,出題方式\r\nP01,適応\r\np02,固定\r\nP03,fixed\r\nP04,不明\r\n\r\nP01,固定\r\n";
        let table = parse_conditions(text);
        assert_eq!(table.len(), 4); // 見出し・読めない値・空行は飛ばす
        assert_eq!(lookup(&table, "P01"), StudyCondition::Fixed); // 最後の行が優先
        assert_eq!(lookup(&table, " p02 "), StudyCondition::Fixed);
        assert_eq!(lookup(&table, "P03"), StudyCondition::Fixed);
        assert_eq!(lookup(&table, "P04"), DEFAULT_CONDITION);
        assert_eq!(lookup(&table, "P99"), DEFAULT_CONDITION);
        assert_eq!(lookup(&table, ""), DEFAULT_CONDITION);
    }
}
