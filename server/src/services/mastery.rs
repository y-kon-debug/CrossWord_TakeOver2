//! 学習到達度（既知・境界・未知）の計算。画面の `webcrossword/src/utils/mastery.ts` と同じ計算をする。
//!
//! サーバに保存した解答（attempts）から、語ごとの到達度を求めて適応出題に使う
//! （端末から送られた値に頼らない）。定数や式を変えるときは、画面側と両方を直し、
//! 共通のテスト用データ `webcrossword/src/utils/mastery.fixture.json` で結果がそろうことを確かめる。

use chrono::{Local, TimeZone};
use serde::Deserialize;
use std::collections::HashMap;

pub const HINT_PENALTY: f64 = 0.35;
pub const MISTAKE_PENALTY: f64 = 0.15;
pub const MAX_COUNTED_MISTAKES: u32 = 3;
pub const CROSSING_WEIGHT: f64 = 0.3;
pub const MAX_TIME_PENALTY: f64 = 0.2;
pub const MS_PER_CHAR_BUDGET: f64 = 3000.0;
pub const KNOWN_THRESHOLD: f64 = 0.75;
pub const BOUNDARY_THRESHOLD: f64 = 0.35;
pub const EMA_ALPHA: f64 = 0.6;
pub const AFTER_REVEAL_CAP: f64 = 0.5;

/// 1回の解答（画面の Attempt と同じ形の JSON）。
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Attempt {
    pub id: String,
    pub concept_id: String,
    #[serde(default)]
    pub lecture_id: String,
    pub timestamp: i64,
    pub correct: bool,
    #[serde(default)]
    pub mistake_count: u32,
    #[serde(default)]
    pub used_additional_hint: bool,
    #[serde(default)]
    pub revealed_answer: bool,
    #[serde(default)]
    pub answer_seen_at: Option<i64>,
    #[serde(default)]
    pub solve_time_ms: Option<f64>,
    #[serde(default)]
    pub crossing_ratio: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MasteryState {
    pub concept_id: String,
    pub mastery: f64,
    /// "known" / "boundary" / "unknown"
    pub zone: &'static str,
    pub attempt_count: u32,
}

fn clamp01(n: f64) -> f64 {
    n.clamp(0.0, 1.0)
}

pub fn time_penalty(solve_time_ms: Option<f64>, word_length: usize) -> f64 {
    let Some(t) = solve_time_ms else { return 0.0 };
    if word_length == 0 {
        return 0.0;
    }
    let budget = word_length as f64 * MS_PER_CHAR_BUDGET;
    if t <= budget {
        return 0.0;
    }
    (((t - budget) / budget) * MAX_TIME_PENALTY).min(MAX_TIME_PENALTY)
}

/// 2つの時刻（UNIX ミリ秒）が、サーバの時間帯で同じ日か。
/// 画面は端末の時間帯で判定する（参加者とサーバが同じ時間帯にいる前提）。
pub fn is_same_local_day(a: i64, b: i64) -> bool {
    match (Local.timestamp_millis_opt(a).single(), Local.timestamp_millis_opt(b).single()) {
        (Some(x), Some(y)) => x.date_naive() == y.date_naive(),
        _ => false,
    }
}

fn is_same_day_after_reveal(a: &Attempt) -> bool {
    a.correct
        && !a.revealed_answer
        && a.answer_seen_at.is_some_and(|seen| seen <= a.timestamp && is_same_local_day(seen, a.timestamp))
}

pub fn score_attempt(a: &Attempt, word_length: usize) -> f64 {
    if !a.correct || a.revealed_answer {
        return 0.0;
    }
    let mut s = 1.0;
    if a.used_additional_hint {
        s -= HINT_PENALTY;
    }
    s -= a.mistake_count.min(MAX_COUNTED_MISTAKES) as f64 * MISTAKE_PENALTY;
    s -= a.crossing_ratio.unwrap_or(0.0) * CROSSING_WEIGHT;
    s -= time_penalty(a.solve_time_ms, word_length);
    if is_same_day_after_reveal(a) {
        s = f64::min(s, AFTER_REVEAL_CAP);
    }
    clamp01(s)
}

pub fn classify_zone(mastery: f64) -> &'static str {
    if mastery >= KNOWN_THRESHOLD {
        "known"
    } else if mastery >= BOUNDARY_THRESHOLD {
        "boundary"
    } else {
        "unknown"
    }
}

/// 時刻順の解答に「その語の答えを最後に見た時刻」を補う（別のパズルで答えを見た分も含める）。
fn with_answer_seen_at(sorted: &[Attempt]) -> Vec<Attempt> {
    let mut last_seen: HashMap<&str, i64> = HashMap::new();
    sorted
        .iter()
        .map(|a| {
            let before = last_seen.get(a.concept_id.as_str()).copied();
            let seen = match (before, a.answer_seen_at) {
                (Some(x), Some(y)) => Some(x.max(y)),
                (x, y) => x.or(y),
            };
            if a.revealed_answer {
                last_seen.insert(&a.concept_id, seen.map_or(a.timestamp, |s| s.max(a.timestamp)));
            } else if let Some(s) = seen {
                last_seen.insert(&a.concept_id, s);
            }
            Attempt { answer_seen_at: seen, ..a.clone() }
        })
        .collect()
}

/// 語ごとの到達度を求める。word_length_of は概念IDから語の長さ（読みの文字数）を返す。
pub fn compute_mastery_states(attempts: &[Attempt], word_length_of: impl Fn(&str) -> usize) -> Vec<MasteryState> {
    let mut by_concept: Vec<(String, Vec<Attempt>)> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for a in attempts {
        let i = *index.entry(a.concept_id.clone()).or_insert_with(|| {
            by_concept.push((a.concept_id.clone(), Vec::new()));
            by_concept.len() - 1
        });
        by_concept[i].1.push(a.clone());
    }
    by_concept
        .into_iter()
        .map(|(concept_id, mut list)| {
            list.sort_by_key(|a| a.timestamp); // 安定な並べ替え（同時刻は記録順）
            let list = with_answer_seen_at(&list);
            let len = word_length_of(&concept_id);
            let mut ema = score_attempt(&list[0], len);
            for a in &list[1..] {
                ema = EMA_ALPHA * score_attempt(a, len) + (1.0 - EMA_ALPHA) * ema;
            }
            let mastery = clamp01(ema);
            MasteryState { concept_id, mastery, zone: classify_zone(mastery), attempt_count: list.len() as u32 }
        })
        .collect()
}

/// 概念ID（単元ID + 語の読み）。画面の conceptIdFor と同じ形。
/// 画面は NFKC で全角半角をそろえるが、出題語リストの読みは全角カタカナなので、ここでは前後の空白と英字の大小だけそろえる。
pub fn concept_id_for(lecture_id: &str, reading: &str) -> String {
    format!("{}::{}", lecture_id, reading.trim().to_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Concept {
        id: String,
        term: String,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Expected {
        concept_id: String,
        mastery: f64,
        zone: String,
        attempt_count: u32,
    }
    #[derive(Deserialize)]
    struct Fixture {
        concepts: Vec<Concept>,
        attempts: Vec<Attempt>,
        expected: Vec<Expected>,
    }

    /// 画面と同じテスト用データで、同じ到達度になること。
    #[test]
    fn matches_the_frontend_fixture() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../webcrossword/src/utils/mastery.fixture.json");
        let fx: Fixture = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let len: HashMap<String, usize> = fx.concepts.iter().map(|c| (c.id.clone(), c.term.chars().count())).collect();
        let states = compute_mastery_states(&fx.attempts, |id| len.get(id).copied().unwrap_or(1));
        assert_eq!(states.len(), fx.expected.len());
        for e in &fx.expected {
            let s = states.iter().find(|s| s.concept_id == e.concept_id).unwrap();
            assert!((s.mastery - e.mastery).abs() < 1e-5, "{}: {} != {}", e.concept_id, s.mastery, e.mastery);
            assert_eq!(s.zone, e.zone, "{}", e.concept_id);
            assert_eq!(s.attempt_count, e.attempt_count);
        }
    }
}
