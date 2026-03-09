use std::ops::Range;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone)]
pub struct Token {
    pub word: String,
    pub katakana: String,
    pub importance: f64,
    pub positions: Vec<ContextPosition>,
}

#[derive(Debug, Clone)]
pub struct ContextPosition {
    pub text_index: usize,
    pub char_range: Range<usize>,
    pub byte_range: Range<usize>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RemotePosition {
    pub char_start: usize,
    pub char_end: usize,
    pub byte_start: usize,
    pub byte_end: usize,
}

impl RemotePosition {
    pub fn new(char_start: usize, char_end: usize, byte_start: usize, byte_end: usize) -> Self {
        Self {
            char_start,
            char_end,
            byte_start,
            byte_end,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RemoteToken {
    pub word: String,
    pub katakana: String,
    pub positions: Vec<RemotePosition>,
    pub count: usize,
}

impl RemoteToken {
    pub fn new(word: String, katakana: String, char_start: usize, char_end: usize, byte_start: usize, byte_end: usize) -> Self {
        Self {
            word,
            katakana,
            positions: vec![RemotePosition::new(char_start, char_end, byte_start, byte_end)],
            count: 1,
        }
    }

    pub fn add_position(&mut self, char_start: usize, char_end: usize, byte_start: usize, byte_end: usize) {
        self.positions.push(RemotePosition::new(char_start, char_end, byte_start, byte_end));
        self.count = self.positions.len();
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RemoteTokens {
    pub tokens: Vec<RemoteToken>,
}

impl RemoteTokens {
    pub fn new(tokens: Vec<RemoteToken>) -> Self {
        Self { tokens }
    }
}