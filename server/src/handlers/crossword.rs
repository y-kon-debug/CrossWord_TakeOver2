use anyhow::{anyhow, Result};
use axum::{
    extract::{State, Json as ExtractJson},
    http::StatusCode,
    response::Json,
};
use crossword_generator::CrosswordPuzzle;
use std::{collections::HashMap, sync::Arc};

use crate::{
    error::error_to_response,
    model::analyzer::{Position, RemoteTokens, Token},
    models::{
        request::{R2CrosswordRequest, R2ParsedRequest},
        response::SessionResponse,
        progress::{ProgressTracker, ProgressSessions}
    },
    handlers::sse::cleanup_session,
    services::{
        crossword_generation::generate_crossword,
        text_extraction::extract_texts_parallel,
        word_analyzer_client::analyze_text,
        r2_downloader::create_r2_downloader,
    },
};

#[derive(Clone)]
pub struct AppState {
    pub client: Arc<reqwest::Client>,
    pub progress_sessions: ProgressSessions,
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

// ================================
// R2-based Crossword Generation
// ================================

#[axum::debug_handler]
/// R2-based endpoint handler for crossword generation
/// Accepts JSON with URLs and R2 file references
/// Returns session_id immediately and processes in background
pub async fn generate_crossword_r2_handler(
    State(app_state): State<AppState>,
    ExtractJson(request): ExtractJson<R2CrosswordRequest>,
) -> Result<Json<SessionResponse>, (StatusCode, String)> {
    match create_r2_session_and_spawn_task(app_state, request).await {
        Ok(session_id) => {
            let response = SessionResponse::processing(session_id);
            Ok(Json(response))
        },
        Err(error) => {
            let e = error_to_response(error);
            Err((e.0, e.1.to_string()))
        }
    }
}

/// Create session and spawn background task for R2-based crossword generation
async fn create_r2_session_and_spawn_task(
    app_state: AppState,
    r2_request: R2CrosswordRequest,
) -> Result<String> {
    // Create progress tracker
    let (progress_tracker, _receiver) = ProgressTracker::new();
    let session_id = progress_tracker.session_id.clone();

    // Store session for SSE endpoint
    {
        let mut sessions_write = app_state.progress_sessions.write().await;
        sessions_write.insert(session_id.clone(), progress_tracker.get_sender());
    }

    // Spawn background task for processing
    let app_state_clone = app_state.clone();
    let session_id_clone = session_id.clone();
    tokio::spawn(async move {
        // Process with progress tracking
        let client = app_state_clone.client.clone();
        let result = process_r2_crossword_request_internal(client, r2_request, &progress_tracker).await;

        // Send result via SSE
        match result {
            Ok(puzzle) => {
                progress_tracker.complete_with_result(puzzle);
            }
            Err(error) => {
                progress_tracker.error_occurred(&error.to_string());
            }
        }

        // Delayed cleanup (30 seconds after completion)
        tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
        cleanup_session(&app_state_clone, &session_id_clone).await;
    });

    Ok(session_id)
}

/// Internal processing function for R2-based requests with progress updates
async fn process_r2_crossword_request_internal(
    client: Arc<reqwest::Client>,
    r2_request: R2CrosswordRequest,
    progress: &ProgressTracker,
) -> Result<CrosswordPuzzle> {
    // 早期プログレス更新（SSE接続確認用）
    progress.update("initializing", "Processing started...");
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    progress.update("parsing", "Processing R2 request...");

    // Step 1: Create R2 parsed request structure
    let mut parsed_request = R2ParsedRequest::new();
    parsed_request.urls = r2_request.urls;

    // Step 2: Download files from R2 to temporary storage
    if !r2_request.r2_files.is_empty() {
        progress.update("parsing", "Downloading files from R2...");
        println!("Downloading {} files from R2", r2_request.r2_files.len());

        // Create R2 downloader
        let r2_downloader = create_r2_downloader(client.clone());

        // Download all R2 files in parallel
        let downloaded_files = r2_downloader.download_all_r2_files(r2_request.r2_files).await
            .map_err(|e| anyhow!("Failed to download files from R2: {}", e))?;

        parsed_request.r2_files = downloaded_files;
        println!("Successfully downloaded {} files from R2", parsed_request.r2_files.len());
    }

    // Step 3: Validate the request
    parsed_request.validate_url_count()?;
    parsed_request.validate_file_count()?;

    if parsed_request.is_empty() {
        return Err(anyhow!("No input sources provided"));
    }

    // Step 4: Extract text from all sources in parallel
    progress.update("text_extraction", "Extracting text from files...");
    println!("Extracting text from {} URLs and {} files",
        parsed_request.urls.len(), parsed_request.r2_files.len());

    // Convert R2ParsedRequest to the format expected by extract_texts_parallel
    // For now, we'll use the existing extract_texts_parallel function by converting our TempFiles
    let temp_files = parsed_request.r2_files;
    let texts = extract_texts_parallel(parsed_request.urls, temp_files).await
        ?.iter()
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .map(|x| x.to_string())
        .collect::<Vec<String>>();

    if texts.is_empty() {
        return Err(anyhow!("No meaningful text could be extracted from the provided sources"));
    }

    // Step 5-7: Continue with existing text analysis pipeline
    // (This is identical to the original implementation)

    // Step 5: Send to word_analyzer for tokenization
    progress.update("word_analysis", "Analyzing words...");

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

    // TF-IDF計算開始
    progress.update("word_analysis_tfidf", "Calculating TF-IDF scores...");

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
            let dn: f64 = remote_tokens.tokens
                .iter()
                .map(|x| x.count as f64)
                .sum();
            // 文書集合の大きさが1のときはtf、2以上のときはtf-idfを重要度とする
            let importance = if texts.len() == 1 {
                remote_token.count as f64 / dn
            } else {
                let tf = remote_token.count as f64 / dn;
            let idf = (text_counts / *document_frequency.get(&remote_token.word).unwrap_or(&1u32) as f64).log2();
                tf * idf
            };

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
                importance: importance,
                positions: positions,
            };
            unfiltered_tokens_with_text.push((token, text.clone()));
        }
    }

    let unfiltered_tokens: Vec<Token> = unfiltered_tokens_with_text
        .iter()
        .map(|(token, _)| token.clone())
        .collect();

    // トークンフィルタリング開始
    progress.update("word_analysis_filtering", "Filtering tokens...");

    // importance値の偏差値を計算する
    let token_count = unfiltered_tokens_with_text.len() as f64;
    let mean: f64 = unfiltered_tokens_with_text.iter().map(|x| x.0.importance).sum::<f64>() / token_count;

    // 標準偏差 s = sqrt{1/n \sum{(x_i - mean)^2}}
    let s = unfiltered_tokens_with_text
        .iter()
        .map(|x| (x.0.importance - mean).powf(2.0) / token_count)
        .sum::<f64>()
        .sqrt();

    let filtered_tokens_with_text: Vec<(Token, usize)> = unfiltered_tokens_with_text
        .into_iter()
        .filter(|(x, _)| x.katakana.chars().count() >= 2)
        .filter(|(x, _)| x.word.chars().count() > 1)
        .filter(|(x, _)| {
            let d = 10f64 * (x.importance - mean) / s + 50f64;
            50f64 <= d
        })
        .collect();

    let tokens: Vec<Token> = filtered_tokens_with_text
        .iter()
        .map(|(token, _)| token.clone())
        .collect();

    // Step 6: Extract context for each token
    progress.update("word_analysis_context", "Extracting context...");
    println!("Extracting context for tokens...");
    let contexts = extract_contexts_for_tokens(&filtered_tokens_with_text);

    // Step 7: Generate crossword puzzle
    println!("Generating crossword puzzle...");
    let crossword_result = generate_crossword(tokens, contexts, progress).await?;

    println!("R2-based crossword generation completed successfully");

    Ok(crossword_result)
}