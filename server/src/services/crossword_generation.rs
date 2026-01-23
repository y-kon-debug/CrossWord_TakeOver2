use futures::future::join_all;
use std::ops::Range;

use anyhow::{anyhow, Result};
#[allow(unused_imports)] //int_to_katakanaだけデバッグ用に入れておくためにallow。
use crossword_generator::{beamsearch, generate_clue, katakana_to_int, int_to_katakana};
use crossword_generator::{AdditionalHint, Clue, Clues, CrosswordPuzzle};

use crate::model::analyzer::Token;
use crate::models::progress::ProgressTracker;

/// Fixed parameters for crossword generation (as specified in requirements)
const BEAM_WIDTH: usize = 10;
const BEAM_DEPTH: usize = 15;

/// Generate crossword puzzle from tokens with contexts
pub(crate) async fn generate_crossword(
    tokens: Vec<Token>,
    context_texts: Vec<String>,
    progress: &ProgressTracker,
) -> Result<CrosswordPuzzle> {
    // Validate input - check if we have any tokens
    if tokens.is_empty() {
        println!{"No tokens available for crossword generation"}
        return Err(anyhow!("No tokens available for crossword generation"));
    }

    // Convert tokens to the format expected by crossword_generator
    let (reading, surface, importances, contexts) = to_vec_triple(tokens);

    /* 周辺文章位置ズレデバッグ用 */
    // for (index, s) in surface.iter().enumerate() {
    //     let context = contexts[index].clone();
    //     let c: Vec<char> = context_texts[context.0].chars().collect();
    //     let cc = &c[context.1];
    //     println!{"{}({}): {:?}", s, int_to_katakana(&reading[index]), cc};
    // }

    // Validate that we have words to work with
    if reading.is_empty() || surface.is_empty() || importances.is_empty() {
        return Err(anyhow!("No valid words available for crossword generation"));
    }

    progress.update("board_generation", "Generating crossword layout...");
    // Run crossword generation with fixed parameters
    let result = beamsearch(reading, surface, contexts, importances, BEAM_WIDTH, BEAM_DEPTH);

    progress.update("clue_generation", "Generating clues...");
    let crossword_board = match result.to_draft().await {
        Ok(draft_puzzle) => {
            let clue_futures: Vec<_> = draft_puzzle.draft_clues.iter()
                .map(|draft_clue| {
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
                        let clue_text = match generate_clue(&draft_clue.answer, &draft_clue.surface, &c_context_text).await {
                            Ok(t) => {
                                if t.is_empty() {
                                    "ヒント文の生成に失敗しました: ヒント文が空文字列でした".to_string()
                                }
                                else {
                                    t
                                }
                            },
                            Err(e) => {
                                eprintln!{"{}", e};
                                format!{"ヒント文の生成に失敗しました: {}", e}
                            }
                        };

                        Clue::from_draft(draft_clue, clue_text, additional_hint)
                    }
                })
                .collect();

            let clue_results: Vec<Clue> = join_all(clue_futures).await;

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

fn to_vec_triple(tokens: Vec<Token>) -> (Vec<Vec<u8>>, Vec<String>, Vec<f64>, Vec<(usize, Range<usize>)>) {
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