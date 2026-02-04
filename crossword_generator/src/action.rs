use crate::types::Direction;

// アクション構造体
#[derive(Debug, Clone)]
pub struct Action {
    pub eval: i64,
    pub x: i32,
    pub y: i32,
    pub dir: Direction,
    pub word_index: usize,
    pub overlap_count: u8,
}

impl Action {
    pub const OVERLAP_WEIGHT: i64 = 1000;
    pub const EXPAND_STATE_WEIGHT: i64 = -50;
    pub const IMPORTANCE_WEIGHT: i64 = 1;
    // const SIZE_BONUS_WEIGHT: i64 = 100;     // 新規: 盤面サイズボーナス重み
    pub const OVER_SIZE_WEIGHT: i64 = -5000;
    pub const DENSITY_BONUS_WEIGHT: i64 = 50;  // 新規: 密度ボーナス重み
    pub const WORD_LENGTH_WEIGHT: i64 = 100; // 1文字につき100点
    // const CHAR_WEIGHT: i64 = 3;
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