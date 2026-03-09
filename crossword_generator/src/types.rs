use std::ops::Range;

use serde::{Deserialize, Serialize};



#[derive(Clone, Debug)]
pub enum Direction {
    RIGHT,
    DOWN
}

impl std::fmt::Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Direction::RIGHT => "across",
            Direction::DOWN => "down",
        };
        write!{f, "{s}"}
    }
}

impl Direction {
    pub fn get_dxdy(&self) -> (i32, i32) {
        match self {
            Direction::RIGHT => (0, 1),
            Direction::DOWN => (1, 0),
        }
    }
}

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

impl Clue {
    pub fn from_draft(draft: &DraftClue, clue_text: String, additional_hint: Option<AdditionalHint>) -> Self {
        Self {
            number: draft.number,
            text: clue_text,
            answer: draft.answer.clone(),
            start_position: draft.start_position.clone(),
            length: draft.length,
            direction: draft.direction.to_string(),
            additional_hint: additional_hint,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DraftClue {
    pub number: u32,
    pub answer: String,
    pub surface: String,
    pub start_position: Position,
    pub length: u32,
    pub direction: Direction,
    pub context_position: (usize, Range<usize>),
}

#[derive(Debug, Clone)]
pub struct Word {
    pub start_position: Position,
    pub reading: String,
    pub direction: Direction,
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

impl CrosswordPuzzle {
    pub fn from_draft(draft: DraftCrosswordPuzzle, clues: Clues) -> Self {
        CrosswordPuzzle {
            id: draft.id,
            title: draft.title,
            size: draft.size,
            grid: draft.grid,
            clues: clues,
            language: draft.language,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DraftCrosswordPuzzle {
    pub id: String,
    pub title: String,
    pub size: Size,
    pub grid: Vec<Vec<Cell>>,
    pub draft_clues: Vec<DraftClue>,
    pub language: String,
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

#[derive(Debug, Clone)]
pub struct DraftClues {
    pub across: Vec<DraftClue>,
    pub down: Vec<DraftClue>,
}

#[cfg(test)]
mod Test {
    use crate::types::Direction;

    #[test]
    fn direction_to_string() {
        let right_exp = "across";
        let down_exp = "down";

        let right = Direction::RIGHT;
        let down = Direction::DOWN;

        assert_eq!(right.to_string(), right_exp);
        assert_eq!(down.to_string(), down_exp);
    }
}