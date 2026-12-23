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
        term_list::{tokens_from_term_list, MIN_TERM_LIST_WORDS},
        study_condition::{condition_for, StudyCondition},
        generation_log::{self, GenerationRecord},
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
        // 生成処理を別タスクで動かし、途中でパニックしても「失敗」として画面に知らせる
        // （知らせないと、画面は生成中のまま待ち続けてしまう）
        let tracker_for_task = progress_tracker.clone();
        let result = match tokio::spawn(async move {
            process_r2_crossword_request_internal(client, r2_request, &tracker_for_task).await
        })
        .await
        {
            Ok(result) => result,
            Err(join_error) => {
                eprintln!("[生成] 処理が異常終了しました: {}", join_error);
                Err(anyhow!("生成中に予期しないエラーが起きました。別の資料や難易度で試してください。"))
            }
        };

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
    mut r2_request: R2CrosswordRequest,
    progress: &ProgressTracker,
) -> Result<CrosswordPuzzle> {
    // 早期プログレス更新（SSE接続確認用）
    progress.update("initializing", "Processing started...");
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    progress.update("parsing", "Processing R2 request...");

    // パズルのタイトルは、元にした資料の名前にする（Scrapbox ならページ名、ほかはページ名やファイル名）。
    // 生成器が付けるタイトルは作成時刻の数字で、画面やCSVの講義名で何の回か分からないため。
    let source_title = {
        let filenames: Vec<&str> = r2_request.r2_files.iter().map(|f| f.original_filename.as_str()).collect();
        title_from_sources(&r2_request.urls, &filenames)
    };

    // Step 1: Create R2 parsed request structure
    let mut parsed_request = R2ParsedRequest::new();
    // 後で生成の記録に使うので、リクエスト全体は残したまま中身だけ取り出す
    parsed_request.urls = std::mem::take(&mut r2_request.urls);

    // Step 2: Download files from R2 to temporary storage
    if !r2_request.r2_files.is_empty() {
        progress.update("parsing", "Downloading files from R2...");
        println!("Downloading {} files from R2", r2_request.r2_files.len());

        // Create R2 downloader
        let r2_downloader = create_r2_downloader(client.clone());

        // Download all R2 files in parallel
        let downloaded_files = r2_downloader.download_all_r2_files(std::mem::take(&mut r2_request.r2_files)).await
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

    // 評価実験の出題方式（適応／固定）。参加者が分からない生成（自由生成など）は到達度を使わない。
    let difficulty = r2_request.difficulty.clone().unwrap_or_else(|| "normal".to_string());
    let condition = match r2_request.participant_id.as_deref() {
        Some(id) => condition_for(id).await,
        None => StudyCondition::Fixed,
    };

    // 科目コースの単元なら、ヒント文をその科目の学習内容に沿ったものにする（自由生成は汎用のまま）
    let course_clues = crate::services::course_profiles::clue_context_for(
        r2_request.lecture_id.as_deref(),
        source_title.as_deref(),
    );
    if let Some(c) = &course_clues {
        println!("[ヒント文] 科目「{}」向けのヒント文で作ります", c.course_title);
    }

    // 出題語リストがあるとき（コースの単元）は、リストの語から盤面を作る。
    // 資料本文はヒントの文脈を探すのに使う。資料で見つかった語が少なすぎるときは、
    // 盤面が組めなくならないよう、下の従来の方式（資料の語の出現頻度）に切り替える。
    if r2_request.lang == "ja" && !r2_request.terms.is_empty() {
        progress.update("word_analysis", "Using the term list...");
        // 語ごとの到達度は、サーバに保存した解答から計算したものを使う（端末から送られた値より新しければ）
        apply_server_learner_states(&mut r2_request).await;
        let adaptive = condition == StudyCondition::Adaptive;
        let list_tokens = tokens_from_term_list(&r2_request.terms, &texts, &difficulty, adaptive);
        if list_tokens.len() >= MIN_TERM_LIST_WORDS {
            progress.update("word_analysis_context", "Extracting context...");
            let candidates: Vec<String> = list_tokens.iter().map(|t| t.word.clone()).collect();
            let mut crossword_result = generate_crossword(list_tokens, texts, progress, &difficulty, true, course_clues.as_ref()).await?;
            if let Some(title) = source_title {
                crossword_result.title = title;
            }
            println!("[出題語リスト] 出題語リストからの生成が完了しました");
            record_generation(&r2_request, &difficulty, condition, "出題語リスト", candidates, &crossword_result).await;
            return Ok(crossword_result);
        }
        println!(
            "[出題語リスト] 資料で見つかった語が{}語と少ないため、資料の語から選ぶ方式に切り替えます",
            list_tokens.len()
        );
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

    // 科目の専門用語だけに絞る（日本語のみ）。
    // 名詞の候補には「すべて」「アプローチ」のような一般語が多く混ざり、
    // 出現回数では専門用語と区別できないため、候補の一覧を LLM に1回渡して選ばせる。
    // 選ばれた語が少なすぎる・LLM が使えないときは、盤面が作れなくならないよう従来どおり全候補で続ける。
    if r2_request.lang == "ja" {
        progress.update("word_analysis_filtering", "Selecting subject terms...");
        scored_tokens = keep_subject_terms(scored_tokens, &texts).await;
    }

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

    let tfidf_candidates: Vec<String> = tokens.iter().map(|t| t.word.clone()).collect();

    let mut crossword_result = if &r2_request.lang == "en" {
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
            false,
            course_clues.as_ref(),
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

    if let Some(title) = source_title {
        crossword_result.title = title;
    }
    record_generation(&r2_request, &difficulty, condition, "TF-IDF", tfidf_candidates, &crossword_result).await;

    println!("R2-based crossword generation completed successfully");

    Ok(crossword_result)
}

/// コースの単元での生成を記録する（評価実験の分析用。参加者と単元が分かる生成だけ）。
/// サーバに保存した参加者の解答から語ごとの到達度を計算し、出題語リストの zone などに入れる。
/// 端末にまだ送られていない解答があると端末の値のほうが新しいので、解答回数が多いほうを使う。
async fn apply_server_learner_states(request: &mut R2CrosswordRequest) {
    let (Some(pid), Some(lecture_id)) = (request.participant_id.clone(), request.lecture_id.clone()) else { return };
    let Some(pid) = crate::handlers::participants::normalize_id(&pid) else { return };
    let Some(db) = crate::services::progress_db::global() else { return };
    let loaded = tokio::task::spawn_blocking(move || db.attempts_for_mastery(&pid)).await;
    let Ok(Ok((attempts, lengths))) = loaded else {
        eprintln!("[出題語リスト] サーバの解答を読めなかったため、端末から送られた到達度を使います");
        return;
    };
    let states = crate::services::mastery::compute_mastery_states(&attempts, |id| {
        lengths.get(id).copied().unwrap_or_else(|| id.rsplit("::").next().map_or(1, |r| r.chars().count()))
    });
    let used = crate::services::term_list::apply_learner_states(&mut request.terms, &lecture_id, &states);
    println!("[出題語リスト] サーバに保存した解答から {} 語の到達度を使います", used);
}

async fn record_generation(
    request: &R2CrosswordRequest,
    difficulty: &str,
    condition: StudyCondition,
    selection: &str,
    candidates: Vec<String>,
    puzzle: &CrosswordPuzzle,
) {
    let (Some(participant_id), Some(lecture_id)) = (request.participant_id.as_deref(), request.lecture_id.as_deref()) else {
        return;
    };
    let board_readings: Vec<String> = puzzle
        .clues
        .across
        .iter()
        .chain(puzzle.clues.down.iter())
        .map(|c| c.answer.clone())
        .collect();
    let record = GenerationRecord {
        participant_id,
        puzzle_id: request.puzzle_id.as_deref().unwrap_or(""),
        lecture_id,
        difficulty,
        recommended_difficulty: request.recommended_difficulty.as_deref().unwrap_or(""),
        condition,
        selection,
        candidates,
        board_readings,
    };
    generation_log::append(&record, &request.terms).await;
}

/// タイトルの最大文字数（長いページ名・ファイル名で画面が崩れないように）。
const MAX_TITLE_CHARS: usize = 60;

/// `%E4%BA%BA` のようなパーセントエンコードを元の文字列に戻す。
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            // バイト列のまま読む（% の後ろが日本語でも文字の途中で切って落ちないように）
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
            if let Some(b) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// 1つのURLから、人が読める名前を取り出す。
/// - Scrapbox（https://scrapbox.io/<プロジェクト>/<ページ名>）はページ名（`_` は空白に戻す）
/// - それ以外は URL の最後の部分（拡張子を除く）。無ければサイト名
fn title_from_url(raw: &str) -> Option<String> {
    let url = url::Url::parse(raw.trim()).ok()?;
    let segments: Vec<&str> = url.path_segments().map(|s| s.filter(|x| !x.is_empty()).collect()).unwrap_or_default();
    if url.host_str() == Some("scrapbox.io") && segments.len() == 2 {
        return Some(percent_decode(segments[1]).replace('_', " "));
    }
    match segments.last() {
        Some(last) => {
            let name = percent_decode(last);
            let stem = name.rsplit_once('.').map(|(s, _)| s.to_string()).unwrap_or(name);
            Some(stem)
        }
        None => url.host_str().map(|h| h.to_string()),
    }
}

/// 生成に使った資料（URL・ファイル）から、パズルのタイトルを決める。
/// 資料が複数あるときは「最初の資料名 ほかN件」にする。何も取れなければ None（作成時刻のまま）。
pub(crate) fn title_from_sources(urls: &[String], filenames: &[&str]) -> Option<String> {
    let urls: Vec<&String> = urls.iter().filter(|u| !u.trim().is_empty()).collect();
    let total = urls.len() + filenames.len();
    let first = urls
        .first()
        .and_then(|u| title_from_url(u))
        .or_else(|| {
            filenames.first().map(|f| {
                f.rsplit_once('.').map(|(s, _)| s.to_string()).unwrap_or_else(|| f.to_string())
            })
        })?;
    let first = first.trim();
    if first.is_empty() {
        return None;
    }
    let mut title: String = first.chars().take(MAX_TITLE_CHARS).collect();
    if total > 1 {
        title.push_str(&format!(" ほか{}件", total - 1));
    }
    Some(title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrapbox_page_name_becomes_title() {
        let url = "https://scrapbox.io/BasicAI2026/%E4%BA%BA%E5%B7%A5%E7%9F%A5%E8%83%BD%E3%81%A8%E3%81%AF%E4%BD%95%E3%81%8B%EF%BC%9F".to_string();
        assert_eq!(title_from_sources(&[url], &[]).as_deref(), Some("人工知能とは何か？"));
        let spaced = "https://scrapbox.io/BasicAI2026/%E7%AC%AC2%E5%9B%9E_%E6%8E%A2%E7%B4%A2".to_string();
        assert_eq!(title_from_sources(&[spaced], &[]).as_deref(), Some("第2回 探索"));
    }

    #[test]
    fn other_urls_and_files_use_their_names() {
        let wiki = "https://ja.wikipedia.org/wiki/%E6%A9%9F%E6%A2%B0%E5%AD%A6%E7%BF%92".to_string();
        assert_eq!(title_from_sources(&[wiki], &[]).as_deref(), Some("機械学習"));
        let pdf = "https://example.ac.jp/lectures/week03.pdf".to_string();
        assert_eq!(title_from_sources(&[pdf], &[]).as_deref(), Some("week03"));
        assert_eq!(title_from_sources(&["https://example.com/".to_string()], &[]).as_deref(), Some("example.com"));
        assert_eq!(title_from_sources(&[], &["第3回 探索.pdf"]).as_deref(), Some("第3回 探索"));
    }

    #[test]
    fn several_sources_are_summarized() {
        let a = "https://scrapbox.io/P/%E6%8E%A2%E7%B4%A2".to_string();
        let b = "https://scrapbox.io/P/%E6%8E%A8%E8%AB%96".to_string();
        assert_eq!(title_from_sources(&[a, b], &["notes.pdf"]).as_deref(), Some("探索 ほか2件"));
        assert_eq!(title_from_sources(&["  ".to_string()], &[]), None);
    }

    #[test]
    fn percent_decode_keeps_invalid_sequences() {
        assert_eq!(percent_decode("a%20b"), "a b");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%zz"), "%zz");
        assert_eq!(percent_decode("%人工"), "%人工");
    }
}

/// 科目の専門用語と判定された語がこれより少ないときは、絞り込みをあきらめて全候補で続ける
/// （語が少なすぎると盤面が組めないため）。
const MIN_SUBJECT_TERMS: usize = 12;
/// LLM に渡す候補の最大数（重要度の高い順）。資料が長くても問い合わせが膨らみすぎないようにする。
const MAX_TERM_CANDIDATES: usize = 600;

/// 候補語を、LLM が「この科目の専門用語」と判定した語だけに絞る。
async fn keep_subject_terms(tokens: Vec<Token>, texts: &[String]) -> Vec<Token> {
    let mut sorted: Vec<&Token> = tokens.iter().collect();
    sorted.sort_by(|a, b| b.importance.total_cmp(&a.importance));
    let mut seen = std::collections::HashSet::new();
    let candidates: Vec<String> = sorted
        .into_iter()
        .filter(|t| seen.insert(t.word.clone()))
        .take(MAX_TERM_CANDIDATES)
        .map(|t| t.word.clone())
        .collect();
    let material = texts.join("\n");

    match crossword_generator::select_subject_terms(&candidates, &material).await {
        Ok(selected) if selected.len() >= MIN_SUBJECT_TERMS => {
            let keep: std::collections::HashSet<&str> = selected.iter().map(String::as_str).collect();
            let kept: Vec<Token> = tokens.into_iter().filter(|t| keep.contains(t.word.as_str())).collect();
            println!(
                "[用語選択] 候補{}語のうち専門用語{}語に絞り込み: {}",
                candidates.len(),
                selected.len(),
                selected.iter().take(30).cloned().collect::<Vec<_>>().join(", ")
            );
            kept
        }
        Ok(selected) => {
            println!(
                "[用語選択] 専門用語が{}語しか選ばれなかったため、絞り込まずに全{}語で続けます",
                selected.len(),
                candidates.len()
            );
            tokens
        }
        Err(e) => {
            eprintln!("[用語選択] 失敗したため、絞り込まずに続けます: {}", e);
            tokens
        }
    }
}