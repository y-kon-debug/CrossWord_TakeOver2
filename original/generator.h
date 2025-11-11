#pragma once

#include <vector>
#include <string>
#include <map>
#include <iostream>
#include <random>
#include <cassert>

// 型定義
using Score_t = int64_t;
using Dir = bool;

// 定数
const char CHAR_BEGIN = 1;  // ア == CHAR_BEGIN == 1
const char CHAR_NUM = 81;   // カタカナの数
const char CHAR_END = CHAR_BEGIN + CHAR_NUM;

// ヘルパー関数
int64_t rand_int(int64_t l, int64_t r);  // [l, r]
std::string random_katakana_word(int len_l, int len_r, int char_l, int char_r);
template <class X, class L, class R> bool is_range(X x, L l, R r);
template <class X, class Y, class XL, class YL, class XR, class YR>
bool is_range(X x, Y y, XL xl, YL yl, XR xr, YR yr);
std::vector<int> katakana_to_int(std::string katakana_word);
std::string int_to_katakana(const std::vector<int> &katakana_int);

// クロスワード生成クラス
class State {
private:
    // H, W: 高さ, 幅
    // state: 盤面の状況
    // right[x][y]: state[x][y]の単語が右向きか
    // down[x][y]: state[x][y]の単語が下向きか

    size_t H = 0, W = 0;
    std::vector<std::string> state;
    std::vector<std::vector<bool>> right, down;
    static const Dir RIGHT = false, DOWN = true;

    // word_num: 単語数
    // words: 単語リスト
    // is_used_words: 単語を使ったか
    size_t word_num;
    std::vector<std::string> words;
    std::vector<bool> is_used_words;

    // 評価値
    Score_t evaluated_score = 0;

public:
    struct Action {
        static const int overlap_weight = 1000;
        static const int expand_state_weight = -50;
        static const int char_weight = 3;

        Score_t eval;
        int x, y;
        Dir dir;
        size_t word_index;
        int overlap_count;

        bool operator<(const Action& b) const { return eval < b.eval; }
    };

private:
    // state[xi][yi], state[xj][yj] が out_of_range にならないように盤面を広げる
    void expand_state(int xi, int yi, int xj, int yj);
    void put_word(const size_t word_index, int x, int y, Dir dir);
    void put_word(const Action& act);
    void init_state(int init_word_index);
    bool detecting_overlap_error(char c, size_t x, size_t y, Dir dir);
    uint8_t get_overlap_count(const std::string& word, int x, int y, Dir dir);
    int count_expand_tile(const Action& a);
    Score_t evaluate_action(const Action& a);
    Action make_action(int x, int y, Dir dir, size_t word_index);
    std::vector<Action> get_actions();
    void greedy_action(std::vector<Action>& actions);
    Score_t evaluate();

public:
    State(const std::vector<std::string>& _words, int init_word_index = -1);
    State(const State& other);  // コピーコンストラクタ

    // 出力関数
    void print(std::ostream& os = std::cout);
    void print_katakana(std::ostream& os = std::cout);
    void print_use_word(std::ostream& os = std::cout);

    // アクション実行関数
    void greedy_action();
    void greedy(int loop_num = -1);

    // ビームサーチ関連
    std::vector<State> best_x_State(int x = 5);

    // 評価・比較関数
    bool operator<(const State& s) const { return evaluated_score < s.evaluated_score; }
    bool operator>(const State& s) const { return evaluated_score > s.evaluated_score; }
    Score_t get_evaluated_score() const { return evaluated_score; }

    // 盤面情報取得関数
    size_t getHeight() const { return H; }
    size_t getWidth() const { return W; }
    char getCell(size_t i, size_t j) const { return state[i][j]; }
    const std::vector<std::string>& getState() const { return state; }
    bool getRightCell(size_t i, size_t j) const { return right[i][j]; }
    bool getDownCell(size_t i, size_t j) const { return down[i][j]; }
};

// ビームサーチ関数
State beamsearch(const std::vector<std::string>& words,
                 const int beam_width = 3,
                 const int beam_depth = 10);