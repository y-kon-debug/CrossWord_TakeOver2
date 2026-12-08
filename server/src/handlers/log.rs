//! 評価用の解答ログを CSV に追記する。
//!
//! フロントから送られた解答記録（1語ごとの正誤・ミス回数・ヒント使用など）を、
//! サーバPC上の CSV ファイルに1行ずつ追記する。Excel でそのまま開けるよう、
//! 新規作成時は UTF-8 の BOM と見出し行を付ける。
//!
//! 保存先: 環境変数 LOG_DIR（未設定なら起動したフォルダの `logs`）の `attempts.csv`

use axum::{http::StatusCode, Json};
use chrono::{DateTime, Local};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{env, path::PathBuf, sync::OnceLock};
use tokio::{fs::OpenOptions, io::AsyncWriteExt, sync::Mutex};

/// 同時に届いた記録が行の途中で混ざらないよう、書き込みを1つずつにする。
static LOG_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

/// 1回の送信で受け付ける最大行数（異常な大量送信の防止）。
const MAX_ROWS_PER_BATCH: usize = 1000;
/// 参加者IDの最大文字数。
const MAX_PARTICIPANT_ID_CHARS: usize = 32;

const CSV_HEADER: &str = "受信日時,参加者ID,解答日時,講義ID,講義名,パズルID,難易度,概念ID,語,正解,ミス回数,追加ヒント使用,答え表示,解答時間(秒),習熟度,判定";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttemptLogRow {
    pub participant_id: String,
    /// 端末側で解答を記録した時刻（UNIX ミリ秒）
    pub client_timestamp: i64,
    pub lecture_id: String,
    pub lecture_title: Option<String>,
    pub puzzle_id: Option<String>,
    pub difficulty: Option<String>,
    pub concept_id: String,
    pub term: String,
    pub correct: bool,
    pub mistake_count: u32,
    pub used_additional_hint: bool,
    pub revealed_answer: bool,
    pub solve_time_ms: Option<u64>,
    /// この解答を反映した後の習熟度（0〜1）
    pub mastery: Option<f64>,
    /// この解答を反映した後の判定（known / boundary / unknown）
    pub zone: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AttemptLogBatch {
    pub rows: Vec<AttemptLogRow>,
}

fn log_path() -> PathBuf {
    let dir = env::var("LOG_DIR").unwrap_or_else(|_| "logs".to_string());
    PathBuf::from(dir).join("attempts.csv")
}

/// CSV の1セルとして安全な文字列にする。
/// - `,` `"` 改行を含む場合はダブルクォートで囲み、`"` は `""` にする
/// - `=` `+` `-` `@` で始まる値は Excel が式として実行しうるので先頭に `'` を付ける
pub fn csv_field(raw: &str) -> String {
    let mut s = raw.to_string();
    if matches!(s.chars().next(), Some('=' | '+' | '-' | '@')) {
        s.insert(0, '\'');
    }
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

fn zone_label(zone: Option<&str>) -> &'static str {
    match zone {
        Some("known") => "既知",
        Some("boundary") => "境界",
        Some("unknown") => "未知",
        _ => "",
    }
}

fn format_millis_local(ms: i64) -> String {
    DateTime::from_timestamp_millis(ms)
        .map(|t| t.with_timezone(&Local).format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_default()
}

fn flag(b: bool) -> &'static str {
    if b { "1" } else { "0" }
}

/// 1件の記録を CSV の1行（改行込み）にする。
pub fn to_csv_line(row: &AttemptLogRow, received_at: &str) -> String {
    let cells = [
        csv_field(received_at),
        csv_field(row.participant_id.trim()),
        csv_field(&format_millis_local(row.client_timestamp)),
        csv_field(&row.lecture_id),
        csv_field(row.lecture_title.as_deref().unwrap_or("")),
        csv_field(row.puzzle_id.as_deref().unwrap_or("")),
        csv_field(row.difficulty.as_deref().unwrap_or("")),
        csv_field(&row.concept_id),
        csv_field(&row.term),
        flag(row.correct).to_string(),
        row.mistake_count.to_string(),
        flag(row.used_additional_hint).to_string(),
        flag(row.revealed_answer).to_string(),
        row.solve_time_ms
            .map(|ms| format!("{:.1}", ms as f64 / 1000.0))
            .unwrap_or_default(),
        row.mastery.map(|m| format!("{:.3}", m)).unwrap_or_default(),
        zone_label(row.zone.as_deref()).to_string(),
    ];
    format!("{}\r\n", cells.join(","))
}

fn bad_request(msg: &str) -> (StatusCode, Json<Value>) {
    (StatusCode::BAD_REQUEST, Json(json!({ "error": msg })))
}

/// POST /log/attempts
pub async fn log_attempts_handler(
    Json(batch): Json<AttemptLogBatch>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if batch.rows.is_empty() {
        return Ok(Json(json!({ "written": 0 })));
    }
    if batch.rows.len() > MAX_ROWS_PER_BATCH {
        return Err(bad_request("too many rows"));
    }
    for row in &batch.rows {
        let id = row.participant_id.trim();
        if id.is_empty() || id.chars().count() > MAX_PARTICIPANT_ID_CHARS {
            return Err(bad_request("invalid participantId"));
        }
    }

    let received_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let mut text = String::new();
    for row in &batch.rows {
        text.push_str(&to_csv_line(row, &received_at));
    }

    let _guard = LOG_LOCK.get_or_init(|| Mutex::new(())).lock().await;
    let path = log_path();
    let write = async {
        if let Some(dir) = path.parent() {
            tokio::fs::create_dir_all(dir).await?;
        }
        let is_new = tokio::fs::metadata(&path).await.map(|m| m.len() == 0).unwrap_or(true);
        let mut file = OpenOptions::new().create(true).append(true).open(&path).await?;
        if is_new {
            // BOM + 見出し（Excel で日本語が文字化けしないように）
            file.write_all("\u{feff}".as_bytes()).await?;
            file.write_all(format!("{}\r\n", CSV_HEADER).as_bytes()).await?;
        }
        file.write_all(text.as_bytes()).await?;
        file.flush().await?;
        Ok::<(), std::io::Error>(())
    };

    match write.await {
        Ok(()) => {
            println!("[ログ] {} 件を {} に追記", batch.rows.len(), path.display());
            Ok(Json(json!({ "written": batch.rows.len() })))
        }
        Err(e) => {
            eprintln!("[ログ] 書き込み失敗: {}", e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "failed to write log" })),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> AttemptLogRow {
        AttemptLogRow {
            participant_id: "P01".into(),
            client_timestamp: 0,
            lecture_id: "lec-01".into(),
            lecture_title: Some("第1回, 導入".into()),
            puzzle_id: Some("gen-1".into()),
            difficulty: Some("normal".into()),
            concept_id: "lec-01::across-1".into(),
            term: "データ".into(),
            correct: true,
            mistake_count: 2,
            used_additional_hint: false,
            revealed_answer: false,
            solve_time_ms: Some(12345),
            mastery: Some(0.7),
            zone: Some("boundary".into()),
        }
    }

    #[test]
    fn quotes_fields_with_commas_and_quotes() {
        assert_eq!(csv_field("a,b"), "\"a,b\"");
        assert_eq!(csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_field("plain"), "plain");
    }

    #[test]
    fn neutralizes_formula_like_values() {
        assert_eq!(csv_field("=SUM(A1)"), "'=SUM(A1)");
        assert_eq!(csv_field("@cmd"), "'@cmd");
        assert_eq!(csv_field("+1"), "'+1");
    }

    #[test]
    fn line_has_all_columns_and_labels() {
        let line = to_csv_line(&sample(), "2026-12-09 10:00:00");
        assert!(line.ends_with("\r\n"));
        // 講義名にカンマがあってもクォートされ、列数は見出しと一致する
        assert!(line.contains("\"第1回, 導入\""));
        assert!(line.contains(",12.3,0.700,境界"));
        assert!(line.contains(",1,2,0,0,"));
    }
}
