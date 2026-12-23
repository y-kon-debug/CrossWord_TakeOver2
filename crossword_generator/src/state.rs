use anyhow::Result;
use std::cmp::max;
use std::ops::Range;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::kana::{katakana_to_int, int_to_katakana};
use crate::types::{Cell, DraftClue, DraftCrosswordPuzzle, Position, Size};
use crate::action::Action;
use crate::types::Direction;
use crate::math_util::{rand_int, range_overlap_length};

use crate::types::Word;

// 定数
const CHAR_BEGIN: u8 = 1; // ア == CHAR_BEGIN == 1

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
    /// 盤面に置かれた語の番号（beamsearch に渡した順）。生成結果の確認・テスト用。
    pub fn used_word_indices(&self) -> Vec<usize> {
        self.is_used_words.iter().enumerate().filter(|(_, used)| **used).map(|(i, _)| i).collect()
    }

    const DENSITY_BONUS_WEIGHT: i64 = 50;
    const OVER_SIZE_WEIGHT: i64 = -5000;
    /// 盤面の1辺の上限（外周の黒マスを含む。実際に文字が入るのはこれより2小さい）
    const MAX_SIDE: usize = 12;
    /// 盤面に入る語の読みの最大文字数（これより長い語は、置くと盤面が上限を超えるので置かれない）。
    pub const MAX_WORD_LEN: usize = Self::MAX_SIDE - 2;
    const WORD_COUNT_BONUS: i64 = 200;
    const OVERLAP_WEIGHT: i64 = 1000;
    const IMPORTANCE_WEIGHT: f64 = 1.0;

    // 1単語配置を終えた状態の盤面を作成する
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

        let idx = init_word_index.unwrap_or_else(|| rand_int(0, word_num as i64 - 1) as usize);
        state.is_used_words[idx] = true;
        state.put_word(idx, 0, 0, &Direction::RIGHT);

        state
    }

    fn is_inside(&self, v_index: usize, h_index: usize) -> bool {
        return (0..self.h).contains(&v_index) && (0..self.w).contains(&h_index);
    }

    /// 長さlengthの単語を、state[x][y]に頭のsafeboxを合わせてdir方向に配置するとき、
    /// 左右もしくは上下合わせて何列もしくは何行拡張する必要があるのかを計算する
    fn calc_expand_width(&self, x: i32, y: i32, length: usize, dir: &Direction) -> (usize, usize) {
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
        
        let (dh, dw) = dir.get_dxdy();
        (
            (length + 2 - overlap_count) * dh as usize,
            (length + 2 - overlap_count) * dw as usize
        )
    }

    /// 長さlengthの単語を、state[x][y]に頭のsafeboxを合わせてdir方向に配置するとしたときに
    /// 単語が盤面内に収まるように盤面を拡張する。
    /// 何もしなくとも収まるのであれば、なにもしない。
    fn expand_state(&mut self, x: i32, y: i32, length: usize, dir: &Direction) {
        let (h_expand_count, w_expand_count) = self.calc_expand_width(x, y, length, dir);
        if h_expand_count == 0 && w_expand_count == 0 {
            return;
        }
        
        // 盤面サイズ0がコーナーケース。1とmaxを取ることで回避
        let nh = max(1_usize, self.h + h_expand_count);
        let nw = max(1_usize, self.w + w_expand_count);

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

        self.evaluated_score = self.evaluate();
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
    fn count_expand_tile(&self, x: i32, y: i32, word_length: usize, dir: &Direction) -> usize {
        let (h_expand_count, w_expand_count) = self.calc_expand_width(x, y, word_length, dir);
        
        match dir {
            Direction::DOWN => {
                h_expand_count * self.w
            },
            Direction::RIGHT => {
                w_expand_count * self.h
            }
        }
    }

    // アクション作成
    fn make_action(&self, x: i32, y: i32, dir: Direction, word_index: usize) -> Option<Action> {
        let word_length = self.shared_data.words[word_index].len();
        let word_importance = self.shared_data.importances[word_index];
        let overlap_count = self.get_overlap_count(&self.shared_data.words[word_index], x, y, &dir);

        if overlap_count == 0 {
            None
        }
        else {
            let expand_tiles_count = self.count_expand_tile(x, y, word_length, &dir) as i32;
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

    /// 盤面に置いた語と表記が包含関係にある語か（「知能」と「人工知能」、「学習」と「機械学習」）。
    /// 同じ盤面に並ぶと、片方の答えがもう片方の答えをそのまま教えてしまうので置かない。
    fn overlaps_used_term(&self, word_index: usize) -> bool {
        let surface = &self.shared_data.word_surfaces[word_index];
        self.is_used_words.iter().enumerate().any(|(j, &used)| {
            if !used {
                return false;
            }
            let other = &self.shared_data.word_surfaces[j];
            surface.contains(other.as_str()) || other.contains(surface.as_str())
        })
    }

    // 可能なアクションを取得
    fn get_actions(&self) -> Vec<Action> {
        let mut ret = Vec::new();
        for i in 0..self.shared_data.words.len() {
            if self.is_used_words[i] || self.overlaps_used_term(i) {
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

    #[must_use]
    fn evaluate(&self) -> i64 {
        let mut eval = 0;
        let mut cnt2 = 0;
        let mut white: i64 = 0;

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

        // 単語交差ボーナス
        eval += cnt2 * Self::OVERLAP_WEIGHT;

        // 白セルボーナス
        eval += white * Self::DENSITY_BONUS_WEIGHT;

        // 使用単語数ボーナス
        let used_word_count = self.is_used_words.iter().filter(|&&used| used).count() as i64;
        eval += used_word_count * Self::WORD_COUNT_BONUS;

        // 盤面サイズペナルティ
        if self.h > Self::MAX_SIDE {
            eval += (self.h - Self::MAX_SIDE) as i64 * Self::OVER_SIZE_WEIGHT;
        }
        if self.w > Self::MAX_SIDE {
            eval += (self.w - Self::MAX_SIDE) as i64 * Self::OVER_SIZE_WEIGHT;
        }

        // 使用済み単語の重要度の合計を計算
        let used_importance_sum: f64 = self.is_used_words
            .iter()
            .enumerate()
            .filter_map(|(i, &used)| if used { Some(self.shared_data.importances[i]) } else { None })
            .sum();
        eval += (Self::IMPORTANCE_WEIGHT * used_importance_sum) as i64;

        eval
    }

    // 上位x位までの次の配置を終えた盤面を作成する
    pub(crate) fn best_x_state(&self, x: usize) -> Vec<State> {
        let mut actions = self.get_actions();
        actions.sort_by(|a, b| b.eval.cmp(&a.eval));

        let mut ret = Vec::new();
        for action in actions.iter().take(x) {
            let mut next_state = self.clone();
            next_state.put_word(action.word_index, action.x, action.y, &action.dir);
            ret.push(next_state);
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

/// 盤面生成の当てはまり具合を、実際の講義（人工知能とは何か？）で選ばれた用語で測る。
/// 手動実行: cargo test --release --lib board_density -- --ignored --nocapture
#[cfg(test)]
mod board_density {
    use super::*;

    pub(crate) const AI_TERMS: &[(&str, &str)] = &[
        ("知能", "チノウ"), ("人工知能", "ジンコウチノウ"), ("学習", "ガクシュウ"), ("推論", "スイロン"),
        ("記号", "キゴウ"), ("機械学習", "キカイガクシュウ"), ("自然言語処理", "シゼンゲンゴショリ"),
        ("認知", "ニンチ"), ("神経回路網", "シンケイカイロモウ"), ("知識", "チシキ"), ("合理性", "ゴウリセイ"),
        ("ニューラルネットワーク", "ニューラルネットワーク"), ("ロボティクス", "ロボティクス"),
        ("記号システム仮説", "キゴウシステムカセツ"), ("エージェント", "エージェント"), ("確率", "カクリツ"),
        ("コネクショニズム", "コネクショニズム"), ("ゲーム理論", "ゲームリロン"), ("認知モデル", "ニンチモデル"),
        ("並列推論マシン", "ヘイレツスイロンマシン"), ("マルチエージェント", "マルチエージェント"),
        ("模倣ゲーム", "モホウゲーム"), ("心理学実験", "シンリガクジッケン"), ("知識獲得", "チシキカクトク"),
        ("学習アルゴリズム", "ガクシュウアルゴリズム"), ("サイバネティクス", "サイバネティクス"),
        ("神経科学", "シンケイカガク"), ("長期記憶", "チョウキキオク"), ("意思決定理論", "イシケッテイリロン"),
        ("問題解決", "モンダイカイケツ"), ("深層学習", "シンソウガクシュウ"), ("ネオコグニトロン", "ネオコグニトロン"),
        ("ビッグデータ", "ビッグデータ"), ("論理型言語", "ロンリガタゲンゴ"), ("合理的エージェント", "ゴウリテキエージェント"),
    ];

    /// 実際の生成と同じく用語の一部をランダムに選んで盤面を作ることを繰り返し、
    /// 盤面に入った語数の平均・最小・最大と、包含関係の語（知能と人工知能など）が並んだ回数を出す。
    #[test]
    #[ignore]
    fn board_density() {
        use rand::seq::SliceRandom;
        const TRIALS: usize = 30;
        const SUBSET: usize = 28;
        let mut rng = rand::thread_rng();
        let mut counts = Vec::new();
        let mut giveaways = 0;
        for _ in 0..TRIALS {
            let mut terms: Vec<(&str, &str)> = AI_TERMS.to_vec();
            terms.shuffle(&mut rng);
            terms.truncate(SUBSET);
            let words: Vec<Vec<u8>> = terms.iter().map(|(_, r)| katakana_to_int(r)).collect();
            let surfaces: Vec<String> = terms.iter().map(|(s, _)| s.to_string()).collect();
            let n = words.len();
            let state = crate::beamsearch(words, surfaces.clone(), vec![(0, 0..0); n], vec![50.0; n], 10, 15);
            let used: Vec<&String> = state.is_used_words.iter().enumerate()
                .filter(|(_, u)| **u).map(|(i, _)| &surfaces[i]).collect();
            if used.iter().any(|a| used.iter().any(|b| a != b && a.contains(b.as_str()))) {
                giveaways += 1;
            }
            counts.push(used.len());
        }
        let avg = counts.iter().sum::<usize>() as f64 / TRIALS as f64;
        println!(
            "RESULT side={} avg_words={:.1} min={} max={} giveaway_boards={}/{}",
            State::MAX_SIDE, avg, counts.iter().min().unwrap(), counts.iter().max().unwrap(), giveaways, TRIALS
        );
    }
}
