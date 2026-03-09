use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use std::sync::Arc;
use crate::services::MorphologicalWebAnalyzer;
use common_models::word_analyzer::TextRequest;
use common_models::token::RemoteTokens;

#[derive(Debug)]
pub struct AppError {
    pub message: String,
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        Self {
            message: err.to_string(),
        }
    }
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": self.message
            }))
        ).into_response()
    }
}

pub async fn tokenize_handler(
    State(analyzer): State<Arc<MorphologicalWebAnalyzer>>,
    Json(req): Json<TextRequest>,
) -> Result<Json<RemoteTokens>, AppError> {
    if req.text.trim().is_empty() {
        return Ok(Json(RemoteTokens::new(vec![])));
    }

    let tokens = analyzer.extract_noun_tokens(&req.text).await?;
    Ok(Json(RemoteTokens::new(tokens)))
}