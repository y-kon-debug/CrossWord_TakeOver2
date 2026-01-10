use anyhow::{anyhow, Result};
use reqwest::Client;
use std::env;
use std::time::Duration;

use crate::model::analyzer::{TextRequest, Tokens};

/// Configuration for word_analyzer service
const DEFAULT_WORD_ANALYZER_URL: &str = "http://localhost:3000";
const REQUEST_TIMEOUT_SECS: u64 = 30;
const MAX_RETRIES: usize = 3;

/// Send text to word_analyzer for tokenization
pub(crate) async fn analyze_text(
    client: &Client,
    text: String,
) -> Result<Tokens> {
    let word_analyzer_url = env::var("WORD_ANALYZER_URL")
        .unwrap_or_else(|_| DEFAULT_WORD_ANALYZER_URL.to_string());

    let endpoint = format!("{}/tokenize", word_analyzer_url);
    let request = TextRequest { text };

    // Retry logic with exponential backoff
    for attempt in 0..MAX_RETRIES {
        match send_request(client, &endpoint, &request).await {
            Ok(tokens) => return Ok(tokens),
            Err(e) => {
                if attempt == MAX_RETRIES - 1 {
                    // Last attempt failed
                    return Err(crate::error::word_analyzer_unavailable_error());
                }

                // Wait before retrying (exponential backoff)
                let delay = Duration::from_millis(1000 * (2_u64.pow(attempt as u32)));
                tokio::time::sleep(delay).await;

                eprintln!("Warning: word_analyzer request failed (attempt {}): {}", attempt + 1, e);
            }
        }
    }

    // This should never be reached due to the loop logic above
    Err(crate::error::word_analyzer_unavailable_error())
}

/// Send a single request to word_analyzer
async fn send_request(
    client: &Client,
    endpoint: &str,
    request: &TextRequest,
) -> Result<Tokens> {
    let response = client
        .post(endpoint)
        .json(request)
        .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
        .send()
        .await?;

    if response.status().is_success() {
        let tokens: Tokens = response.json().await?;
        Ok(tokens)
    } else {
        Err(anyhow!("word_analyzer returned status: {}", response.status()))
    }
}