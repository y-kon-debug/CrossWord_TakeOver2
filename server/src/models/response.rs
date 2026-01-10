use crossword_generator::CrosswordPuzzle;
use serde::Serialize;

/// Response envelope for successful crossword generation
#[derive(Debug, Serialize)]
pub struct CrosswordResponse {
    pub crossword: CrosswordPuzzle,
}

impl CrosswordResponse {
    pub fn new(crossword_data: CrosswordPuzzle) -> Self {
        Self {
            crossword: crossword_data,
        }
    }
}

/// Error response structure
#[derive(Debug, Serialize)]
#[allow(dead_code)]
pub struct ErrorResponse {
    pub error: String,
}

#[allow(dead_code)]
impl ErrorResponse {
    pub fn new(message: String) -> Self {
        Self {
            error: message,
        }
    }
}