use futures::future::join_all;
use std::ops::Range;
use rand::seq::SliceRandom;
use rand::thread_rng;

use anyhow::{anyhow, Result};
#[allow(unused_imports)] //int_to_katakanaだけデバッグ用に入れておくためにallow。
use crossword_generator::{beamsearch, en_beamsearch, generate_jp_clue, generate_en_clue, generate_course_jp_clue, katakana_to_int, int_to_katakana};
use crossword_generator::CourseClueContext;
use crossword_generator::{AdditionalHint, DraftClue, Clue, Clues, CrosswordPuzzle};

use common_models::token::Token;
use crate::models::progress::ProgressTracker;

/// Fixed parameters for crossword generation (as specified in requirements)
const BEAM_WIDTH: usize = 10;
const BEAM_DEPTH: usize = 15;

/// Generate crossword puzzle from tokens with contexts
/// 盤面を作るのに最低限必要な語数（交差させるには2語以上要る）。
const MIN_BOARD_WORDS: usize = 2;

/// 盤面に使える語が足りなければ、分かりやすいエラーにする。
/// （0語のまま盤面生成に進むと乱数の範囲が空になってサーバが落ち、画面が待ったままになる）
fn ensure_enough_words(count: usize) -> Result<()> {
    if count < MIN_BOARD_WORDS {
        println!("[難易度フィルタ] 盤面に使える語が{}語しかないため中止します", count);
        return Err(anyhow!(
            "資料からクロスワードに使える語を十分に取り出せませんでした（{}語）。\
             資料の文字が画像になっていないか確認するか、別の資料や難易度で試してください。",
            count
        ));
    }
    Ok(())
}

pub(crate) async fn generate_crossword(
    tokens: Vec<Token>,
    context_texts: Vec<String>,
    progress: &ProgressTracker,
    // 追加: 難易度
    difficulty: &str,
    // 候補語がすでに難易度で選ばれているか（出題語リストのとき）。
    // そのときは読みの長さによる間引きをしない（リストの「基本・発展」で難易度を分けているため）。
    already_selected: bool,
    // 科目コースの単元のパズルなら、その科目に沿ったヒント文にする（自由生成は None＝汎用のヒント文）
    course: Option<&CourseClueContext>,
) -> Result<CrosswordPuzzle> {
    // Validate input - check if we have any tokens
    if tokens.is_empty() {
        println!{"No tokens available for crossword generation"}
        return Err(anyhow!("No tokens available for crossword generation"));
    }

    println!("[難易度フィルタ] 解析されたトークン総数: {}語", tokens.len());

    // 難易度に応じて候補単語を絞り込んでから変換する
    let filtered_tokens = if already_selected {
        tokens
    } else {
        filter_tokens_by_difficulty(tokens, difficulty, "ja")
    };
    ensure_enough_words(filtered_tokens.len())?;

    // Convert tokens to the format expected by crossword_generator
    let (reading, surface, importances, contexts) = split_token(filtered_tokens);

    progress.update("board_generation", "Generating crossword layout...");
    // Run crossword generation with fixed parameters
    let result = beamsearch(reading, surface, contexts, importances, BEAM_WIDTH, BEAM_DEPTH);

    progress.update("clue_generation", "Generating clues...");
    let crossword_board = match result.to_draft().await {
        Ok(draft_puzzle) => {
            let clue_results = generate_clues_from_draft(
                &draft_puzzle.draft_clues,
                &context_texts,
                &draft_puzzle.language,
                // 追加: 難易度を渡す
                difficulty,
                course,
            ).await;

            let mut across_clues: Vec<Clue> = Vec::new();
            let mut down_clues: Vec<Clue> = Vec::new();
            for clue in clue_results {
                if clue.direction == "across" {
                    across_clues.push(clue);
                }
                else {
                    down_clues.push(clue);
                }
            }

            CrosswordPuzzle::from_draft(
                draft_puzzle,
                Clues {
                    across: across_clues,
                    down: down_clues
                }
            )
        },
        Err(e) => {
            return Err(anyhow!("Failed to generate crossword puzzle: {}", e));
        }
    };

    Ok(crossword_board)
}

pub(crate) async fn generate_en_crossword(
    tokens: Vec<Token>,
    context_texts: Vec<String>,
    progress: &ProgressTracker,
    // 追加: 難易度
    difficulty: &str,
) -> Result<CrosswordPuzzle> {
    // Validate input - check if we have any tokens
    if tokens.is_empty() {
        println!{"No tokens available for crossword generation"}
        return Err(anyhow!("No tokens available for crossword generation"));
    }

    println!("[難易度フィルタ] 解析されたトークン総数: {}語", tokens.len());

    progress.update("board_generation", "Generating crossword layout...");
    let filtered_tokens = filter_tokens_by_difficulty(tokens, difficulty, "en");
    ensure_enough_words(filtered_tokens.len())?;
    let result = en_beamsearch(filtered_tokens, BEAM_WIDTH, BEAM_DEPTH);

    progress.update("clue_generation", "Generating clues...");
    let crossword_board = match result.to_draft().await {
        Ok(draft_puzzle) => {
            let clue_results = generate_clues_from_draft(
                &draft_puzzle.draft_clues,
                &context_texts,
                &draft_puzzle.language,
                // 追加: 難易度を渡す
                difficulty,
                None,
            ).await;

            let mut across_clues: Vec<Clue> = Vec::new();
            let mut down_clues: Vec<Clue> = Vec::new();
            for clue in clue_results {
                if clue.direction == "across" {
                    across_clues.push(clue);
                }
                else {
                    down_clues.push(clue);
                }
            }

            CrosswordPuzzle::from_draft(
                draft_puzzle,
                Clues {
                    across: across_clues,
                    down: down_clues
                }
            )
        },
        Err(e) => {
            return Err(anyhow!("Failed to generate crossword puzzle: {}", e));
        }
    };

    Ok(crossword_board)
}

/// 候補語プールのうち、難易度に応じて残す割合。
/// 文字数の絶対的な閾値だと語彙の分布（日本語は読みが短い語が大多数）に強く依存して
/// ほとんど絞り込めないことがあるため、「読みの長さで並べた際に短い方/長い方から何割を残すか」
/// という相対的な基準にすることで、ソースの語彙傾向に関わらず難易度ごとに差が出るようにする。
const CANDIDATE_KEEP_RATIO: f64 = 0.6;
/// 絞り込んだ結果がこれを下回らないようにする下限（生成失敗の防止）。
/// 候補が LLM で科目の専門用語（数十語）に絞られている場合、さらに6割に減らすと
/// 長い用語ばかりが残って交差できず、盤面に数語しか入らない。
/// そこで、この語数までは難易度による間引きをせず、全部を盤面作りに回す
/// （easy の「読み6文字以下」の足切りは別に効く）。
const MIN_CANDIDATE_WORDS: usize = 40;

/// 英語モードのトークンとして有効か（katakanaフィールドが英単語として扱える形か）を判定する。
/// en_state::put_word は katakana を ASCII 英字としてそのままグリッドに敷き詰めるため、
/// 日本語の断片など非ASCII文字が紛れ込むと1バイトずつ不正なUTF-8として扱われてパニックする。
/// そのため、英語モードでは候補語の段階でASCII英字のみの語に限定しておく。
fn is_valid_english_word(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphabetic())
}

/// 候補語の「長さ」を言語に応じて算出する。
/// 日本語: katakana_to_int で変換した読みの長さ（変換できない語は無効として除外）
/// 英語: katakana（見出し語/レンマ）のASCII文字数。katakana_to_intは日本語のカタカナ専用の
///       変換関数であり、英単語に適用すると常に空になってしまうため使用しない。
fn token_reading_length(token: &Token, lang: &str) -> Option<usize> {
    if lang == "en" {
        if is_valid_english_word(&token.katakana) {
            Some(token.katakana.len())
        } else {
            None
        }
    } else {
        let length = katakana_to_int(&token.katakana).len();
        if length > 0 { Some(length) } else { None }
    }
}

/// 候補語を読みの長さで分割するバケツの数。
/// 読みの長さ＝語の「種類」と相関しやすい（短い語=日常的で多様な語彙、
/// 長い語=専門用語・複合語で似た話題に偏りがち）ため、長さの分布を複数の階層に分け、
/// 難易度ごとに各階層からどれだけ採用するかを変えることで、
/// 「易しい/難しい」の傾向を保ちつつ、語の種類の偏りを防ぐ。
const LENGTH_BUCKET_COUNT: usize = 5;

/// easy難易度で許容する読みの最大文字数。
/// バケツの重み付けだけだと「短い語を多めにする」緩い偏りに留まり長い語も残ってしまうため、
/// easyではこの文字数を超える語を絶対的に除外して、確実に短い語だけにする。
const EASY_MAX_READING_LENGTH: usize = 6;
/// 絶対足切りを適用した結果がこれを下回る場合は、生成失敗を避けるため足切りを行わない。
const CAP_MIN_WORDS: usize = 10;

/// 各難易度における、短い階層→長い階層への採用比率。
/// easy: 短い語を中心にしつつ、他の階層からも採用して語彙の幅を確保する
/// hard: 長い語を中心にしつつ、他の階層からも採用して語彙の幅を確保する
/// normal: 全階層から均等に採用し、語の種類が偏らないようにする
fn bucket_weights(difficulty: &str) -> [f64; LENGTH_BUCKET_COUNT] {
    match difficulty {
        "easy" => [5.0, 4.0, 3.0, 2.0, 1.0],
        "hard" => [1.0, 2.0, 3.0, 4.0, 5.0],
        _ => [1.0, 1.0, 1.0, 1.0, 1.0],
    }
}

/// 難易度に応じて候補単語を絞り込む。
/// 読みの長さで候補語を複数の階層（バケツ）に分け、難易度ごとの比率に従って
/// 各階層からランダムに採用することで、「易しい/難しい」の傾向を保ちながら
/// 語の種類が偏らないようにする（normalは全階層から均等に採用する）。
fn filter_tokens_by_difficulty(tokens: Vec<Token>, difficulty: &str, lang: &str) -> Vec<Token> {
    // 読み（や英語モードでのASCII判定）に変換できない単語は、後段でも無効な候補となるため、
    // normal難易度でも含めて常に取り除いておく（en_beamsearchでのパニック防止にもなる）
    let mut invalid_samples: Vec<String> = Vec::new();
    let mut tokens_with_length: Vec<(Token, usize)> = tokens.into_iter()
        .filter_map(|token| {
            match token_reading_length(&token, lang) {
                Some(length) => Some((token, length)),
                None => {
                    if invalid_samples.len() < 15 {
                        invalid_samples.push(format!("{}(読み:{})", token.word, token.katakana));
                    }
                    None
                }
            }
        })
        .collect();

    if !invalid_samples.is_empty() {
        println!("[難易度フィルタ] 読み変換に失敗した語の例: {}", invalid_samples.join(", "));
    }

    // easyは読みが長い語を絶対的に除外する（バケツの重み付けだけでは長い語が残るため）。
    // ただし足切り後の語数が少なすぎると盤面生成に失敗するので、その場合は足切りしない。
    if difficulty == "easy" {
        let capped: Vec<(Token, usize)> = tokens_with_length
            .iter()
            .filter(|(_, length)| *length <= EASY_MAX_READING_LENGTH)
            .cloned()
            .collect();
        if capped.len() >= CAP_MIN_WORDS {
            println!(
                "[難易度フィルタ] easy: 読み{}文字以下に足切り（{}語 → {}語）",
                EASY_MAX_READING_LENGTH, tokens_with_length.len(), capped.len()
            );
            tokens_with_length = capped;
        } else {
            println!(
                "[難易度フィルタ] easy: 足切り後が{}語と少ないため足切りをスキップ（{}語のまま）",
                capped.len(), tokens_with_length.len()
            );
        }
    }

    let total = tokens_with_length.len();
    if total == 0 {
        return Vec::new();
    }

    tokens_with_length.sort_by_key(|(_, length)| *length);

    // 読みの長さ順に並んだ候補語を、ほぼ均等なサイズの階層に分割する
    let mut buckets: Vec<Vec<Token>> = Vec::with_capacity(LENGTH_BUCKET_COUNT);
    let mut start = 0usize;
    for bucket_index in 0..LENGTH_BUCKET_COUNT {
        let remaining_buckets = LENGTH_BUCKET_COUNT - bucket_index;
        let bucket_size = (total - start + remaining_buckets - 1) / remaining_buckets;
        let end = (start + bucket_size).min(total);
        let bucket: Vec<Token> = tokens_with_length[start..end].iter()
            .map(|(token, _)| token.clone())
            .collect();
        buckets.push(bucket);
        start = end;
    }

    let keep_count = ((total as f64 * CANDIDATE_KEEP_RATIO).ceil() as usize)
        .max(MIN_CANDIDATE_WORDS.min(total))
        .min(total);

    let weights = bucket_weights(difficulty);
    let weight_sum: f64 = weights.iter().sum();

    let mut rng = thread_rng();
    let mut filtered: Vec<Token> = Vec::with_capacity(keep_count);
    for (bucket, weight) in buckets.into_iter().zip(weights.iter()) {
        let mut bucket = bucket;
        bucket.shuffle(&mut rng);

        let take_count = ((keep_count as f64 * weight / weight_sum).round() as usize)
            .min(bucket.len());

        filtered.extend(bucket.into_iter().take(take_count));
    }
    filtered.shuffle(&mut rng);

    println!(
        "[難易度フィルタ] difficulty={}: 有効語{}語のうち{}語を採用（読みの長さの階層ごとに比率{:?}でランダム抽出）",
        difficulty, total, filtered.len(), weights,
    );

    filtered
}

fn split_token(tokens: Vec<Token>) -> (Vec<Vec<u8>>, Vec<String>, Vec<f64>, Vec<(usize, Range<usize>)>) {
    let mut surface: Vec<String> = Vec::new();
    let mut reading: Vec<Vec<u8>> = Vec::new();
    let mut importances: Vec<f64> = Vec::new();
    let mut contexts: Vec<(usize, Range<usize>)> = Vec::new();

    tokens
        .iter()
        .for_each( |token| {
            let katakana = katakana_to_int(&token.katakana);
            if !katakana.is_empty() {
                surface.push(token.word.to_string());
                importances.push(token.importance);
                reading.push(katakana);
                contexts.push((token.positions[0].text_index, token.positions[0].char_range.clone()));
            }
        });

    (reading, surface, importances, contexts)
}

async fn generate_clues_from_draft(
    draft_clues: &Vec<DraftClue>,
    context_texts: &Vec<String>,
    lang: &str,
    // 追加: 難易度を渡す
    difficulty: &str,
    course: Option<&CourseClueContext>,
) -> Vec<Clue> {
    // 追加
    let difficulty = difficulty.to_string();


    let clue_futures: Vec<_> = draft_clues.iter()
        .map(|draft_clue| {
            // 追加
            let difficulty = difficulty.clone();
            let course = course.cloned();
            let mut context_text: String = String::new();
            let additional_hint = if draft_clue.context_position.0 == 9999usize {
                None
            } else {
                const CONTEXT_RADIUS: usize = 75;
                let (text_index, word_position) = draft_clue.context_position.clone();
                
                let context_chars: Vec<char> = context_texts[text_index].clone().chars().collect();
                let start = word_position.start.saturating_sub(CONTEXT_RADIUS);
                let end = std::cmp::min(word_position.end + CONTEXT_RADIUS, context_chars.len());

                context_text = context_chars[start..end].iter().collect();
                Some(AdditionalHint {
                    hint_type: "text".to_string(),
                    content: context_text.clone(),
                    title: Some("Context".to_string()),
                    description: None,
                })
            };
            let c_context_text = context_text.clone();
            
            async move {
                let raw_clue_text = if lang == "en" {
                    //generate_en_clue(&draft_clue.answer, &c_context_text).await
                // 追加: 難易度を渡す
                    generate_en_clue(&draft_clue.answer, &c_context_text, &difficulty,).await
                }
                else if let Some(course) = &course {
                    // 科目コースの単元: その科目の学習内容に沿ったヒント文
                    generate_course_jp_clue(&draft_clue.answer, &draft_clue.surface, &c_context_text, &difficulty, course).await
                }
                else {
                    generate_jp_clue(&draft_clue.answer, &draft_clue.surface, &c_context_text, &difficulty,).await
                };
                let clue_text = match raw_clue_text {
                    Ok(t) => {
                        if t.is_empty() {
                            if lang == "en" {
                                "Failed to generate a clue text: Generated clue text was a empty string.".to_string()
                            }
                            else {
                                "ヒント文の生成に失敗しました: ヒント文が空文字列でした".to_string()
                            }
                        }
                        else {
                            t
                        }
                    },
                    Err(e) => {
                        eprintln!{"{}", e};
                        if lang == "en" {
                            format!{"Failed to generate a clue text: {}", e}
                        }
                        else {
                            format!{"ヒント文の生成に失敗しました: {}", e}
                        }
                    }
                };

                Clue::from_draft(draft_clue, clue_text, additional_hint)
            }
        })
        .collect();

    join_all(clue_futures).await
}
#[cfg(test)]
mod word_count_tests {
    use super::*;

    #[test]
    fn too_few_words_is_a_clear_error_not_a_crash() {
        assert!(ensure_enough_words(0).is_err());
        assert!(ensure_enough_words(1).is_err());
        assert!(ensure_enough_words(2).is_ok());
        let msg = ensure_enough_words(0).unwrap_err().to_string();
        assert!(msg.contains("十分に取り出せませんでした"));
    }
}
