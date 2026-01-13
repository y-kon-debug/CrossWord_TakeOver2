use serde::Serialize;

#[derive(Debug, Serialize, Clone)]
pub struct Token {
    pub word: String,
    pub katakana: String,
    pub char_start: usize,
    pub char_end: usize,
    pub byte_start: usize,
    pub byte_end: usize,
}

impl Token {
    pub fn new(word: String, katakana: String, char_start: usize, char_end: usize, byte_start: usize, byte_end: usize) -> Self {
        Self {
            word,
            katakana,
            char_start,
            char_end,
            byte_start,
            byte_end
        }
    }
}

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub tokens: Vec<Token>,
}

impl TokenResponse {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }
}