use axum::{extract::State, response::Json};
use std::sync::Arc;
use crate::models::{TextRequest, TokenResponse};
use crate::services::EnglishPosClient;
use super::tokenize::AppError;

pub async fn tokenize_english_handler(
    State(client): State<Arc<EnglishPosClient>>,
    Json(req): Json<TextRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    if req.text.trim().is_empty() {
        return Ok(Json(TokenResponse::new(vec![])));
    }

    let tokens = client.extract_noun_tokens(&req.text).await
        .unwrap_or_else(|e| {
            eprintln!("English service error: {}", e);
            vec![] // Graceful fallback
        });

    Ok(Json(TokenResponse::new(tokens)))
}
