use anyhow::{anyhow, Result};
use axum::{
    extract::{Multipart, State},
    http::StatusCode,
    response::Json,
};
use crossword_generator::CrosswordPuzzle;
use std::sync::Arc;

use crate::{
    error::error_to_response,
    models::{request::ParsedRequest, response::CrosswordResponse},
    services::{text_extraction::extract_texts_parallel, word_analyzer_client::analyze_text, crossword_generation::generate_crossword},
    utils::{file_handling::save_temp_file, validation::validate_request},
};

#[axum::debug_handler]
/// Main endpoint handler for crossword generation
/// Accepts multipart/form-data with URLs and PDF files
pub async fn generate_crossword_handler(
    State(client): State<Arc<reqwest::Client>>,
    multipart: Multipart,
) -> Result<Json<CrosswordResponse>, (StatusCode, String)> {
    match process_crossword_request(client, multipart).await {
        Ok(result) => {
            let response = CrosswordResponse::new(result);
            Ok(Json(response))
            // Ok(Json(res))
        },
        Err(error) => {
            let e = error_to_response(error);
            Err((e.0, e.1.to_string()))
        }
    }
}

/// Process the crossword generation request
async fn process_crossword_request(
    client: Arc<reqwest::Client>,
    mut multipart: Multipart,
) -> Result<CrosswordPuzzle> {
    // Step 1: Parse multipart data
    let mut request = ParsedRequest::new();

    while let Some(field) = multipart.next_field().await? {
        let name = field.name().unwrap_or("").to_string();

        match name.as_str() {
            name if name.starts_with("urls[") || name == "urls" => {
                // Handle URL fields
                let url = field.text().await?;
                if !url.trim().is_empty() {
                    request.urls.push(url.trim().to_string());
                }
            }
            name if name.starts_with("files[") || name == "files" => {
                // Handle file fields
                if field.file_name().is_some() {
                    // println!("filename = {:?}", field.file_name());
                    let temp_file = save_temp_file(field).await?;
                    request.files.push(temp_file);
                }
            }
            _ => {
                // Skip unknown fields
                continue;
            }
        }
    }

    // Step 2: Validate the request
    validate_request(&request.urls, &request.files)?;

    // Step 3: Extract text from all sources in parallel
    println!("Extracting text from {} URLs and {} files", request.urls.len(), request.files.len());
    let combined_text = extract_texts_parallel(request.urls, request.files).await?;

    if combined_text.trim().is_empty() {
        return Err(anyhow!("No meaningful text could be extracted from the provided sources"));
    }

    println!("Extracted {} characters of text", combined_text.len());

    // Step 4: Send to word_analyzer for tokenization
    println!("Sending text to word_analyzer for tokenization...");
    let tokens = analyze_text(&client, combined_text).await?;

    if tokens.tokens.is_empty() {
        return Err(anyhow!("word_analyzer returned no tokens for crossword generation"));
    }

    println!("Received {} tokens from word_analyzer", tokens.tokens.len());

    // Step 5: Generate crossword puzzle
    println!("Generating crossword puzzle...");
    let crossword_result = generate_crossword(tokens).await?;

    println!("Crossword generation completed successfully");

    Ok(crossword_result)
}