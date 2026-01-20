use serde::{Deserialize, Serialize};

use crate::Dir;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Cell {
    pub letter: Option<String>, 
    #[serde(rename = "isBlocked")]
    pub is_blocked: bool, 
    pub number: Option<u32>, 
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AdditionalHint {
    #[serde(rename = "type")]
    pub hint_type: String,
    pub content: String,
    pub title: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Clue {
    pub number: u32,
    pub text: String,
    pub answer: String,
    #[serde(rename = "startPosition")]
    pub start_position: Position,
    pub length: u32,
    pub direction: String, // "across" または "down"
    #[serde(rename = "additionalHint")]
    pub additional_hint: Option<AdditionalHint>,
}

#[derive(Debug, Clone)]
pub struct Word {
    pub start_position: Position,
    pub reading: String,
    pub direction: Dir,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Position {
    pub x: u32,
    pub y: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CrosswordPuzzle {
    pub id: String,
    pub title: String,
    pub size: Size,
    pub grid: Vec<Vec<Cell>>,
    pub clues: Clues,
    pub language: String, // "ja"固定
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Clues {
    pub across: Vec<Clue>,
    pub down: Vec<Clue>,
}