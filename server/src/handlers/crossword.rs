use anyhow::{anyhow, Result};
use axum::{
    extract::{State, Json as ExtractJson},
    http::StatusCode,
    response::Json,
};
use crossword_generator::CrosswordPuzzle;
use std::{collections::HashMap, sync::Arc};
use common_models::token::{ContextPosition, RemoteTokens, Token};

use crate::{
    error::error_to_response,
    models::{
        request::{R2CrosswordRequest, R2ParsedRequest},
        response::SessionResponse,
        progress::{ProgressTracker, ProgressSessions}
    },
    handlers::sse::cleanup_session,
    services::{
        crossword_generation::{generate_crossword, generate_en_crossword},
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
        match analyze_text(&client, text.clone(), &r2_request.lang).await {
            Ok(remote_tokens) => {
                analyzed_texts.push(remote_tokens)
            },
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

    // TokenとTokenを抜き出したものとtextへのindexを持つ
    let mut unfiltered_tokens_with_text: Vec<Token> = Vec::new();
    for (index, remote_tokens) in analyzed_texts.iter().enumerate() {
        // let text_char: Vec<char> = texts[index].chars().collect();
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
                .map(|x| ContextPosition{
                    text_index: index,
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
            // let ex = &text_char[token.positions[0].char_range.clone()];
            // println!{"{}({}), {:?}", token.word, token.katakana, ex};
            unfiltered_tokens_with_text.push(token);
        }
    }

    // トークンフィルタリング開始
    progress.update("word_analysis_filtering", "Filtering tokens...");

    // importance値の偏差値を計算する
    let token_count = unfiltered_tokens_with_text.len() as f64;
    let mean: f64 = unfiltered_tokens_with_text.iter().map(|x| x.importance).sum::<f64>() / token_count;

    // 標準偏差 s = sqrt{1/n \sum{(x_i - mean)^2}}
    let s = unfiltered_tokens_with_text
        .iter()
        .map(|x| (x.importance - mean).powf(2.0) / token_count)
        .sum::<f64>()
        .sqrt();

    // 偏差値 d = 10 * (x - mean) / s + 50 を計算するヘルパー
    let deviation_score = |importance: f64| -> f64 {
        if s == 0.0 { 50.0 } else { 10.0 * (importance - mean) / s + 50.0 }
    };

    // 採用する候補語の上限数。
    // 閾値（偏差値○○以上）で絞る方式は、出現頻度の分布が
    // 「少数の頻出語＋大多数の1回語」に二極化しているため、
    // 「頻出語だけ(少なすぎ)」か「ほぼ全部(重要度が効かない)」の二択しかできなかった。
    // そこで「重要度が高い順に上位N語を取る」方式に変更し、
    // 重要な語を中心に据えつつ、プールサイズを文書長に依存せず一定に保つ。
    const MAX_CANDIDATE_WORDS: usize = 150;

    // 基本フィルタ（読み2文字以上・表層2文字以上）を通過した語に偏差値を付与する
    let mut scored_tokens: Vec<Token> = unfiltered_tokens_with_text
        .into_iter()
        .filter(|x| x.katakana.chars().count() >= 2)
        .filter(|x| x.word.chars().count() > 1)
        .map(|token| {
            let d = deviation_score(token.importance);
            Token { importance: d, ..token }
        })
        .collect();

    // 同じ重要度の語（＝1回しか出現しない大多数の語）が偏ってしまわないよう、
    // 先にシャッフルしてから重要度の降順で安定ソートする。
    // こうすると、同点の語同士はランダムな順序のまま並ぶため、
    // 上位N語のうち同点帯から採用される語が生成のたびに変わり、多様性が確保される。
    {
        use rand::seq::SliceRandom;
        scored_tokens.shuffle(&mut rand::thread_rng());
    }
    scored_tokens.sort_by(|a, b| b.importance.total_cmp(&a.importance));

    let total_scored = scored_tokens.len();
    let filtered_tokens_with_text: Vec<Token> = scored_tokens
        .into_iter()
        .take(MAX_CANDIDATE_WORDS)
        .collect();

    println!(
        "[重要度フィルタ] 基本フィルタ通過{}語のうち、重要度上位{}語を採用",
        total_scored, filtered_tokens_with_text.len()
    );
    {
        let sample: Vec<String> = filtered_tokens_with_text.iter()
            .take(20)
            .map(|t| format!("{}({:.0})", t.word, t.importance))
            .collect();
        println!("[重要度フィルタ] 採用上位語: {}", sample.join(", "));
    }

    let tokens: Vec<Token> = filtered_tokens_with_text
        .iter()
        .map(|token| token.clone())
        .collect();

    // Step 6: Extract context for each token
    progress.update("word_analysis_context", "Extracting context...");

    // Step 7: Generate crossword puzzle
    println!("Generating crossword puzzle...");

    //追加
    let difficulty = r2_request
    .difficulty
    .clone()
    .unwrap_or_else(|| "normal".to_string());

    let crossword_result = if &r2_request.lang == "en" {
    generate_en_crossword(
        tokens,
        texts,
        progress,
        &difficulty,
    ).await?
    }
    else {
        generate_crossword(
            tokens,
            texts,
            progress,
            &difficulty,
        ).await?
    };
    /*let crossword_result = if &r2_request.lang == "en" {
        generate_en_crossword(
            tokens,
            texts,
            progress,
        ).await?
    }
    else {
        generate_crossword(
            tokens,
            texts,
            progress,
        ).await?
    };*/

    println!("R2-based crossword generation completed successfully");

    Ok(crossword_result)
}