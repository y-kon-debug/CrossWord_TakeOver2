//! 参加者IDの登録（同じIDを別の人が使わないようにする）。
//!
//! 参加者IDを使う端末を登録する。端末は、ブラウザが最初に作るランダムな「端末キー」で見分ける。
//! - そのIDに合言葉があるとき（passcodes.csv）: まだ登録されていない端末は、合言葉が合えば登録する
//!   （1台目も含む。別の端末やブラウザのデータを消した後でも、合言葉で続きができる）
//! - 合言葉が無いとき: 最初に使った1台だけを登録し、別の端末からは断る（記録が別人と混ざるのを防ぐ）
//!
//! 登録先: LOG_DIR（未設定なら起動したフォルダの `logs`）の `participants.csv`（1行に1台。同じIDの行が複数あってよい）
//! 実験担当者が端末の登録を取り消したいときは、その行を消せばよい。

use axum::{http::StatusCode, Json};
use chrono::Local;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{env, path::PathBuf, sync::OnceLock};
use tokio::{fs::OpenOptions, io::AsyncWriteExt, sync::Mutex};

use crate::services::passcodes;
use crate::services::study_condition::condition_for;

/// 同時に同じIDが申し込まれても、二重に登録されないよう1件ずつ処理する。
static REGISTRY_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

const MAX_PARTICIPANT_ID_CHARS: usize = 32;
const CSV_HEADER: &str = "参加者ID,端末キー,登録日時";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClaimRequest {
    pub participant_id: String,
    pub device_token: String,
    /// 新しい端末で使い始めるときの合言葉
    #[serde(default)]
    pub passcode: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ClaimResult {
    /// この端末を新しく登録する（合言葉が合った、または合言葉の無いIDの1台目）
    New,
    /// この端末で登録済み
    Same,
    /// 合言葉の無いIDで、別の端末で登録済み
    Taken,
    /// 合言葉のあるIDで、この端末は未登録。合言葉の入力が要る
    PasscodeRequired,
    /// 合言葉が違う
    WrongPasscode,
}

fn registry_path() -> PathBuf {
    let dir = env::var("LOG_DIR").unwrap_or_else(|_| "logs".to_string());
    PathBuf::from(dir).join("participants.csv")
}

/// 参加者IDを正規化する（フロントと同じ規則: 前後の空白を除き大文字、英数字と - _ のみ、1〜32文字）。
pub fn normalize_id(raw: &str) -> Option<String> {
    let id = raw.trim().to_uppercase();
    let ok = !id.is_empty()
        && id.chars().count() <= MAX_PARTICIPANT_ID_CHARS
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    ok.then_some(id)
}

/// 端末キーとして妥当か（英数字と - のみ、16〜64文字）。
pub fn valid_token(token: &str) -> bool {
    (16..=64).contains(&token.len())
        && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// 登録簿（CSV の中身）から (参加者ID, 端末キー) を取り出す。見出し・空行・BOM は飛ばす。
pub fn parse_registry(text: &str) -> Vec<(String, String)> {
    text.trim_start_matches('\u{feff}')
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut cells = line.split(',');
            let id = cells.next()?.trim();
            let token = cells.next()?.trim();
            (!id.is_empty()).then(|| (id.to_uppercase(), token.to_string()))
        })
        .collect()
}

/// 登録簿と合言葉に対して、このIDをこの端末で使ってよいかを決める。
/// passcode_on_file: このIDの合言葉（無ければ None）／given: 入力された合言葉
pub fn decide(
    registry: &[(String, String)],
    id: &str,
    token: &str,
    passcode_on_file: Option<&str>,
    given: Option<&str>,
) -> ClaimResult {
    if registry.iter().any(|(rid, t)| rid == id && t == token) {
        return ClaimResult::Same;
    }
    match (passcode_on_file, given.map(str::trim).filter(|g| !g.is_empty())) {
        (Some(code), Some(g)) if passcodes::passcode_matches(code, g) => ClaimResult::New,
        (Some(_), Some(_)) => ClaimResult::WrongPasscode,
        (Some(_), None) => ClaimResult::PasscodeRequired,
        (None, _) if registry.iter().any(|(rid, _)| rid == id) => ClaimResult::Taken,
        (None, _) => ClaimResult::New,
    }
}

/// この端末キーが、この参加者IDの端末として登録されているか（進捗の読み書きの本人確認）。
pub async fn is_registered_device(id: &str, token: &str) -> bool {
    if !valid_token(token) {
        return false;
    }
    match tokio::fs::read_to_string(registry_path()).await {
        Ok(text) => parse_registry(&text).iter().any(|(rid, t)| rid == id && t == token),
        Err(_) => false,
    }
}

fn error(status: StatusCode, code: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({ "error": code })))
}

/// POST /participants/claim
pub async fn claim_participant_handler(
    Json(req): Json<ClaimRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let id = normalize_id(&req.participant_id)
        .ok_or_else(|| error(StatusCode::BAD_REQUEST, "invalid participantId"))?;
    let token = req.device_token.trim();
    if !valid_token(token) {
        return Err(error(StatusCode::BAD_REQUEST, "invalid deviceToken"));
    }

    let _guard = REGISTRY_LOCK.get_or_init(|| Mutex::new(())).lock().await;
    let path = registry_path();

    let text = match tokio::fs::read_to_string(&path).await {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            eprintln!("[参加者] 登録簿を読めません: {}", e);
            return Err(error(StatusCode::INTERNAL_SERVER_ERROR, "registry unavailable"));
        }
    };

    // 評価実験の出題方式（適応／固定）。画面はこれを見て、おすすめ難易度を出すかを決める
    let condition = condition_for(&id).await.as_str();
    let passcode = passcodes::passcode_for(&id).await;
    let registry = parse_registry(&text);
    let known_device = registry.iter().any(|(rid, t)| rid == &id && t == token);
    if !known_device && passcode.is_some() && req.passcode.is_some() && passcodes::is_locked(&id) {
        println!("[参加者] {} は合言葉の間違いが続いたため、しばらく受け付けません", id);
        return Err(error(StatusCode::TOO_MANY_REQUESTS, "locked"));
    }

    match decide(&registry, &id, token, passcode.as_deref(), req.passcode.as_deref()) {
        ClaimResult::Same => Ok(Json(json!({ "status": "ok", "participantId": id, "condition": condition }))),
        ClaimResult::Taken => {
            println!("[参加者] {} は別の端末で登録済みのため断りました", id);
            Err(error(StatusCode::CONFLICT, "taken"))
        }
        ClaimResult::PasscodeRequired => Err(error(StatusCode::UNAUTHORIZED, "passcode_required")),
        ClaimResult::WrongPasscode => {
            passcodes::record_failure(&id);
            println!("[参加者] {} の合言葉が違います", id);
            Err(error(StatusCode::FORBIDDEN, "wrong_passcode"))
        }
        ClaimResult::New => {
            passcodes::clear_failures(&id);
            let registered_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
            let write = async {
                if let Some(dir) = path.parent() {
                    tokio::fs::create_dir_all(dir).await?;
                }
                let mut file = OpenOptions::new().create(true).append(true).open(&path).await?;
                if text.is_empty() {
                    file.write_all("\u{feff}".as_bytes()).await?;
                    file.write_all(format!("{}\r\n", CSV_HEADER).as_bytes()).await?;
                } else if !text.ends_with('\n') {
                    // 手で編集して最後の改行が消えていても、行がつながらないようにする
                    file.write_all(b"\r\n").await?;
                }
                file.write_all(format!("{},{},{}\r\n", id, token, registered_at).as_bytes())
                    .await?;
                file.flush().await?;
                Ok::<(), std::io::Error>(())
            };
            match write.await {
                Ok(()) => {
                    let nth = registry.iter().filter(|(rid, _)| rid == &id).count() + 1;
                    println!("[参加者] {} の端末を登録しました（{}台目）", id, nth);
                    Ok(Json(json!({ "status": "registered", "participantId": id, "condition": condition })))
                }
                Err(e) => {
                    eprintln!("[参加者] 登録に失敗: {}", e);
                    Err(error(StatusCode::INTERNAL_SERVER_ERROR, "registry unavailable"))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_like_the_frontend() {
        assert_eq!(normalize_id("  p01 "), Some("P01".into()));
        assert_eq!(normalize_id("lab_a-3"), Some("LAB_A-3".into()));
        assert_eq!(normalize_id(""), None);
        assert_eq!(normalize_id("P 01"), None);
        assert_eq!(normalize_id("P01,x"), None);
        assert_eq!(normalize_id(&"A".repeat(33)), None);
    }

    #[test]
    fn rejects_bad_tokens() {
        assert!(valid_token("0123456789abcdef"));
        assert!(!valid_token("short"));
        assert!(!valid_token("0123456789abcdef,x"));
    }

    #[test]
    fn decides_new_same_taken() {
        let text = "\u{feff}参加者ID,端末キー,登録日時\r\nP01,tok-aaaaaaaaaaaaaaaa,2026-12-09 09:00:00\r\n\r\n";
        let reg = parse_registry(text);
        assert_eq!(reg.len(), 1);
        assert_eq!(decide(&reg, "P01", "tok-aaaaaaaaaaaaaaaa", None, None), ClaimResult::Same);
        assert_eq!(decide(&reg, "P01", "tok-bbbbbbbbbbbbbbbb", None, None), ClaimResult::Taken);
        assert_eq!(decide(&reg, "P02", "tok-bbbbbbbbbbbbbbbb", None, None), ClaimResult::New);
    }

    #[test]
    fn passcode_lets_new_devices_in() {
        let reg = parse_registry("参加者ID,端末キー,登録日時
P01,tok-aaaaaaaaaaaaaaaa,x
");
        let other = "tok-bbbbbbbbbbbbbbbb";
        // 登録済みの端末は合言葉なしで通る
        assert_eq!(decide(&reg, "P01", "tok-aaaaaaaaaaaaaaaa", Some("123456"), None), ClaimResult::Same);
        // 新しい端末は合言葉が要る（1台目も同じ）
        assert_eq!(decide(&reg, "P01", other, Some("123456"), None), ClaimResult::PasscodeRequired);
        assert_eq!(decide(&reg, "P02", other, Some("123456"), Some(" ")), ClaimResult::PasscodeRequired);
        assert_eq!(decide(&reg, "P01", other, Some("123456"), Some("000000")), ClaimResult::WrongPasscode);
        assert_eq!(decide(&reg, "P01", other, Some("123456"), Some("123456")), ClaimResult::New);
        assert_eq!(decide(&reg, "P02", other, Some("123456"), Some("123456")), ClaimResult::New);
    }

    /// 実際にファイルへ登録し、同じ端末は通し、別の端末は断ることを確かめる。
    #[tokio::test]
    async fn registers_then_rejects_other_devices() {
        let dir = std::env::temp_dir().join(format!("participants-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::env::set_var("LOG_DIR", &dir);

        let claim = |id: &str, token: &str| {
            claim_participant_handler(Json(ClaimRequest {
                participant_id: id.into(),
                device_token: token.into(),
                passcode: None,
            }))
        };
        let claim_with = |id: &str, token: &str, code: &str| {
            claim_participant_handler(Json(ClaimRequest {
                participant_id: id.into(),
                device_token: token.into(),
                passcode: Some(code.into()),
            }))
        };
        let a = "aaaaaaaaaaaaaaaa";
        let b = "bbbbbbbbbbbbbbbb";

        let first = claim("p01", a).await.unwrap();
        assert_eq!(first.0["status"], "registered");
        assert_eq!(first.0["participantId"], "P01");
        assert_eq!(first.0["condition"], "adaptive"); // conditions.csv が無ければ適応
        assert_eq!(claim("P01", a).await.unwrap().0["status"], "ok");
        assert_eq!(claim(" p01 ", b).await.unwrap_err().0, StatusCode::CONFLICT);
        assert_eq!(claim("P02", b).await.unwrap().0["status"], "registered");
        assert_eq!(claim("P01", "short").await.unwrap_err().0, StatusCode::BAD_REQUEST);

        let text = std::fs::read_to_string(dir.join("participants.csv")).unwrap();
        assert!(text.starts_with('\u{feff}'));
        assert_eq!(parse_registry(&text).len(), 2);

        // 合言葉を登録すると、P01 を別の端末でも使える（登録簿に2台目が増える）
        std::fs::write(dir.join("passcodes.csv"), "参加者ID,合言葉\nP01,123456\n").unwrap();
        assert_eq!(claim("P01", b).await.unwrap_err().0, StatusCode::UNAUTHORIZED);
        assert_eq!(claim_with("P01", b, "999999").await.unwrap_err().0, StatusCode::FORBIDDEN);
        assert_eq!(claim_with("P01", b, "123456").await.unwrap().0["status"], "registered");
        assert_eq!(claim("P01", b).await.unwrap().0["status"], "ok");
        assert_eq!(claim("P01", a).await.unwrap().0["status"], "ok");
        assert!(is_registered_device("P01", b).await);
        assert!(!is_registered_device("P01", "cccccccccccccccc").await);
        let text = std::fs::read_to_string(dir.join("participants.csv")).unwrap();
        assert_eq!(parse_registry(&text).len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn hand_edited_lowercase_ids_still_match() {
        let reg = parse_registry("参加者ID,端末キー,登録日時\np01,tok-aaaaaaaaaaaaaaaa,x\n");
        assert_eq!(decide(&reg, "P01", "tok-bbbbbbbbbbbbbbbb", None, None), ClaimResult::Taken);
    }
}
