use axum::{Router, extract::DefaultBodyLimit, routing::{get, post, put}};
use std::{env, sync::Arc, collections::HashMap};
use tower_http::cors::CorsLayer;
use tokio::sync::RwLock;

use crate::handlers::crossword::{generate_crossword_r2_handler, AppState};
use crate::handlers::r2_handler::{generate_upload_urls_handler, r2_health_check_handler};
use crate::handlers::sse::progress_stream;
use crate::handlers::log::log_attempts_handler;
use crate::handlers::participants::claim_participant_handler;
use crate::handlers::progress::{
    get_state_handler, post_attempts_handler, put_learning_handler, put_progress_handler, put_puzzle_handler,
};
use crate::models::progress::ProgressSessions;

mod models;
mod handlers;
mod services;
mod error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync + 'static>> {
    // Environment setup
    if env::var("RUST_LOG").is_err() {
        unsafe {
            env::set_var("RUST_LOG", "info");
        }
    }

    println!("Initializing server...");

    // Create shared HTTP client for external requests
    let client = Arc::new(reqwest::Client::new());

    // Create progress sessions for SSE tracking
    let progress_sessions: ProgressSessions = Arc::new(RwLock::new(HashMap::new()));

    // Create shared state
    let app_state = AppState {
        client,
        progress_sessions,
    };

    // Configure Axum router
    let app = Router::new()
        .route("/generate-upload-urls", post(generate_upload_urls_handler))
        .route("/generate-crossword-r2", post(generate_crossword_r2_handler))
        .route("/r2/health", get(r2_health_check_handler))
        // SSE progress tracking
        .route("/progress", get(progress_stream))
        // 評価用の解答ログ（CSVに追記）
        .route("/log/attempts", post(log_attempts_handler))
        .route("/participants/claim", post(claim_participant_handler))
        // 参加者の進捗（端末とサーバの同期。docs/server-progress-design.md）
        .route("/participants/{id}/state", get(get_state_handler))
        .route("/participants/{id}/attempts", post(post_attempts_handler))
        .route("/participants/{id}/learning", put(put_learning_handler))
        .route("/participants/{id}/puzzles/{puzzle_id}", put(put_puzzle_handler))
        .route("/participants/{id}/progress/{puzzle_id}", put(put_progress_handler))
        .layer(CorsLayer::permissive())
        .layer(DefaultBodyLimit::disable())
        .with_state(app_state);

    // Server configuration
    let port = env::var("PORT")
        .unwrap_or_else(|_| "12000".to_string());
    let addr = format!("0.0.0.0:{}", port);

    // 進捗の保存先を先に開いておく（開けなくても生成などはそのまま動く）
    let _ = crate::services::progress_db::global();

    println!("Starting server on {}", addr);

    // Start server
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
