use anyhow::Result;
use rand::Rng;
use std::cmp::{max, min};
use std::ops::Range;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::kana::{katakana_to_int, int_to_katakana};
use crate::types::{Cell, DraftClue, DraftCrosswordPuzzle, Position, Size};
use crate::action::Action;
use crate::types::Direction;

use crate::types::Word;

// 定数
const CHAR_BEGIN: u8 = 1; // ア == CHAR_BEGIN == 1
// const CHAR_NUM: u8 = 81; // カタカナの数

fn rand_int(l: i64, r: i64) -> i64 {
    rand::thread_rng().gen_range(l..=r)
}

/// 重なっていることが確定している2つの半開区間x, yに対して、重複する部分の長さを算出する
fn range_overlap_length(x: Range<i32>, y: Range<i32>) -> usize {
    let overlap_start = max(x.start, y.start);
    let overlap_end = min(x.end, y.end);
    return (overlap_end - overlap_start) as usize;
}

// 共有単語データ構造体
#[derive(Debug)]
pub struct SharedWordData {
    pub words: Vec<Vec<u8>>,
    pub word_surfaces: Vec<String>,
    pub contexts: Vec<(usize, Range<usize>)>,
    pub importances: Vec<f64>,
}

impl SharedWordData {
    pub fn new(
        words: Vec<Vec<u8>>,
        word_surfaces: Vec<String>,
        contexts: Vec<(usize, Range<usize>)>,
        importances: Vec<f64>,
    ) -> Self {
        Self { words, word_surfaces, contexts, importances }
    }
}

#[derive(Debug)]
pub struct State {
    // Mutable fields (clone per state)
    h: usize,
    w: usize,
    state: Vec<Vec<u8>>,
    right: Vec<Vec<bool>>,
    down: Vec<Vec<bool>>,
    is_used_words: Vec<bool>,
    pub evaluated_score: i64,

    // Immutable shared data
    shared_data: Arc<SharedWordData>,
}

impl Clone for State {
    fn clone(&self) -> Self {
        Self {
            h: self.h,
            w: self.w,
            state: self.state.clone(),
            right: self.right.clone(),
            down: self.down.clone(),
            is_used_words: self.is_used_words.clone(),
            evaluated_score: self.evaluated_score,
            shared_data: Arc::clone(&self.shared_data), // Reference clone only
        }
    }
}

impl State {
    const DENSITY_BONUS_WEIGHT: i64 = 50;
    const OVER_SIZE_WEIGHT: i64 = -5000;

    // コンストラクタ
    pub(crate) fn new(shared_data: Arc<SharedWordData>, init_word_index: Option<usize>) -> Self {
        let word_num = shared_data.words.len();
        let mut state = Self {
            h: 0,
            w: 0,
            state: Vec::new(),
            right: Vec::new(),
            down: Vec::new(),
            is_used_words: vec![false; word_num],
            evaluated_score: 0,
            shared_data,
        };

        state.init_state(init_word_index);
        state
    }

    fn is_inside(&self, v_index: usize, h_index: usize) -> bool {
        return (0..self.h).contains(&v_index) && (0..self.w).contains(&h_index);
    }

    /// 長さlengthの単語を、state[x][y]に頭のsafeboxを合わせてdir方向に配置するとき、
    /// 左右もしくは上下合わせて何列もしくは何行拡張する必要があるのかを計算する
    fn calc_expand_width(&self, x: i32, y: i32, length: usize, dir: &Direction) -> usize {
        /*
        ■: safebox, □: 文字マス, ・: 半開区間終わり

        x       : -03 -02 -01 000 001 002 003 004 005 006 007
        current :              ■   □   □   □   ■   ・
        case 1  :  ■   □   □   □   ■   ・
        case 2  :                          ■   □   □   ■   ・
        case 3  :          ■   □   □   □   □   □   □   ■   ・
        case 4  :                  ■   □   □   ■   ・

        それぞれのcaseでoriginalと重複する部分の長さを考えたい。
        これがわかると盤面の左右合わせて何行 or 列足せばいいのかわかるため。
        単語の(safebox含めた)開始位置をxとすると、
        重なり始める部分の座標は max(0, x)。
        重なり終わる部分の座標は min(5, x + length + 2) = min(元幅, x + length + 2)。
        重なる部分の長さは　終わり - 始め
        */
        let overlap_count = match dir {
            Direction::DOWN => {
                range_overlap_length(0..self.h as i32, x..(x + length as i32 + 2))
            },
            Direction::RIGHT => {
                range_overlap_length(0..self.w as i32, y..(y + length as i32 + 2))
            }
        };
        
        length + 2 - overlap_count
    }

    /// 長さlengthの単語を、state[x][y]に頭のsafeboxを合わせてdir方向に配置するとしたときに
    /// 単語が盤面内に収まるように盤面を拡張する。
    /// 何もしなくとも収まるのであれば、なにもしない。
    fn expand_state(&mut self, x: i32, y: i32, length: usize, dir: &Direction) {
        let expand_count = self.calc_expand_width(x, y, length, dir);
        if expand_count == 0 {
            return;
        }
        
        let (dh, dw) = dir.get_dxdy();
        let nh = max(1_usize, self.h + expand_count * dh as usize);
        let nw = max(1_usize, self.w + expand_count * dw as usize);

        // x, y < 0 
        //   => 盤面左側 or 上側に単語を配置する際にはみ出した分をそれぞれずらして調整する 
        let vertical_shift = max(0, -x) as usize;
        let horizontal_shift = max(0, -y) as usize;

        let mut nstate = vec![vec![0u8; nw]; nh];
        let mut nright = vec![vec![false; nw]; nh];
        let mut ndown = vec![vec![false; nw]; nh];

        for i in 0..self.h {
            for j in 0..self.w {
                nstate[i + vertical_shift][j + horizontal_shift] = self.state[i][j];
                nright[i + vertical_shift][j + horizontal_shift] = self.right[i][j];
                ndown[i + vertical_shift][j + horizontal_shift] = self.down[i][j];
            }
        }

        self.state = nstate;
        self.right = nright;
        self.down = ndown;
        self.h = nh;
        self.w = nw;
    }

    // 単語を配置
    fn put_word(&mut self, word_index: usize, mut x: i32, mut y: i32, dir: &Direction) {
        self.is_used_words[word_index] = true;
        let word = self.shared_data.words[word_index].clone();
        let word_len = word.len() as i32;

        // let (dx, dy) = if dir == DOWN { (1, 0) } else { (0, 1) };
        let (dx, dy) = dir.get_dxdy();

        self.expand_state(x, y, word.len(), dir);

        if x < 0 { x = 0; }
        if y < 0 { y = 0; }

        let (x, y) = (x as usize, y as usize);

        assert_eq!(self.state[x][y], 0);
        self.down[x][y] = true;
        self.right[x][y] = true;

        let end_x = x + ((word_len + 1) * dx) as usize;
        let end_y = y + ((word_len + 1) * dy) as usize;
        self.down[end_x][end_y] = true;
        self.right[end_x][end_y] = true;

        for i in 0..word_len as usize {
            let nx = x + (1 + i) * dx as usize;
            let ny = y + (1 + i) * dy as usize;
            assert!(self.state[nx][ny] == 0 || word[i] == self.state[nx][ny]);
            self.state[nx][ny] = word[i];
            match dir {
                Direction::RIGHT => self.right[nx][ny] = true,
                Direction::DOWN => self.down[nx][ny] = true,
            };
        }

        self.evaluate();
    }

    fn put_word_action(&mut self, act: &Action) {
        self.put_word(act.word_index, act.x, act.y, &act.dir);
    }

    // 初期状態設定
    fn init_state(&mut self, init_word_index: Option<usize>) {
        let n = self.shared_data.words.len() as i64;
        let idx = init_word_index.unwrap_or_else(|| rand_int(0, n - 1) as usize);

        self.is_used_words[idx] = true;
        self.put_word(idx, 0, 0, &Direction::RIGHT);
    }

    // 重複エラー検出
    fn detecting_overlap_error(&self, c: u8, x: usize, y: usize, dir: &Direction) -> bool {
        if CHAR_BEGIN <= self.state[x][y] && c != self.state[x][y] {
            return true;
        }

        match dir {
            Direction::RIGHT => {
                if self.right[x][y] {
                    return true;
                }
                if self.down[x][y] {
                    return false;
                }

                if x > 0 && self.right[x - 1][y] {
                    return true;
                }
                if x + 1 < self.h && self.right[x + 1][y] {
                    return true;
                }
            },
            Direction::DOWN => {
                if self.down[x][y] {
                    return true;
                }
                if self.right[x][y] {
                    return false;
                }

                if y > 0 && self.down[x][y - 1] {
                    return true;
                }
                if y + 1 < self.w && self.down[x][y + 1] {
                    return true;
                }
            },
        }
        false
    }

    // 重複数を取得
    fn get_overlap_count(&self, word: &[u8], x: i32, y: i32, dir: &Direction) -> i32 {
        let len = word.len();
        let mut overlap_count = 0;

        let (dx, dy) = dir.get_dxdy();

        if self.is_inside(x as usize, y as usize) && self.state[x as usize][y as usize] != 0 {
            return 0;
        }

        for i in 0..len {
            let nx = x + ((i as i32 + 1) * dx);
            let ny = y + ((i as i32 + 1) * dy);
            if !self.is_inside(nx as usize, ny as usize) {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            if self.detecting_overlap_error(word[i], nx, ny, dir) {
                return 0;
            }
            if word[i] == self.state[nx][ny] {
                overlap_count += 1;
            }
        }

        let end_x = x + ((len as i32 + 1) * dx);
        let end_y = y + ((len as i32 + 1) * dy);
        if self.is_inside(end_x as usize, end_y as usize) && self.state[end_x as usize][end_y as usize] != 0 {
            return 0;
        }

        overlap_count
    }

    // 拡張タイル数をカウント
    // TODO: この関数の中身は精査する必要がある
    //       directionを使わないでもexpand_tilesって計算できるんだっけ？
    fn count_expand_tile(&self, x: i32, y: i32, word_index: usize) -> i32 {
        let word_len = self.shared_data.words[word_index].len() as i32;
        // let (_dx, _dy) = a.dir.get_dxdy();

        let xj = x + word_len + 2;
        let yj = y + word_len + 2;
        let dh = max(0, -x) + max(0, xj - self.h as i32);
        let dw = max(0, -y) + max(0, yj - self.w as i32);
        dh * self.w as i32 + self.h as i32 * dw + dh * dw
    }

    // アクション作成
    fn make_action(&self, x: i32, y: i32, dir: Direction, word_index: usize) -> Option<Action> {
        let word_length = self.shared_data.words[word_index].len();
        let word_importance = self.shared_data.importances[word_index];
        let expand_tiles_count = self.count_expand_tile(x, y, word_index);
        let overlap_count = self.get_overlap_count(&self.shared_data.words[word_index], x, y, &dir);

        if overlap_count == 0 {
            None
        }
        else {
            Some(Action::new(
                x,
                y,
                dir,
                word_index,
                Action::eval(
                    word_length,
                    word_importance,
                    expand_tiles_count,
                    overlap_count
                ),
            ))
        }
    }

    // 可能なアクションを取得
    fn get_actions(&self) -> Vec<Action> {
        let mut ret = Vec::new();
        for i in 0..self.shared_data.words.len() {
            if self.is_used_words[i] {
                continue;
            }
            let word_len = self.shared_data.words[i].len() as i32;

            for x in (-word_len - 5)..(self.h as i32) {
                for y in (-word_len - 5)..(self.w as i32) {
                    if let Some(right_action) = self.make_action(x, y, Direction::RIGHT, i) {
                        ret.push(right_action);
                    }
                    if let Some(down_action) = self.make_action(x, y, Direction::DOWN, i) {
                        ret.push(down_action);
                    }
                }
            }
        }
        ret
    }

    // 評価
    fn evaluate(&mut self) -> i64 {
        let mut eval = 0;
        let overlap_weight = 1000;
        let importance_weight = 1;
        let mut cnt2 = 0;
        let mut white = 0;

        for i in 0..self.h {
            for j in 0..self.w {
                let tmp = (self.right[i][j] as i32) + (self.down[i][j] as i32);
                if tmp == 2 {
                    cnt2 += 1;
                }
                if tmp > 0 {
                    white += 1;
                }
            }
        }

        // 使用済み単語の重要度の合計を計算
        let used_importance_sum: f64 = self.is_used_words
            .iter()
            .enumerate()
            .filter_map(|(i, &used)| if used { Some(self.shared_data.importances[i]) } else { None })
            .sum();

        eval += cnt2 * overlap_weight;

        // 白セル率ボーナス → 白セル密度ボーナス
        let density_bonus = (white as f64 * Self::DENSITY_BONUS_WEIGHT as f64) as i64;
        eval += density_bonus;

        // 使用単語数ボーナス
        let used_word_count = self.is_used_words.iter().filter(|&&used| used).count();
        let word_count_bonus = (used_word_count as f64 * 200.0) as i64; // 単語1個につき200点
        eval += word_count_bonus;

        // // 盤面サイズボーナス
        // let size_bonus = if used_word_count > 0 { ((self.h * self.w) as f64 * Action::SIZE_BONUS_WEIGHT as f64) as ScoreT } else { 0 as ScoreT };
        // eval += size_bonus;

        if self.h > 10 {
            eval += (self.h - 10usize) as i64 * Self::OVER_SIZE_WEIGHT;
        }

        if self.w > 10 {
            eval += (self.w - 10usize) as i64 * Self::OVER_SIZE_WEIGHT;
        }

        eval += (importance_weight as f64 * used_importance_sum) as i64;

        self.evaluated_score = eval;
        eval
    }

    // 上位x個の状態を生成
    pub(crate) fn best_x_state(&self, x: usize) -> Vec<State> {
        let mut actions = self.get_actions();
        // println!{"get_action: {}", actions.len()};
        actions.sort_by(|a, b| b.eval.cmp(&a.eval));

        let mut ret = Vec::new();
        for i in 0..min(actions.len(), x) {
            let mut tmp = self.clone();
            tmp.put_word_action(&actions[i]);
            ret.push(tmp);
        }
        ret
    }

    // カタカナ出力
    #[allow(dead_code)] //デバッグ用に常にallowしておく
    fn print_katakana(&self) {
        println!("H: {}", self.h);
        println!("W: {}", self.w);
        for i in 0..self.h {
            for j in 0..self.w {
                if self.state[i][j] == 0 {
                    print!("⬛️");
                } else {
                    print!("{}", int_to_katakana(&[self.state[i][j]]));
                }
                if j + 1 == self.w {
                    println!();
                } else {
                    print!(" ");
                }
            }
        }
    }

    // 単語の開始位置と方向を検出
    fn find_words(&self) -> Vec<Word> {
        let mut words = Vec::new();

        for i in 0..self.h {
            for j in 0..self.w {
                if self.state[i][j] == 0 {
                    continue;
                }

                let is_horizontal_head =
                    self.right[i][j] && 
                    self.state[i]
                            .get(j-1)
                            .is_none_or(|x| x == &0u8);
                
                if is_horizontal_head {
                    let horizontal_word: Vec<u8> = self.state[i][j..(self.state[i].len())]
                        .split(|chara| chara == &0u8)
                        .nth(0)
                        .unwrap_or_default()
                        .to_vec();
                    if horizontal_word.len() > 1 {
                        words.push(
                            Word {
                                start_position: Position {
                                    x: j as u32,
                                    y: i as u32
                                },
                                reading: int_to_katakana(&horizontal_word),
                                direction: Direction::RIGHT,
                            }
                        );
                    }
                }

                let is_vertical_head =
                    self.down[i][j] &&
                    self.state
                            .get(i-1)
                            .is_none_or(|x| x[j] == 0u8);
                
                if is_vertical_head {
                    let vertical_word: Vec<u8> = (i..(self.h))
                        .map(|v_index| self.state[v_index][j])
                        .take_while(|x| x != &0u8)
                        .collect();
                    if vertical_word.len() > 1 {
                        words.push(
                            Word {
                                start_position: Position {
                                    x: j as u32,
                                    y: i as u32
                                },
                                reading: int_to_katakana(&vertical_word),
                                direction: Direction::DOWN,
                            }
                        );
                    }
                }
            }
        }

        words
    }

    // State -> DraftCrosswordPuzzle
    pub async fn to_draft(&self) -> Result<DraftCrosswordPuzzle> {
        // 単語の開始位置を特定
        let words = self.find_words();
        let mut number_grid = vec![vec![0u32; self.w]; self.h];
        let mut clue_number = 1u32;

        // セル番号を割り当て
        for word in &words {
            if number_grid[word.start_position.y as usize][word.start_position.x as usize] == 0 {
                number_grid[word.start_position.y as usize][word.start_position.x as usize] = clue_number;
                clue_number += 1;
            }
        }

        // グリッドを作成
        let mut grid = Vec::new();
        for i in 0..self.h {
            let mut row = Vec::new();
            for j in 0..self.w {
                let cell = if self.state[i][j] == 0 {
                    Cell {
                        letter: None,
                        is_blocked: true,
                        number: None,
                    }
                } else {
                    Cell {
                        letter: Some(int_to_katakana(&[self.state[i][j]])),
                        is_blocked: false,
                        number: if number_grid[i][j] > 0 { Some(number_grid[i][j]) } else { None },
                    }
                };
                row.push(cell);
            }
            grid.push(row);
        }

        let mut draft_clues = Vec::new();
        for word in words.iter() {
            let number = number_grid[word.start_position.y as usize][word.start_position.x as usize];

            let reading_as_num = katakana_to_int(&word.reading);
            let word_index = self.shared_data.words.iter().position(|x| **x == reading_as_num.clone());
            let context_position = match word_index {
                Some(index) => self.shared_data.contexts[index].clone(),
                None => (9999usize, 0..0),
            };
            let word_surface = match word_index {
                Some(index) => self.shared_data.word_surfaces[index].clone(),
                None => "".to_string(),
            };

            let draft_clue = DraftClue {
                number,
                answer: word.reading.clone(),
                surface: word_surface,
                start_position: word.start_position.clone(),
                length: word.reading.chars().count() as u32,
                direction: word.direction.clone(),
                context_position: context_position,
            };
            draft_clues.push(draft_clue);
        }

        let now = SystemTime::now();
        let timestamp = now.duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let puzzle = DraftCrosswordPuzzle {
            id: timestamp.to_string(),
            title: timestamp.to_string(),
            size: Size {
                width: self.w as u32,
                height: self.h as u32,
            },
            grid,
            draft_clues: draft_clues,
            language: "ja".to_string(),
        };

        Ok(puzzle)
    }
}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.evaluated_score == other.evaluated_score
    }
}

impl Eq for State {}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.evaluated_score.cmp(&other.evaluated_score)
    }
}

#[cfg(test)]
mod test {
    use super::range_overlap_length;

    #[test]
    fn range_overlap_length_calc_is_correct() {
        let case1 = range_overlap_length(0..5, -3..2);
        let case2 = range_overlap_length(0..5, 3..7);
        let case3 = range_overlap_length(0..5, -1..7);
        let case4 = range_overlap_length(0..5, 1..5);

        assert_eq!(case1, 2);
        assert_eq!(case2, 2);
        assert_eq!(case3, 5);
        assert_eq!(case4, 4);
    }
}