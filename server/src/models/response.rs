use crossword_generator::CrosswordPuzzle;
use serde::Serialize;

/// Response envelope for successful crossword generation
#[derive(Debug, Serialize)]
pub struct CrosswordResponse {
    pub crossword: CrosswordPuzzle,
    pub session_id: String,
}

impl CrosswordResponse {
    pub fn new(crossword_data: CrosswordPuzzle, session_id: String) -> Self {
        Self {
            crossword: crossword_data,
            session_id,
        }
    }
}

/// Response for session creation (lightweight response for immediate return)
#[derive(Debug, Serialize)]
pub struct SessionResponse {
    pub session_id: String,
    pub status: String,
}

impl SessionResponse {
    pub fn processing(session_id: String) -> Self {
        Self {
            session_id,
            status: "processing".to_string(),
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