use std::collections::BinaryHeap;
use std::ops::Range;
use std::sync::Arc;

mod kana;
mod types;
mod clue;
mod terms;
mod action;
mod math_util;
mod state;
mod en_state;

use common_models::token::Token;
pub use kana::{katakana_to_int, int_to_katakana};
pub use types::{Cell, DraftClue, Clue, DraftCrosswordPuzzle, CrosswordPuzzle, Position, Size, DraftClues, Clues, AdditionalHint};
pub use clue::{generate_jp_clue, generate_en_clue, generate_course_jp_clue, course_clue_prompt, CourseClueContext};
pub use terms::select_subject_terms;

pub use crate::types::Word;

pub use state::{SharedWordData, State};
pub use en_state::{EnSharedWordData, EnState};

// ビームサーチ
pub fn beamsearch(
    words: Vec<Vec<u8>>,
    word_surfaces: Vec<String>,
    contexts: Vec<(usize, Range<usize>)>,
    importances: Vec<f64>,
    beam_width: usize,
    beam_depth: usize
) -> State {
    let n = words.len();
    let mut pq = BinaryHeap::new();

    // Create shared data once
    let shared_data = Arc::new(SharedWordData::new(words, word_surfaces, contexts, importances));

    // Initialize states with shared reference (メモリ効率化)
    for i in 0..n {
        let s = State::new(Arc::clone(&shared_data), Some(i));
        pq.push(s);
    }

    let mut ret = State::new(Arc::clone(&shared_data), None);
    for _depth in 0..beam_depth {
        println!("ビームサーチ深度: {}/{}", _depth + 1, beam_depth);

        let mut npq = BinaryHeap::new();
        for _j in 0..beam_width {
            if let Some(current) = pq.pop() {
                // println!{"Search from..."};
                // current.print_katakana();
                let next_states = current.best_x_state(8); // 5→8に拡張（60%増加）
                for s in next_states {
                    if s.evaluated_score > ret.evaluated_score {
                        ret = s.clone();
                    }
                    npq.push(s);
                }
            } else {
                break;
            }
        }
        pq = npq;

        println!("  現在の最高評価値: {}", ret.evaluated_score);
    }
    ret
}

pub fn en_beamsearch(
    words: Vec<Token>,
    beam_width: usize,
    beam_depth: usize
) -> EnState {
    let n = words.len();
    let mut pq = BinaryHeap::new();

    // Create shared data once
    let shared_data = Arc::new(EnSharedWordData::new(words));

    // Initialize states with shared reference (メモリ効率化)
    for i in 0..n {
        let s = EnState::new(Arc::clone(&shared_data), Some(i));
        pq.push(s);
    }

    let mut ret = EnState::new(Arc::clone(&shared_data), None);
    for _depth in 0..beam_depth {
        println!("ビームサーチ深度: {}/{}", _depth + 1, beam_depth);

        let mut npq = BinaryHeap::new();
        for _j in 0..beam_width {
            if let Some(current) = pq.pop() {
                let next_states = current.best_x_state(8);
                for s in next_states {
                    if s.evaluated_score > ret.evaluated_score {
                        ret = s.clone();
                    }
                    npq.push(s);
                }
            } else {
                break;
            }
        }
        pq = npq;

        println!("  現在の最高評価値: {}", ret.evaluated_score);
    }
    ret
}
