use crate::types::Direction;
use std::cmp::min;

// アクション構造体
#[derive(Debug, Clone)]
pub struct Action {
    pub eval: i64,
    pub x: i32,
    pub y: i32,
    pub dir: Direction,
    pub word_index: usize,
}

impl Action {
    const OVERLAP_WEIGHT: i64 = 1000;
    const EXPAND_STATE_WEIGHT: i64 = -50;
    const IMPORTANCE_WEIGHT: i64 = 1;
    const WORD_LENGTH_WEIGHT: i64 = 100; // 1文字につき100点

    pub fn new(
        x: i32,
        y: i32,
        dir: Direction,
        word_index: usize,
        eval: i64,
    ) -> Self {
        Self {
            x: x,
            y: y,
            dir: dir,
            word_index: word_index,
            eval: eval,
        }
    }

    pub fn eval(
        word_length: usize,
        word_importance: f64,
        expand_tiles_count: i32,
        crossing_count: i32,
    ) -> i64 {
        let mut score = 0;
        
        score += Self::OVERLAP_WEIGHT * (crossing_count.pow(2) as i64);
        score += Self::EXPAND_STATE_WEIGHT * (expand_tiles_count as i64);
        score += Self::IMPORTANCE_WEIGHT * (word_importance as i64);
        score += Self::WORD_LENGTH_WEIGHT * (min(word_length.pow(2), 25) as i64);

        score
    }
}

impl PartialEq for Action {
    fn eq(&self, other: &Self) -> bool {
        self.eval == other.eval
    }
}

impl Eq for Action {}

impl PartialOrd for Action {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Action {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.eval.cmp(&other.eval)
    }
}