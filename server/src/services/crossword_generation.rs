use futures::future::join_all;
use std::ops::Range;

use anyhow::{anyhow, Result};
#[allow(unused_imports)] //int_to_katakanaだけデバッグ用に入れておくためにallow。
use crossword_generator::{beamsearch, en_beamsearch, generate_jp_clue, generate_en_clue, katakana_to_int, int_to_katakana};
use crossword_generator::{AdditionalHint, DraftClue, Clue, Clues, CrosswordPuzzle};

use common_models::token::Token;
use crate::models::progress::ProgressTracker;

/// Fixed parameters for crossword generation (as specified in requirements)
const BEAM_WIDTH: usize = 10;
const BEAM_DEPTH: usize = 15;

/// Generate crossword puzzle from tokens with contexts
pub(crate) async fn generate_crossword(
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

    // Convert tokens to the format expected by crossword_generator
    let (reading, surface, importances, contexts) = split_token(tokens);

    /* 周辺文章位置ズレデバッグ用 */
    // for (index, s) in surface.iter().enumerate() {
    //     let context = contexts[index].clone();
    //     let c: Vec<char> = context_texts[context.0].chars().collect();
    //     let cc = &c[context.1];
    //     println!{"{}({}): {:?}", s, int_to_katakana(&reading[index]), cc};
    // }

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

    progress.update("board_generation", "Generating crossword layout...");
    let result = en_beamsearch(tokens, BEAM_WIDTH, BEAM_DEPTH);

    progress.update("clue_generation", "Generating clues...");
    let crossword_board = match result.to_draft().await {
        Ok(draft_puzzle) => {
            let clue_results = generate_clues_from_draft(
                &draft_puzzle.draft_clues,
                &context_texts,
                &draft_puzzle.language,
                // 追加: 難易度を渡す
                difficulty,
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
                reading.push(katakana_to_int(&token.katakana));
                importances.push(token.importance);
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
) -> Vec<Clue> {
    // 追加
    let difficulty = difficulty.to_string();


    let clue_futures: Vec<_> = draft_clues.iter()
        .map(|draft_clue| {
            // 追加
            let difficulty = difficulty.clone();
            let mut context_text: String = String::new();
            let additional_hint = if draft_clue.context_position.0 == 9999usize {
                None
            } else {
                const CONTEXT_RADIUS: usize = 75;
                let (text_index, word_position) = draft_clue.context_position.clone();
                
                let context_chars: Vec<char> = context_texts[text_index].clone().chars().collect();
                let start = word_position.start.saturating_sub(CONTEXT_RADIUS);
                let end = std::cmp::min(word_position.end + CONTEXT_RADIUS, context_chars.len());

                /* 周辺文章位置ズレデバッグ用 */
                // println!{"{}({}) {:?}", draft_clue.surface, draft_clue.answer, &context_chars[word_position.start..word_position.end]};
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