use anyhow::{anyhow, Result};
use crossword_generator::{beamsearch, katakana_to_int};
use crossword_generator::CrosswordPuzzle;

use crate::model::analyzer::Token;
use crate::models::progress::ProgressTracker;

/// Fixed parameters for crossword generation (as specified in requirements)
const BEAM_WIDTH: usize = 10;
const BEAM_DEPTH: usize = 15;

/// Generate crossword puzzle from tokens with contexts
pub(crate) async fn generate_crossword(
    tokens: Vec<Token>,
    contexts: Vec<String>,
    progress: &ProgressTracker,
) -> Result<CrosswordPuzzle> {
    // Validate input - check if we have any tokens
    if tokens.is_empty() {
        println!{"No tokens available for crossword generation"}
        return Err(anyhow!("No tokens available for crossword generation"));
    }

    // Validate that contexts match tokens
    if contexts.len() != tokens.len() {
        return Err(anyhow!("Context count ({}) does not match token count ({})", contexts.len(), tokens.len()));
    }

    // Convert tokens to the format expected by crossword_generator
    let (reading, surface, importances) = to_vec_triple(tokens);

    // Validate that we have words to work with
    if reading.is_empty() || surface.is_empty() || importances.is_empty() {
        return Err(anyhow!("No valid words available for crossword generation"));
    }

    progress.update("board_generation", "Generating crossword layout...");
    // Run crossword generation with fixed parameters
    let result = beamsearch(reading, surface, contexts, importances, BEAM_WIDTH, BEAM_DEPTH);

    // Convert to JSON format (this calls OpenAI API internally)
    progress.update("clue_generation", "Generating clues...");
    let crossword_board = result.to_json().await.map_err(|e| {
        anyhow!("Crossword JSON generation failed: {}", e)
    })?;
    // progress.complete_with_result(crossword_board);
    // Parse the JSON string to Value for response handling
    // let json_value: Value = serde_json::from_str(&json_string)?;

    Ok(crossword_board)
}

fn to_vec_triple(tokens: Vec<Token>) -> (Vec<Vec<u8>>, Vec<String>, Vec<f64>) {
    let mut surface: Vec<String> = Vec::new();
    let mut reading: Vec<Vec<u8>> = Vec::new();
    let mut importances: Vec<f64> = Vec::new();

    tokens
        .iter()
        .for_each( |token| {
            let katakana = katakana_to_int(&token.katakana);
            if !katakana.is_empty() {
                surface.push(token.word.to_string());
                reading.push(katakana_to_int(&token.katakana));
                importances.push(token.importance);
            }
        });

    (reading, surface, importances)
}