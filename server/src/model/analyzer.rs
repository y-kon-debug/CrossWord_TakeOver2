use std::ops::Range;

use serde::{Serialize, Deserialize};
use crossword_generator::katakana_to_int;

#[derive(Debug, Serialize)]
pub(crate) struct TextRequest {
    pub text: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub(crate) struct Token {
    pub word: String,
    pub katakana: String,
    pub importance: f64,
    pub positions: Vec<ContextPosition>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub(crate) struct ContextPosition {
    pub text_index: usize,
    pub char_range: Range<usize>,
    pub byte_range: Range<usize>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RemotePosition {
    pub char_start: usize,
    pub char_end: usize,
    pub byte_start: usize,
    pub byte_end: usize,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RemoteToken {
    pub word: String,
    pub katakana: String,
    pub positions: Vec<RemotePosition>,
    pub count: usize,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RemoteTokens {
    pub tokens: Vec<RemoteToken>,
}

#[allow(dead_code)]
impl RemoteTokens {
    pub(crate) fn to_vec_pair(&self) -> (Vec<Vec<u8>>, Vec<String>) {
        let mut surface: Vec<String> = Vec::new();
        let mut reading: Vec<Vec<u8>> = Vec::new();

        self.tokens
            .iter()
            .for_each( |token| {
                surface.push(token.word.to_string());
                reading.push(katakana_to_int(&token.katakana));
            });

        (reading, surface)
    }
}