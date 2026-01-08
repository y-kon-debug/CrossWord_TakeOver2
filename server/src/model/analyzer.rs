use serde::{Serialize, Deserialize};
use crossword_generator::katakana_to_int;

#[derive(Debug, Serialize)]
pub(crate) struct TextRequest {
    pub text: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Token {
    pub word: String,
    pub katakana: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Tokens {
    pub tokens: Vec<Token>,
}

impl Tokens {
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