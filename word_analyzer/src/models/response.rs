use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Position {
    pub char_start: usize,
    pub char_end: usize,
    pub byte_start: usize,
    pub byte_end: usize,
}

impl Position {
    pub fn new(char_start: usize, char_end: usize, byte_start: usize, byte_end: usize) -> Self {
        Self {
            char_start,
            char_end,
            byte_start,
            byte_end,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Token {
    pub word: String,
    pub katakana: String,
    pub positions: Vec<Position>,
    pub count: usize,
}

impl Token {
    pub fn new(word: String, katakana: String, char_start: usize, char_end: usize, byte_start: usize, byte_end: usize) -> Self {
        Self {
            word,
            katakana,
            positions: vec![Position::new(char_start, char_end, byte_start, byte_end)],
            count: 1,
        }
    }

    pub fn add_position(&mut self, char_start: usize, char_end: usize, byte_start: usize, byte_end: usize) {
        self.positions.push(Position::new(char_start, char_end, byte_start, byte_end));
        self.count = self.positions.len();
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenResponse {
    pub tokens: Vec<Token>,
}

impl TokenResponse {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }
}