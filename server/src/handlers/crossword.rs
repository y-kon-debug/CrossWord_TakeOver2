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
    for text in texts {
        match analyze_text(&client, text).await {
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
    
    let unfiltered_tokens: Vec<Token> = analyzed_texts
        .into_iter()
        .map(|remote_tokens| {
            remote_tokens.tokens
                .iter()
                .map(|x| {
                    let tf = x.count as f64 / remote_tokens.tokens.len() as f64;
                    let idf = (text_counts / *document_frequency.get(&x.word).unwrap_or(&1u32) as f64).log2();

                    let positions = x.positions
                        .iter()
                        .map(|x| Position{
                            char_range: x.char_start..x.char_end,
                            byte_range: x.byte_start..x.byte_end,
                        })
                        .collect();
                    Token {
                        word: x.word.clone(),
                        katakana: x.katakana.clone(),
                        importance: tf * idf,
                        positions: positions,
                    }
                })
                .collect::<Vec<Token>>()
        })
        .flatten()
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

    let tokens: Vec<Token> = unfiltered_tokens
        .into_iter()
        .filter(|x| x.katakana.chars().count() >= 2)
        .filter(|x| {
            let d = (x.importance - mean) / ss + 50f64;
            // 40f64 <= d && d <= 80f64
            40f64 <= d
        })
        .collect();

    println!("---Extracted Tokens---");
    let mut debug_tokens = tokens.clone();
    debug_tokens.sort_by(|a, b| a.importance.total_cmp(&b.importance));
    for token in debug_tokens {
        println!{"{}({}): {}", token.word, token.katakana, token.importance};
    }
    println!("---Extracted Tokens---");
    
    // Step 5: Generate crossword puzzle
    println!("Generating crossword puzzle...");
    let crossword_result = generate_crossword(tokens).await?;

    println!("Crossword generation completed successfully");

    Ok(crossword_result)
}