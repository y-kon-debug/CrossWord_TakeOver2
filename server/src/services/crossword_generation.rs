use anyhow::{anyhow, Result};
use crossword_generator::beamsearch;
use crossword_generator::CrosswordPuzzle;

use crate::model::analyzer::RemoteTokens;

/// Fixed parameters for crossword generation (as specified in requirements)
const BEAM_WIDTH: usize = 10;
const BEAM_DEPTH: usize = 15;

/// Generate crossword puzzle from tokens
pub(crate) async fn generate_crossword(
    tokens: RemoteTokens,
) -> Result<CrosswordPuzzle> {
    // Validate input - check if we have any tokens
    if tokens.tokens.is_empty() {
        return Err(anyhow!("No tokens available for crossword generation"));
    }

    // Convert tokens to the format expected by crossword_generator
    let (reading, surface) = tokens.to_vec_pair();

    // Validate that we have words to work with
    if reading.is_empty() || surface.is_empty() {
        return Err(anyhow!("No valid words available for crossword generation"));
    }

    // Run crossword generation with fixed parameters
    let result = beamsearch(reading, surface, BEAM_WIDTH, BEAM_DEPTH);

    // Convert to JSON format (this calls OpenAI API internally)
    let crossword_board = result.to_json().await.map_err(|e| {
        anyhow!("Crossword JSON generation failed: {}", e)
    })?;

    // Parse the JSON string to Value for response handling
    // let json_value: Value = serde_json::from_str(&json_string)?;

    Ok(crossword_board)
}