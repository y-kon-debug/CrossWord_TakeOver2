use anyhow::{anyhow, Result};
use axum::{
    extract::{Multipart, State},
    http::StatusCode,
    response::Json,
};
use crossword_generator::CrosswordPuzzle;
use std::{collections::HashMap, sync::Arc};

use crate::{
    error::error_to_response, model::analyzer::{Position, RemoteTokens, Token}, models::{request::ParsedRequest, response::CrosswordResponse}, services::{crossword_generation::generate_crossword, text_extraction::extract_texts_parallel, word_analyzer_client::analyze_text}, utils::{file_handling::save_temp_file, validation::validate_request}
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
    let texts = extract_texts_parallel(request.urls, request.files).await
        ?.iter()
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .map(|x| x.to_string())
        .collect::<Vec<String>>();

    if texts.is_empty() {
        return Err(anyhow!("No meaningful text could be extracted from the provided sources"));
    }

    // Step 4: Send to word_analyzer for tokenization
    // let analyze_futures: Vec<_> = texts.into_iter()
    //     .map(|x| {
    //         tokio::task::spawn_blocking(|| analyze_text(&client, x))
    //     })
    //     .collect();

    // // なんか型推論効かなかったのでここでVec<Result<RemoteToken>>であることを確定させる。
    // let analyze_results  = futures::future::join_all(analyze_futures).await;
    // let analyzed_texts = analyze_results
    //     .into_iter()
    //     .filter(|x| x.is_ok())
    //     .map(|x| x.unwrap())
    //     .filter(|x| !x.tokens.is_empty())
    //     .collect::<Vec<RemoteTokens>>();
    let mut analyzed_texts: Vec<RemoteTokens> = Vec::new();
    for text in &texts {
        match analyze_text(&client, text.clone()).await {
            Ok(remote_tokens) => analyzed_texts.push(remote_tokens),
            Err(_) => {},
        };
    }

    if analyzed_texts.is_empty() {
        return Err(anyhow!("word_analyzer returned no tokens for crossword generation"));
    }

    // TODO: tf-idf and convert to Tokens from RemoteTokens
    // tf = 対象単語の出現回数 / 文章内の総単語数
    // idf = log_2(全文書数 / 対象単語を含む文章数)
    let mut document_frequency: HashMap<String, u32> = HashMap::new();
    analyzed_texts
        .iter()
        .for_each(|x| {
            x.tokens.iter().for_each(|remote_token| {
                match document_frequency.get(&remote_token.word) {
                    Some(count) => document_frequency.insert(remote_token.word.to_string(), count+1),
                    None => document_frequency.insert(remote_token.word.to_string(), 1)
                };
            });
        });
    let text_counts = analyzed_texts.len() as f64;
    
    let mut unfiltered_tokens_with_text: Vec<(Token, String)> = Vec::new();
    for (text, remote_tokens) in texts.iter().zip(analyzed_texts.iter()) {
        for remote_token in &remote_tokens.tokens {
            let tf = remote_token.count as f64 / remote_tokens.tokens.len() as f64;
            let idf = (text_counts / *document_frequency.get(&remote_token.word).unwrap_or(&1u32) as f64).log2();

            let positions = remote_token.positions
                .iter()
                .map(|x| Position{
                    char_range: x.char_start..x.char_end,
                    byte_range: x.byte_start..x.byte_end,
                })
                .collect();
            let token = Token {
                word: remote_token.word.clone(),
                katakana: remote_token.katakana.clone(),
                importance: tf * idf,
                positions: positions,
            };
            unfiltered_tokens_with_text.push((token, text.clone()));
        }
    }

    let unfiltered_tokens: Vec<Token> = unfiltered_tokens_with_text
        .iter()
        .map(|(token, _)| token.clone())
        .collect();

    // println!("---Extracted Tokens---");
    // let mut debug_tokens = tokens.clone();
    // debug_tokens.sort_by(|a, b| a.importance.total_cmp(&b.importance));
    // for token in debug_tokens {
    //     println!{"{}({}): {}", token.word, token.katakana, token.importance};
    // }
    // println!("---Extracted Tokens---");
    let n = unfiltered_tokens.len() as f64;
    let mean: f64 = unfiltered_tokens.iter().map(|x| x.importance).sum();
    let ss = unfiltered_tokens
        .iter()
        .map(|x| (x.importance - mean).powf(2.0) / n)
        .sum::<f64>()
        .sqrt();

    let filtered_tokens_with_text: Vec<(Token, String)> = unfiltered_tokens_with_text
        .into_iter()
        .filter(|(x, _)| x.katakana.chars().count() >= 2)
        .filter(|(x, _)| {
            if analyzed_texts.len() == 1_usize {
                true
            }
            else {
                let d = (x.importance - mean) / ss + 50f64;
                40f64 <= d
            }
        })
        .collect();

    let tokens: Vec<Token> = filtered_tokens_with_text
        .iter()
        .map(|(token, _)| token.clone())
        .collect();

    println!("---Extracted Tokens---");
    let mut debug_tokens = tokens.clone();
    debug_tokens.sort_by(|a, b| a.importance.total_cmp(&b.importance));
    for token in debug_tokens {
        println!{"{}({}): {}", token.word, token.katakana, token.importance};
    }
    println!("---Extracted Tokens---");
    
    // Step 5: Extract context for each token
    println!("Extracting context for tokens...");
    let contexts = extract_contexts_for_tokens(&filtered_tokens_with_text);

    // Step 6: Generate crossword puzzle
    println!("Generating crossword puzzle...");
    let crossword_result = generate_crossword(tokens, contexts).await?;

    println!("Crossword generation completed successfully");

    Ok(crossword_result)
}

/// Extract surrounding context for each token from the original text
/// Returns a vector of context strings with the same length as tokens
fn extract_contexts_for_tokens(
    tokens_with_text: &[(Token, String)],
) -> Vec<String> {
    const CONTEXT_RADIUS: usize = 75; // Characters before and after the word

    tokens_with_text
        .iter()
        .map(|(token, text)| {
            // Use the first position if multiple positions exist
            if let Some(position) = token.positions.first() {
                let char_start = position.char_range.start;
                let char_end = position.char_range.end;

                // Get characters before and after the target word
                let chars: Vec<char> = text.chars().collect();
                let text_len = chars.len();

                // Calculate context boundaries
                let context_start = char_start.saturating_sub(CONTEXT_RADIUS);
                let context_end = std::cmp::min(char_end + CONTEXT_RADIUS, text_len);

                // Extract context
                if context_start < text_len && context_end <= text_len && context_start < context_end {
                    let context_chars = &chars[context_start..context_end];
                    let context = context_chars.iter().collect::<String>();

                    // Clean up the context (remove extra whitespace)
                    context.split_whitespace()
                        .collect::<Vec<&str>>()
                        .join(" ")
                        .trim()
                        .to_string()
                } else {
                    // Fallback: use word itself if context extraction fails
                    token.word.clone()
                }
            } else {
                // Fallback: use word itself if no positions available
                token.word.clone()
            }
        })
        .collect()
}