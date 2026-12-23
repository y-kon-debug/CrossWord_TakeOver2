//! パズル生成の記録を CSV に追記する（評価実験の分析用）。
//!
//! 1回の生成ごとに1行: 誰に・どの単元で・どの難易度と出題方式で・どの語を候補にし、
//! どの語が盤面に入ったか（それぞれ、その時点の学習者の到達度つき）。
//! 解答の記録（attempts.csv）とはパズルIDで突き合わせられる。
//!
//! 保存先: LOG_DIR（未設定なら起動したフォルダの `logs`）の `puzzles.csv`

use chrono::Local;
use std::{collections::HashMap, env, path::PathBuf, sync::OnceLock};
use tokio::{fs::OpenOptions, io::AsyncWriteExt, sync::Mutex};

use crate::handlers::log::csv_field;
use crate::models::request::TermEntry;
use crate::services::study_condition::StudyCondition;
use crate::services::term_list::LearnerZone;

static LOG_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

const CSV_HEADER: &str = "生成日時,参加者ID,パズルID,講義ID,難易度,おすすめ難易度,出題方式,語の選び方,候補の語数,盤面の語数,盤面の語,候補の語";

/// 1回の生成の記録。
pub struct GenerationRecord<'a> {
    pub participant_id: &'a str,
    pub puzzle_id: &'a str,
    pub lecture_id: &'a str,
    pub difficulty: &'a str,
    pub recommended_difficulty: &'a str,
    pub condition: StudyCondition,
    /// "出題語リスト" または "TF-IDF"
    pub selection: &'a str,
    /// 盤面の候補にした語（表記）
    pub candidates: Vec<String>,
    /// 盤面に入った語の読み
    pub board_readings: Vec<String>,
}

fn log_path() -> PathBuf {
    let dir = env::var("LOG_DIR").unwrap_or_else(|_| "logs".to_string());
    PathBuf::from(dir).join("puzzles.csv")
}

/// 語の一覧を「語(到達度) / 語(到達度)」の形にする。到達度はリクエストの出題語リストから引く。
fn describe(words: &[String], zone_of: &dyn Fn(&str) -> Option<LearnerZone>) -> String {
    words
        .iter()
        .map(|w| match zone_of(w) {
            Some(z) => format!("{}({})", w, z.label()),
            None => w.clone(),
        })
        .collect::<Vec<_>>()
        .join(" / ")
}

/// 1回分の記録を CSV の1行（改行込み）にする。
pub fn to_csv_line(record: &GenerationRecord, terms: &[TermEntry], generated_at: &str) -> String {
    let by_term: HashMap<&str, &TermEntry> = terms.iter().map(|t| (t.term.as_str(), t)).collect();
    let by_reading: HashMap<&str, &TermEntry> = terms.iter().map(|t| (t.reading.as_str(), t)).collect();

    // 盤面の語は読みで届くので、出題語リストの表記に戻して書く（リストに無い語は読みのまま）
    let board_terms: Vec<String> = record
        .board_readings
        .iter()
        .map(|r| by_reading.get(r.as_str()).map(|t| t.term.clone()).unwrap_or_else(|| r.clone()))
        .collect();
    let zone_of = |w: &str| by_term.get(w).map(|t| LearnerZone::of(t));

    let cells = [
        csv_field(generated_at),
        csv_field(record.participant_id),
        csv_field(record.puzzle_id),
        csv_field(record.lecture_id),
        csv_field(record.difficulty),
        csv_field(record.recommended_difficulty),
        csv_field(record.condition.label()),
        csv_field(record.selection),
        record.candidates.len().to_string(),
        board_terms.len().to_string(),
        csv_field(&describe(&board_terms, &zone_of)),
        csv_field(&describe(&record.candidates, &zone_of)),
    ];
    format!("{}\r\n", cells.join(","))
}

/// 記録を追記する。書けなくても生成そのものは止めない（エラーは表示だけ）。
pub async fn append(record: &GenerationRecord<'_>, terms: &[TermEntry]) {
    let line = to_csv_line(record, terms, &Local::now().format("%Y-%m-%d %H:%M:%S").to_string());
    let _guard = LOG_LOCK.get_or_init(|| Mutex::new(())).lock().await;
    let path = log_path();
    let write = async {
        if let Some(dir) = path.parent() {
            tokio::fs::create_dir_all(dir).await?;
        }
        let is_new = tokio::fs::metadata(&path).await.map(|m| m.len() == 0).unwrap_or(true);
        let mut file = OpenOptions::new().create(true).append(true).open(&path).await?;
        if is_new {
            file.write_all("\u{feff}".as_bytes()).await?;
            file.write_all(format!("{}\r\n", CSV_HEADER).as_bytes()).await?;
        }
        file.write_all(line.as_bytes()).await?;
        file.flush().await?;
        Ok::<(), std::io::Error>(())
    };
    match write.await {
        Ok(()) => println!("[生成記録] {} に追記しました", path.display()),
        Err(e) => eprintln!("[生成記録] 書き込みに失敗しました: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_lists_board_and_candidates_with_zones() {
        let terms = vec![
            TermEntry { term: "探索木".into(), reading: "タンサクギ".into(), level: "basic".into(), zone: Some("boundary".into()), mastery: Some(0.5), attempts: 2 },
            TermEntry { term: "状態空間".into(), reading: "ジョウタイクウカン".into(), level: "basic".into(), zone: Some("known".into()), mastery: Some(0.9), attempts: 3 },
            TermEntry { term: "遷移".into(), reading: "センイ".into(), level: "advanced".into(), ..Default::default() },
        ];
        let record = GenerationRecord {
            participant_id: "P01",
            puzzle_id: "generated-1",
            lecture_id: "basicai2026:search-basics",
            difficulty: "normal",
            recommended_difficulty: "easy",
            condition: StudyCondition::Adaptive,
            selection: "出題語リスト",
            candidates: vec!["探索木".into(), "状態空間".into(), "遷移".into()],
            board_readings: vec!["タンサクギ".into(), "センイ".into()],
        };
        let line = to_csv_line(&record, &terms, "2026-12-22 10:00:00");
        assert!(line.ends_with("\r\n"));
        assert!(line.contains(",normal,easy,適応,出題語リスト,3,2,"));
        assert!(line.contains("探索木(境界) / 遷移(未出題)"));
        assert!(line.contains("探索木(境界) / 状態空間(既知) / 遷移(未出題)"));
        // 列数は見出しと同じ
        assert_eq!(line.trim_end().split(',').count(), CSV_HEADER.split(',').count());
    }
}
