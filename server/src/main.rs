use axum::{Router, extract::DefaultBodyLimit, routing::post};
use std::{env, sync::Arc};
use tower_http::{cors::CorsLayer, limit::{RequestBodyLimit, RequestBodyLimitLayer}};

use crate::handlers::crossword::generate_crossword_handler;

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

    // Configure Axum router
    let app = Router::new()
        .route("/generate-crossword", post(generate_crossword_handler))
        .layer(CorsLayer::permissive())
        .layer(DefaultBodyLimit::disable())
        .with_state(client);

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
