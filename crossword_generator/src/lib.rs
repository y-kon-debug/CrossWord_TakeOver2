use futures::future::join_all;
use rand::Rng;
use std::cmp::{max, min};
use std::collections::BinaryHeap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

mod kana;
mod types;
mod clue;

pub use kana::{katakana_to_int, int_to_katakana};
pub use types::{Cell, Clue, CrosswordPuzzle, Position, Size, Clues, AdditionalHint};
pub use clue::generate_clue;

pub use crate::types::Word;

// 型定義
type ScoreT = i64;
pub type Dir = bool;

// 定数
const CHAR_BEGIN: u8 = 1; // ア == CHAR_BEGIN == 1
// const CHAR_NUM: u8 = 81; // カタカナの数
pub const RIGHT: Dir = false;
pub const DOWN: Dir = true;

// ヘルパー関数
fn rand_int(l: i64, r: i64) -> i64 {
    rand::thread_rng().gen_range(l..=r)
}

fn is_range<T: PartialOrd>(x: T, l: T, r: T) -> bool {
    l <= x && x < r
}

fn is_range_2d<T: PartialOrd>(x: T, y: T, xl: T, yl: T, xr: T, yr: T) -> bool {
    is_range(x, xl, xr) && is_range(y, yl, yr)
}

// 共有単語データ構造体
#[derive(Debug)]
pub struct SharedWordData {
    pub words: Vec<Vec<u8>>,
    pub word_surfaces: Vec<String>,
    pub contexts: Vec<String>,
    pub importances: Vec<f64>,
}

impl SharedWordData {
    pub fn new(
        words: Vec<Vec<u8>>,
        word_surfaces: Vec<String>,
        contexts: Vec<String>,
        importances: Vec<f64>,
    ) -> Self {
        Self { words, word_surfaces, contexts, importances }
    }
}

// アクション構造体
#[derive(Debug, Clone)]
struct Action {
    eval: ScoreT,
    x: i32,
    y: i32,
    dir: Dir,
    word_index: usize,
    overlap_count: u8,
}

impl Action {
    const OVERLAP_WEIGHT: ScoreT = 1000;
    const EXPAND_STATE_WEIGHT: ScoreT = -20;  // 緩和: -50 → -20 (60%削減)
    const IMPORTANCE_WEIGHT: ScoreT = 100;
    const SIZE_BONUS_WEIGHT: ScoreT = 100;     // 新規: 盤面サイズボーナス重み
    // const DENSITY_BONUS_WEIGHT: ScoreT = 50;  // 新規: 密度ボーナス重み
    const WORD_LENGTH_WEIGHT: ScoreT = 100; // 1文字につき100点
    // const LAST_N_PENALTY: ScoreT = -500;
    // const KATAKANA_N: u8 = 46;
    // const CHAR_WEIGHT: ScoreT = 3;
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

// Stateクラス
#[derive(Debug)]
pub struct State {
    // Mutable fields (clone per state)
    h: usize,
    w: usize,
    state: Vec<Vec<u8>>,
    right: Vec<Vec<bool>>,
    down: Vec<Vec<bool>>,
    word_num: usize,
    is_used_words: Vec<bool>,
    evaluated_score: ScoreT,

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
            word_num: self.word_num,
            is_used_words: self.is_used_words.clone(),
            evaluated_score: self.evaluated_score,
            shared_data: Arc::clone(&self.shared_data), // Reference clone only
        }
    }
}

#[allow(dead_code)]
impl State {
    // コンストラクタ
    fn new(shared_data: Arc<SharedWordData>, init_word_index: Option<usize>) -> Self {
        let word_num = shared_data.words.len();
        let mut state = Self {
            h: 0,
            w: 0,
            state: Vec::new(),
            right: Vec::new(),
            down: Vec::new(),
            word_num,
            is_used_words: vec![false; word_num],
            evaluated_score: 0,
            shared_data,
        };

        state.init_state(init_word_index);
        state
    }

    // 盤面拡張
    fn expand_state(&mut self, xi: i32, yi: i32, xj: i32, yj: i32) {
        let dx = max(0, -xi) as usize;
        let dy = max(0, -yi) as usize;
        let nh = max(self.h + dx, (xj + 1 + dx as i32) as usize);
        let nw = max(self.w + dy, (yj + 1 + dy as i32) as usize);

        if self.h == nh && self.w == nw {
            return;
        }

        let mut nstate = vec![vec![0u8; nw]; nh];
        let mut nright = vec![vec![false; nw]; nh];
        let mut ndown = vec![vec![false; nw]; nh];

        for i in 0..self.h {
            for j in 0..self.w {
                nstate[i + dx][j + dy] = self.state[i][j];
                nright[i + dx][j + dy] = self.right[i][j];
                ndown[i + dx][j + dy] = self.down[i][j];
            }
        }

        self.state = nstate;
        self.right = nright;
        self.down = ndown;
        self.h = nh;
        self.w = nw;
    }

    // 単語を配置
    fn put_word(&mut self, word_index: usize, mut x: i32, mut y: i32, dir: Dir) {
        self.is_used_words[word_index] = true;
        let word = self.shared_data.words[word_index].clone(); // クローンして借用問題を回避
        let word_len = word.len() as i32;

        let (dx, dy) = if dir == DOWN { (1, 0) } else { (0, 1) };

        self.expand_state(x, y, x + (word_len + 1) * dx, y + (word_len + 1) * dy);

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
            if dir == DOWN {
                self.down[nx][ny] = true;
            }
            if dir == RIGHT {
                self.right[nx][ny] = true;
            }
        }

        self.evaluate();
    }

    fn put_word_action(&mut self, act: &Action) {
        self.put_word(act.word_index, act.x, act.y, act.dir);
    }

    // 初期状態設定
    fn init_state(&mut self, init_word_index: Option<usize>) {
        let idx = init_word_index.unwrap_or_else(|| rand_int(0, self.word_num as i64 - 1) as usize);

        let word_len = self.shared_data.words[idx].len() as i32;
        self.is_used_words[idx] = true;
        self.expand_state(0, 0, 0, word_len + 1);

        self.put_word(idx, 0, 0, RIGHT);
    }

    // 重複エラー検出
    fn detecting_overlap_error(&self, c: u8, x: usize, y: usize, dir: Dir) -> bool {
        if CHAR_BEGIN <= self.state[x][y] && c != self.state[x][y] {
            return true;
        }

        if dir == RIGHT {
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
        }

        if dir == DOWN {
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
        }
        false
    }

    // 重複数を取得
    fn get_overlap_count(&self, word: &[u8], x: i32, y: i32, dir: Dir) -> u8 {
        let len = word.len();
        let mut overlap_count = 0u8;

        let (dx, dy) = if dir == DOWN { (1, 0) } else { (0, 1) };

        if is_range_2d(x, y, 0, 0, self.h as i32, self.w as i32) && self.state[x as usize][y as usize] != 0 {
            return 0;
        }

        for i in 0..len {
            let nx = x + ((i as i32 + 1) * dx);
            let ny = y + ((i as i32 + 1) * dy);
            if !is_range_2d(nx, ny, 0, 0, self.h as i32, self.w as i32) {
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
        if is_range_2d(end_x, end_y, 0, 0, self.h as i32, self.w as i32)
            && self.state[end_x as usize][end_y as usize] != 0 {
            return 0;
        }

        overlap_count
    }

    // 拡張タイル数をカウント
    fn count_expand_tile(&self, a: &Action) -> i32 {
        let word_len = self.shared_data.words[a.word_index].len() as i32;
        let _dx = if a.dir == DOWN { 1 } else { 0 };
        let _dy = if a.dir == RIGHT { 1 } else { 0 };

        let xi = a.x;
        let yi = a.y;
        let xj = xi + word_len + 2;
        let yj = yi + word_len + 2;
        let dh = max(0, -xi) + max(0, xj - self.h as i32);
        let dw = max(0, -yi) + max(0, yj - self.w as i32);
        dh * self.w as i32 + self.h as i32 * dw + dh * dw
    }

    // アクション評価
    fn evaluate_action(&self, a: &Action) -> ScoreT {
        let mut ret = 0;
        let oc = a.overlap_count as ScoreT;
        let oc2 = oc * oc;
        ret += Action::OVERLAP_WEIGHT * oc2;
        ret += Action::EXPAND_STATE_WEIGHT * self.count_expand_tile(a) as ScoreT;
        // 重要度を評価に組み込む
        let importance = self.shared_data.importances[a.word_index] as ScoreT;
        ret += Action::IMPORTANCE_WEIGHT * importance;

        let word_len = self.shared_data.words[a.word_index].len();
        if word_len >= 3 {
            ret += (word_len * word_len) as ScoreT * Action::WORD_LENGTH_WEIGHT;
        }

        // // 末尾が「ん」である単語を使おうとするとペナルティ (拡張できなくなるので)
        // if self.shared_data.words[a.word_index].last().unwrap_or(&Action::KATAKANA_N) == &Action::KATAKANA_N {
        //     ret -= Action::LAST_N_PENALTY;
        // }
        ret
    }

    // アクション作成
    fn make_action(&self, x: i32, y: i32, dir: Dir, word_index: usize) -> Action {
        let overlap_count = self.get_overlap_count(&self.shared_data.words[word_index], x, y, dir);
        let mut action = Action {
            eval: 0,
            x,
            y,
            dir,
            word_index,
            overlap_count,
        };
        action.eval = self.evaluate_action(&action);
        action
    }

    // 可能なアクションを取得
    fn get_actions(&self) -> Vec<Action> {
        let mut ret = Vec::new();
        for i in 0..self.word_num {
            if self.is_used_words[i] {
                continue;
            }
            let word_len = self.shared_data.words[i].len() as i32;

            for x in (-word_len - 5)..(self.h as i32) {
                for y in (-word_len - 5)..(self.w as i32) {
                    let right_action = self.make_action(x, y, RIGHT, i);
                    if right_action.overlap_count > 0 {
                        ret.push(right_action);
                    }
                    let down_action = self.make_action(x, y, DOWN, i);
                    if down_action.overlap_count > 0 {
                        ret.push(down_action);
                    }
                }
            }
        }
        ret
    }

    #[allow(dead_code)]
    fn greedy_action(&mut self) {
        let actions = self.get_actions();
        if let Some(best) = actions.iter().max_by_key(|a| a.eval) {
            if best.overlap_count > 0 {
                self.put_word_action(best);
            }
        }
    }

    #[allow(dead_code)]
    fn greedy(&mut self, loop_num: Option<i32>) {
        let loop_num = loop_num.unwrap_or(self.word_num as i32 - 1);

        for _ in 0..loop_num {
            self.greedy_action();
        }
    }

    // 評価
    fn evaluate(&mut self) -> ScoreT {
        let mut eval = 0;
        let overlap_weight = 1000;
        let importance_weight = 100;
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
        // let density_bonus = (white as f64 * Action::DENSITY_BONUS_WEIGHT as f64) as ScoreT;
        // eval += density_bonus;

        // 使用単語数ボーナス
        let used_word_count = self.is_used_words.iter().filter(|&&used| used).count();
        let word_count_bonus = (used_word_count as f64 * 200.0) as ScoreT; // 単語1個につき200点
        eval += word_count_bonus;

        // 盤面サイズボーナス
        let size_bonus = if used_word_count > 0 { ((self.h * self.w) as f64 * Action::SIZE_BONUS_WEIGHT as f64) as ScoreT } else { 0 as ScoreT };
        eval += size_bonus;

        eval += (importance_weight as f64 * used_importance_sum) as ScoreT;

        self.evaluated_score = eval;
        eval
    }

    // 上位x個の状態を生成
    fn best_x_state(&self, x: usize) -> Vec<State> {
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

    fn get_evaluated_score(&self) -> ScoreT {
        self.evaluated_score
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
                                direction: RIGHT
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
                                direction: DOWN
                            }
                        );
                    }
                }
            }
        }

        words
    }

    // JSON形式でクロスワードパズルを出力
    // pub async fn to_json(&self) -> Result<String, Box<dyn std::error::Error>> {
    pub async fn to_json(&self) -> Result<CrosswordPuzzle, Box<dyn std::error::Error + 'static>> {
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

        // ヒントを作成
        let mut across_clues = Vec::new();
        let mut down_clues = Vec::new();

        // 並列でヒント生成を実行
        let clue_futures: Vec<_> = words.iter()
            .map(|word| {
                let reading_as_num = katakana_to_int(&word.reading);
                let word_index = self.shared_data.words.iter().position(|x| **x == reading_as_num.clone());

                async move {
                    let clue_text: String = match word_index {
                        Some(index) => {
                            match generate_clue(&word, &self.shared_data.word_surfaces[index], &self.shared_data.contexts[index]).await {
                                Ok(t) => {
                                    if t.is_empty() {
                                        "ヒント文の生成に失敗しました: ヒント文が空文字列でした".to_string()
                                    }
                                    else {
                                        t
                                    }
                                },
                                Err(e) => {
                                    eprintln!{"{}", e};
                                    format!{"ヒント文の生成に失敗しました: {}", e}
                                }
                            }
                        }
                        None => "ヒント文の生成に失敗しました: readingが一致するtokenを発見できませんでした".to_string()
                    };

                    let additional_hint = match word_index {
                        Some(index) => {
                            Some(AdditionalHint {
                                hint_type: "text".to_string(),
                                content: self.shared_data.contexts[index].clone(),
                                title: Some("Context".to_string()),
                                description: None,
                            })
                        }
                        None => None
                    };

                    (clue_text, additional_hint)
                }
            })
            .collect();

        // 並列でヒント生成を実行
        let clue_results: Vec<(String, Option<AdditionalHint>)> = join_all(clue_futures).await;

        // 結果を処理してClueオブジェクトを作成
        for (word, (clue_text, additional_hint)) in words.iter().zip(clue_results.iter()) {
            let number = number_grid[word.start_position.y as usize][word.start_position.x as usize];

            let clue = Clue {
                number,
                text: clue_text.clone(),
                answer: word.reading.clone(),
                start_position: word.start_position.clone(),
                length: word.reading.chars().count() as u32,
                direction: if word.direction == RIGHT { "across".to_string() } else { "down".to_string() },
                additional_hint: additional_hint.clone(),
            };

            if word.direction == RIGHT {
                across_clues.push(clue);
            } else {
                down_clues.push(clue);
            }
        }

        // 番号順にソート
        across_clues.sort_by_key(|c| c.number);
        down_clues.sort_by_key(|c| c.number);

        let now = SystemTime::now();
        let timestamp = now.duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let puzzle = CrosswordPuzzle {
            id: timestamp.to_string(),
            title: timestamp.to_string(),
            size: Size {
                width: self.w as u32,
                height: self.h as u32,
            },
            grid,
            clues: Clues {
                across: across_clues,
                down: down_clues,
            },
            language: "ja".to_string(),
        };

        // Ok(serde_json::to_string_pretty(&puzzle)?)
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
        other.evaluated_score.cmp(&self.evaluated_score) // 逆順（最大ヒープ用）
    }
}

// ビームサーチ
pub fn beamsearch(words: Vec<Vec<u8>>, word_surfaces: Vec<String>, contexts: Vec<String>, importances: Vec<f64>, beam_width: usize, beam_depth: usize) -> State {
    let n = words.len();
    let mut pq = BinaryHeap::new();

    // Create shared data once
    let shared_data = Arc::new(SharedWordData::new(words, word_surfaces, contexts, importances));

    // Initialize states with shared reference (メモリ効率化)
    for i in 0..n {
        let s = State::new(Arc::clone(&shared_data), Some(i));
        pq.push(s);
    }

    let mut ret = State::new(Arc::clone(&shared_data), None);
    for _depth in 0..beam_depth {
        println!("ビームサーチ深度: {}/{}", _depth + 1, beam_depth);

        let mut npq = BinaryHeap::new();
        for _j in 0..beam_width {
            if let Some(current) = pq.pop() {
                // println!{"Search from..."};
                // current.print_katakana();
                let next_states = current.best_x_state(8); // 5→8に拡張（60%増加）
                for s in next_states {
                    if s.get_evaluated_score() > ret.get_evaluated_score() {
                        ret = s.clone();
                    }
                    npq.push(s);
                }
            } else {
                break;
            }
        }
        pq = npq;

        // 進行状況を表示
        if let Some(best_current) = pq.peek() {
            println!("  現在の最高評価値: {}", best_current.get_evaluated_score());
        }
    }
    ret
}

// ファイルから単語を読み込む
#[allow(dead_code)]
fn load_words_from_file(filename: &str) -> Result<(Vec<Vec<u8>>, Vec<String>), Box<dyn std::error::Error>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    let mut words = Vec::new();
    let mut word_surfaces: Vec<String> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let parts: Vec<&str> = line.split_whitespace().collect();

        match parts.get(1) {
            Some(reading) => {
                let word_as_ints = katakana_to_int(reading);

                println!{"{}, {:?}", reading, word_as_ints};

                // 空でない場合のみ追加
                if !word_as_ints.is_empty() {
                    words.push(word_as_ints);
                    word_surfaces.push(parts[0].to_string());
                }
            },
            None => {}
        }
    }

    Ok((words, word_surfaces))
}

// #[tokio::main]
// async fn main() {
//     let word_pair = match load_words_from_file("./sample1_unidic3-1-1.txt") {
//         Ok(word_pair) if !word_pair.0.is_empty() => {
//             word_pair
//         },
//         Ok(_) => {
//             return;
//         },
//         Err(_) => {
//             return;
//         }
//     };

//     // ビームサーチの場合
//     let width = 10;
//     let depth = 15;
//     let beam_result = beamsearch(word_pair.0, word_pair.1, width, depth);

//     println!("{}", "=".repeat(50));
//     beam_result.print_katakana();

//     println!("\n最終評価値: {}", beam_result.get_evaluated_score());

//     // JSON形式でファイルに出力
//     println!("\n{}", "=".repeat(50));
//     match beam_result.to_json().await {
//         Ok(json) => {
//             if let Err(e) = std::fs::write("output.json", &json) {
//                 eprintln!("ファイル書き込みエラー: {}", e);
//             } else {
//                 println!("JSONファイル出力: output.json");
//             }
//         }
//         Err(e) => eprintln!("JSON出力エラー: {}", e),
//     }
// }
