use anyhow::{anyhow, Result};
use reqwest::Client;
use std::env;
use std::time::Duration;

use common_models::word_analyzer::TextRequest;
use common_models::token::RemoteTokens;

/// Configuration for word_analyzer service
const DEFAULT_WORD_ANALYZER_URL: &str = "http://localhost:3000";
const REQUEST_TIMEOUT_SECS: u64 = 30;

/// Send text to word_analyzer for tokenization
pub(crate) async fn analyze_text(
    client: &Client,
    text: String,
    lang: &str,
) -> Result<RemoteTokens> {
    let word_analyzer_url = env::var("WORD_ANALYZER_URL")
        .unwrap_or_else(|_| DEFAULT_WORD_ANALYZER_URL.to_string());

    let endpoint = format!{
        "{}/tokenize_{}",
        word_analyzer_url,
        if lang == "en" { "english" } else { "japanese" },
    };
    let request = TextRequest { text };

    match send_request(client, &endpoint, &request).await {
        Ok(tokens) => return Ok(tokens),
        Err(_) => return Err(crate::error::word_analyzer_unavailable_error())
    }
}

/// Send a single request to word_analyzer
async fn send_request(
    client: &Client,
    endpoint: &str,
    request: &TextRequest,
) -> Result<RemoteTokens> {
    let response = client
        .post(endpoint)
        .json(request)
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .send()
        .await?;

    if response.status().is_success() {
        let tokens: RemoteTokens = response.json().await?;
        Ok(tokens)
    } else {
        Err(anyhow!("word_analyzer returned status: {}", response.status()))
    }
}