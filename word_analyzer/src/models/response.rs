use serde::Serialize;

#[derive(Debug, Serialize, Clone)]
pub struct Token {
    pub word: String,
    pub katakana: String,
}

impl Token {
    pub fn new(word: String, katakana: String) -> Self {
        Self { word, katakana }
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