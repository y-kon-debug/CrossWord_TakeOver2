use axum::{
    routing::post,
    Router,
};
use std::{env, sync::Arc};
use tower_http::cors::CorsLayer;
use word_analyzer::{
    handlers::{tokenize_handler, tokenize_english_handler},
    services::{MorphologicalWebAnalyzer, EnglishPosClient},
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
    let japanese_analyzer = Arc::new(MorphologicalWebAnalyzer::new(dict));
    println!("Dictionary loaded successfully.");

    // 英語クライアント初期化
    let english_service_url = env::var("ENGLISH_SERVICE_URL")
        .unwrap_or_else(|_| "http://localhost:8001".to_string());
    let english_client = Arc::new(EnglishPosClient::new(english_service_url.clone()));
    println!("English client initialized for URL: {}", english_service_url);

    // Axumルーター設定 - 複数のルートと状態
    let app = Router::new()
        .route("/tokenize_japanese", post(tokenize_handler))
        .with_state(japanese_analyzer)
        .route("/tokenize_english", post(tokenize_english_handler))
        .with_state(english_client)
        .layer(CorsLayer::permissive());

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

/*
use axum::{
    routing::post,
    Json,
    Router,
};
use serde::{Deserialize, Serialize};
use tower_http::cors::CorsLayer;

#[derive(Deserialize)]
struct TextRequest {
    text: String,
}

#[derive(Serialize)]
struct Token {
    word: String,
    katakana: String,
}

#[derive(Serialize)]
struct TokenResponse {
    tokens: Vec<Token>,
}

async fn tokenize_japanese(
    Json(_req): Json<TextRequest>,
) -> Json<TokenResponse> {
    Json(TokenResponse {
        tokens: vec![
            Token { word: "温泉".into(), katakana: "オンセン".into() },
            Token { word: "北海道".into(), katakana: "ホッカイドウ".into() },
            Token { word: "旅行".into(), katakana: "リョコウ".into() },
            Token { word: "泉質".into(), katakana: "センシツ".into() },
            Token { word: "効能".into(), katakana: "コウノウ".into() },
            Token { word: "観光".into(), katakana: "カンコウ".into() },
            Token { word: "旅館".into(), katakana: "リョカン".into() },
            Token { word: "自然".into(), katakana: "シゼン".into() },
            Token { word: "露天風呂".into(), katakana: "ロテンブロ".into() },
            Token { word: "源泉".into(), katakana: "ゲンセン".into() },
            Token { word: "入浴".into(), katakana: "ニュウヨク".into() },
            Token { word: "健康".into(), katakana: "ケンコウ".into() },
        ],
    })
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/tokenize", post(tokenize_japanese))
        .route("/tokenize_japanese", post(tokenize_japanese))
        .layer(CorsLayer::permissive());

    let addr = "0.0.0.0:3000";

    println!("Dummy word_analyzer running on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap();

    axum::serve(listener, app)
        .await
        .unwrap();
}
        */