use axum::{Router, extract::DefaultBodyLimit, routing::{get, post}};
use std::{env, sync::Arc, collections::HashMap};
use tower_http::cors::CorsLayer;
use tokio::sync::RwLock;

use crate::handlers::crossword::{generate_crossword_handler, generate_crossword_r2_handler, AppState};
use crate::handlers::r2_handler::{generate_upload_urls_handler, r2_health_check_handler};
use crate::handlers::sse::progress_stream;
use crate::models::progress::ProgressSessions;

mod model;
mod models;
mod handlers;
mod services;
mod utils;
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
        // Legacy multipart endpoint (for backward compatibility)
        .route("/generate-crossword", post(generate_crossword_handler))
        // New R2-based endpoints
        .route("/generate-upload-urls", post(generate_upload_urls_handler))
        .route("/generate-crossword-r2", post(generate_crossword_r2_handler))
        .route("/r2/health", get(r2_health_check_handler))
        // SSE progress tracking
        .route("/progress", get(progress_stream))
        .layer(CorsLayer::permissive())
        .layer(DefaultBodyLimit::disable())
        .with_state(app_state);

    // Server configuration
    let port = env::var("PORT")
        .unwrap_or_else(|_| "12000".to_string());
    let addr = format!("0.0.0.0:{}", port);

    println!("Starting server on {}", addr);

    // Start server
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
