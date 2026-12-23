//! 参加者の進捗の読み書き（端末とサーバの同期）。
//!
//! どの要求も、ヘッダ `X-Device-Token` の端末キーが、その参加者IDの端末として登録済みのときだけ受け付ける
//! （ほかの人の進捗を読んだり書き換えたりできないように）。
//!
//! - GET  /participants/{id}/state              保存分をまとめて返す
//! - POST /participants/{id}/attempts           解答を追加（同じIDは無視）
//! - PUT  /participants/{id}/learning           単元と語の一覧を保存
//! - PUT  /participants/{id}/puzzles/{puzzleId} パズル本体を保存
//! - PUT  /participants/{id}/progress/{puzzleId} 解きかけの盤面を保存（新しいものだけ）

use axum::{
    extract::Path,
    http::{HeaderMap, StatusCode},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::handlers::participants::{is_registered_device, normalize_id};
use crate::services::progress_db::{self, ProgressDb, MAX_ATTEMPTS_PER_REQUEST, MAX_JSON_BYTES};

type ApiError = (StatusCode, Json<Value>);

fn error(status: StatusCode, code: &str) -> ApiError {
    (status, Json(json!({ "error": code })))
}

/// 本人確認をして、正規化した参加者IDと保存先を返す。
async fn authorize(raw_id: &str, headers: &HeaderMap) -> Result<(String, &'static ProgressDb), ApiError> {
    let id = normalize_id(raw_id).ok_or_else(|| error(StatusCode::BAD_REQUEST, "invalid participantId"))?;
    let token = headers.get("x-device-token").and_then(|v| v.to_str().ok()).unwrap_or("").trim();
    if !is_registered_device(&id, token).await {
        return Err(error(StatusCode::FORBIDDEN, "device not registered"));
    }
    let db = progress_db::global().ok_or_else(|| error(StatusCode::SERVICE_UNAVAILABLE, "storage unavailable"))?;
    Ok((id, db))
}

/// 保存先の処理を、非同期の処理を止めないよう別スレッドで行う。
async fn run<T: Send + 'static>(f: impl FnOnce() -> anyhow::Result<T> + Send + 'static) -> Result<T, ApiError> {
    match tokio::task::spawn_blocking(f).await {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(e)) => {
            eprintln!("[進捗] 保存先の処理に失敗: {:#}", e);
            Err(error(StatusCode::INTERNAL_SERVER_ERROR, "storage error"))
        }
        Err(e) => {
            eprintln!("[進捗] 処理が中断されました: {}", e);
            Err(error(StatusCode::INTERNAL_SERVER_ERROR, "storage error"))
        }
    }
}

fn check_size(v: &Value) -> Result<(), ApiError> {
    if v.to_string().len() > MAX_JSON_BYTES {
        return Err(error(StatusCode::PAYLOAD_TOO_LARGE, "too large"));
    }
    Ok(())
}

fn check_key(key: &str) -> Result<(), ApiError> {
    if !progress_db::valid_key(key) {
        return Err(error(StatusCode::BAD_REQUEST, "invalid puzzleId"));
    }
    Ok(())
}

pub async fn get_state_handler(Path(id): Path<String>, headers: HeaderMap) -> Result<Json<Value>, ApiError> {
    let (id, db) = authorize(&id, &headers).await?;
    Ok(Json(run(move || db.state(&id)).await?))
}

#[derive(Deserialize)]
pub struct AttemptsBody {
    pub attempts: Vec<Value>,
}

pub async fn post_attempts_handler(
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<AttemptsBody>,
) -> Result<Json<Value>, ApiError> {
    let (id, db) = authorize(&id, &headers).await?;
    if body.attempts.len() > MAX_ATTEMPTS_PER_REQUEST {
        return Err(error(StatusCode::PAYLOAD_TOO_LARGE, "too many attempts"));
    }
    let inserted = run(move || db.insert_attempts(&id, &body.attempts)).await?;
    Ok(Json(json!({ "inserted": inserted })))
}

#[derive(Deserialize)]
pub struct LearningBody {
    pub lectures: Value,
    pub concepts: Value,
}

pub async fn put_learning_handler(
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<LearningBody>,
) -> Result<Json<Value>, ApiError> {
    let (id, db) = authorize(&id, &headers).await?;
    if !body.lectures.is_array() || !body.concepts.is_array() {
        return Err(error(StatusCode::BAD_REQUEST, "lectures and concepts must be arrays"));
    }
    check_size(&body.lectures)?;
    check_size(&body.concepts)?;
    run(move || db.put_learning_meta(&id, &body.lectures, &body.concepts)).await?;
    Ok(Json(json!({ "status": "ok" })))
}

pub async fn put_puzzle_handler(
    Path((id, puzzle_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, ApiError> {
    let (id, db) = authorize(&id, &headers).await?;
    check_key(&puzzle_id)?;
    if !body.is_object() {
        return Err(error(StatusCode::BAD_REQUEST, "puzzle must be an object"));
    }
    check_size(&body)?;
    run(move || db.put_puzzle(&id, &puzzle_id, &body)).await?;
    Ok(Json(json!({ "status": "ok" })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressBody {
    #[serde(default)]
    pub progress: Value,
    #[serde(default)]
    pub meta: Value,
    pub updated_at: i64,
}

pub async fn put_progress_handler(
    Path((id, puzzle_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(body): Json<ProgressBody>,
) -> Result<Json<Value>, ApiError> {
    let (id, db) = authorize(&id, &headers).await?;
    check_key(&puzzle_id)?;
    check_size(&body.progress)?;
    check_size(&body.meta)?;
    let saved = run(move || db.put_progress(&id, &puzzle_id, &body.progress, &body.meta, body.updated_at)).await?;
    Ok(Json(json!({ "status": if saved { "ok" } else { "stale" } })))
}
