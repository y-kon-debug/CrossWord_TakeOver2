use anyhow::Result;
use reqwest::Client;
use std::time::Duration;
use crate::models::{Token, TokenResponse};

pub struct EnglishPosClient {
    client: Client,
    base_url: String,
}

impl EnglishPosClient {
    pub fn new(base_url: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
        }
    }

    pub async fn extract_noun_tokens(&self, text: &str) -> Result<Vec<Token>> {
        let response = self.client
            .post(&format!("{}/tokenize", self.base_url))
            .timeout(Duration::from_secs(10))
            .json(&serde_json::json!({"text": text}))
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("HTTP request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("Service returned error: {}", response.status()));
        }

        let token_response: TokenResponse = response.json().await
            .map_err(|e| anyhow::anyhow!("JSON parse failed: {}", e))?;

        Ok(token_response.tokens)
    }
}
