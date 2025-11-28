use axum::{
    routing::post,
    Router,
};
use std::{env, sync::Arc};
use tower_http::cors::CorsLayer;
use word_analyzer::{
    handlers::tokenize_handler,
    services::MorphologicalWebAnalyzer,
    utils::load_dictionary,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ログレベル設定
    if env::var("RUST_LOG").is_err() {
        env::set_var("RUST_LOG", "info");
    }

    println!("Loading dictionary...");
    let dict = load_dictionary()?;
    let analyzer = Arc::new(MorphologicalWebAnalyzer::new(dict));
    println!("Dictionary loaded successfully.");

    // Axumルーター設定
    let app = Router::new()
        .route("/tokenize", post(tokenize_handler))
        .layer(CorsLayer::permissive())
        .with_state(analyzer);

    // ポート設定
    let port = env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{}", port);

    println!("Starting server on {}", addr);

    // サーバー起動
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}