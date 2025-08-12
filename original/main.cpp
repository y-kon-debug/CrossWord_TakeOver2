// g++ -std=gnu++17 main.cpp && ./a.out

#include <strings.h>
#include <algorithm>
#include <cassert>
#include <fstream>
#include <iostream>
#include <queue>
#include <random>
#include <string>
#include <vector>
#include "def.cpp"

using Score_t = int64_t;
using Dir = bool;
const char CHAR_BEGIN = 1;  // ア == CHAR_BEGIN == 1
const char CHAR_NUM = 81;   // カタカナの数
const char CHAR_END = CHAR_BEGIN + CHAR_NUM;

// 疑似乱数ではない乱数
int64_t rand_int(int64_t l, int64_t r) {  // [l, r]
  static std::random_device rd;
  static std::mt19937 gen(rd());
  return std::uniform_int_distribution<int64_t>(l, r)(gen);
}

// len \in [len_l, len_r)
// c \in [char_l, char_r)
std::string rand_string(int len_l, int len_r, char char_l, char char_r) {
  std::string ret;
  int len = rand_int(len_l, len_r - 1);
  for (int i = 0; i < len; i++) {
    ret += (char)(rand_int(char_l, char_r - 1));
  }
  return ret;
}

// x \in [l, r)
template <class X, class L, class R> bool is_range(X x, L l, R r) {
  return l <= x && x < r;
}

template <class X, class XL, class XR, class Y, class YL, class YR>
bool is_range(X x, Y y, XL xl, YL yl, XR xr, YR yr) {
  return xl <= x && x < xr && yl <= y && y < yr;
}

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

    bool operator<(Action& b) { return eval < b.eval; }
  };

 private:
  // state[xi][yi], state[xj][yj] が out_of_range にならないように盤面を広げる
  // xi <= xj, yi <= yj
  // xi < 0 なら xi = 0 となるように上を広げる
  // yi も同様
  void expand_state(int xi, int yi, int xj, int yj) {
    int dx = std::max(0, -xi);
    int dy = std::max(0, -yi);
    int nH = std::max<size_t>(H + dx, xj + 1 + dx);
    int nW = std::max<size_t>(W + dy, yj + 1 + dy);

    if (H == nH && W == nW) return;

    std::vector<std::string> nstate = std::vector(nH, std::string(nW, '\0'));
    std::vector<std::vector<bool>> nright, ndown;
    nright = std::vector(nH, std::vector<bool>(nW));
    ndown = std::vector(nH, std::vector<bool>(nW));
    for (size_t i = 0; i < H; i++) {
      for (size_t j = 0; j < W; j++) {
        nstate[i + dx][j + dy] = state[i][j];
        nright[i + dx][j + dy] = right[i][j];
        ndown[i + dx][j + dy] = down[i][j];
      }
    }

    swap(state, nstate);
    swap(right, nright);
    swap(down, ndown);
    H = nH;
    W = nW;
  }

  void put_word(const size_t word_index, int x, int y, Dir dir) {
    is_used_words[word_index] = true;
    const std::string& word = words[word_index];
    int word_len = word.size();

    int dx = 0, dy = 0;
    if (dir == DOWN) dx = 1;
    if (dir == RIGHT) dy = 1;

    expand_state(x, y, x + (word_len + 1) * dx, y + (word_len + 1) * dy);
    if (x < 0) x = 0;
    if (y < 0) y = 0;

    assert(state[x][y] == '\0');
    down[x][y] = true;
    right[x][y] = true;

    int end_x = x + (word_len + 1) * dx;
    int end_y = y + (word_len + 1) * dy;
    assert(state[end_x][end_y] == '\0');
    down[end_x][end_y] = true;
    right[end_x][end_y] = true;

    for (int i = 0; i < word_len; i++) {
      int nx = x + (1 + i) * dx;
      int ny = y + (1 + i) * dy;
      assert(state[nx][ny] == '\0' || word[i] == state[nx][ny]);
      state[nx][ny] = word[i];
      if (dir == DOWN) {
        down[nx][ny] = true;
      }
      if (dir == RIGHT) {
        right[nx][ny] = true;
      }
    }

    evaluate();
  }

  void put_word(const Action& act) {
    put_word(act.word_index, act.x, act.y, act.dir);
  }

  // 単語数1の初期盤面を作成
  void init_state(int init_word_index) {
    size_t idx = init_word_index;
    if (idx == -1) idx = rand_int(0, word_num - 1);

    size_t word_len = words[idx].size();
    is_used_words[idx] = true;
    expand_state(0, 0, 0, word_len + 1);

    put_word(idx, 0, 0, RIGHT);
  }

  // error -> true
  bool detecting_overlap_error(char c, size_t x, size_t y, Dir dir) {
    if (CHAR_BEGIN <= state[x][y] && c != state[x][y]) return true;

    // state[x][y] == 0 or c == state[x][y]
    if (dir == RIGHT) {
      if (right[x][y] == true) return true;
      if (down[x][y] == true) return false;

      if (is_range(x - 1, y, 0, 0, H, W) && right[x - 1][y] == true)
        return true;
      if (is_range(x + 1, y, 0, 0, H, W) && right[x + 1][y] == true)
        return true;
    }

    if (dir == DOWN) {
      if (down[x][y] == true) return true;
      if (right[x][y] == true) return false;

      if (is_range(x, y - 1, 0, 0, H, W) && down[x][y - 1] == true) return true;
      if (is_range(x, y + 1, 0, 0, H, W) && down[x][y + 1] == true) return true;
    }
    return false;
  }

  // "\0{word}\0" を埋め込むことを考える
  // 最初に '\0' があるため、+1してる場所がある
  uint8_t get_overlap_count(const std::string& word, int x, int y, Dir dir) {
    size_t len = word.size();
    uint8_t overlap_count = 0;

    int dx = 0, dy = 0;
    if (dir == DOWN) dx = 1;
    if (dir == RIGHT) dy = 1;

    if (is_range(x, y, 0, 0, H, W) && state[x][y] != '\0') return 0;

    for (int i = 0; i < len; i++) {
      int nx = x + (i + 1) * dx;
      int ny = y + (i + 1) * dy;
      if (is_range(nx, ny, 0, 0, H, W) == false) continue;
      if (detecting_overlap_error(word[i], nx, ny, dir)) return 0;
      if (word[i] == state[nx][ny]) overlap_count++;
    }

    int end_x = x + (len + 1) * dx;
    int end_y = y + (len + 1) * dy;
    if (is_range(end_x, end_y, 0, 0, H, W) && state[end_x][end_y] != '\0')
      return 0;

    return overlap_count;
  }

  int count_expand_tile(const Action& a) {
    int word_len = words[a.word_index].size();
    int dx = a.dir == DOWN;
    int dy = a.dir == RIGHT;

    int xi = a.x, yi = a.y;
    int xj = xi + word_len + 2;
    int yj = yj + word_len + 2;
    int dH = std::max(0, -xi) + std::max(0, xj - int(H));
    int dW = std::max(0, -yi) + std::max(0, yj - int(W));
    return dH * W + H * dW + dH * dW;
  }

  Score_t evaluate_action(const Action& a) {
    Score_t ret = 0;
    int oc = a.overlap_count;
    int oc2 = oc * oc;
    ret += a.overlap_weight * oc2;
    // ret += a.char_weight * words[a.word_index].size();
    ret += a.expand_state_weight * count_expand_tile(a);
    return ret;
  }

  Action make_action(int x, int y, Dir dir, size_t word_index) {
    Action ret = {0, x, y, dir, word_index};
    ret.overlap_count = get_overlap_count(words[word_index], x, y, dir);
    ret.eval = evaluate_action(ret);
    return ret;
  }

  // O(HW \sum{words[i].size()}) になりそう
  std::vector<Action> get_actions() {
    std::vector<Action> ret;
    for (size_t i = 0; i < word_num; i++) {
      if (is_used_words[i]) continue;
      int word_len = words[i].size();

      for (int x = -word_len - 5; x < (int)H; x++) {
        for (int y = -word_len - 5; y < (int)W; y++) {
          Action right_action = make_action(x, y, RIGHT, i);
          if (right_action.overlap_count > 0) ret.push_back(right_action);
          Action down_action = make_action(x, y, DOWN, i);
          if (down_action.overlap_count > 0) ret.push_back(down_action);
        }
      }
    }
    return ret;
  }

  void greedy_action(std::vector<Action>& actions) {
    static const int INF = 1 << 30;
    Action best = {-INF, 0, 0, 0, 0, 0};
    for (Action& act : actions) {
      if (best < act) best = act;
    }
    if (best.overlap_count > 0) {
      put_word(best);
    }
  }

  Score_t evaluate() {
    Score_t eval = 0;

    static const int overlap_weight = 1000;
    static const int expand_state_weight = -50;
    static const int char_weight = 3;
    int cnt1 = 0, cnt2 = 0;
    for (int i = 0; i < H; i++) {
      for (int j = 0; j < W; j++) {
        int tmp = right[i][j] + down[i][j];
        if (tmp == 2) cnt2++;
        if (tmp == 1) cnt1++;
      }
    }
    eval += cnt2 * overlap_weight;
    eval += cnt1 * char_weight;
    eval += H * W * expand_state_weight;
    eval *= 1000;

    std::vector<Score_t> best(word_num);
    for (Action& act : get_actions()) {
      best[act.word_index] = std::max(best[act.word_index], act.eval);
    }
    for (Score_t& x : best) eval += x;
    evaluated_score = eval;
    return eval;
  }

 public:
  State(const std::vector<std::string>& _words, int init_word_index = -1)
      : word_num(_words.size()), words(_words), is_used_words(word_num) {
    init_state(init_word_index);
  }

  // int による出力
  void print(std::ostream& os = std::cout) {
    os << "H: " << H << "\n";
    os << "W: " << W << "\n";
    for (size_t i = 0; i < H; i++) {
      for (size_t j = 0; j < W; j++) {
        if (state[i][j] == 0)
          os << " ";
        else
          os << (int)state[i][j];
        os << "\t\n"[j + 1 == W];
      }
    }
  }

  // カタカナによる出力
  void print_katakana(std::ostream& os = std::cout) {
    os << "H: " << H << "\n";
    os << "W: " << W << "\n";
    for (size_t i = 0; i < H; i++) {
      for (size_t j = 0; j < W; j++) {
        if (state[i][j] == 0)
          os << "　";
        else
          os << int_to_katakana({state[i][j]});
        os << " \n"[j + 1 == W];
      }
    }
  }
  // 使用した単語の出力
  void print_use_word(std::ostream& os = std::cout) {
    std::cout << "単語数：" << word_num << std::endl;
    for (int i = 0; i < word_num; i++) {
      for (auto word : words[i]) std::cout << int_to_katakana({word});
      std::cout << "\n";
    }
  }

  // O(HW \sum{words[i].size()}) になりそう
  void greedy_action() {
    Action best = {-(1 << 30), 0, 0, 0, 0, 0};
    std::vector<Action> actions = get_actions();
    for (Action& act : actions) {
      if (best < act) best = act;
    }
    if (best.overlap_count > 0) {
      put_word(best);
    }
  }

  void greedy(int loop_num = -1) {
    if (loop_num == -1) loop_num = word_num - 1;

    for (int i = 0; i < loop_num; i++) {
      std::vector<Action> actions = get_actions();
      greedy_action(actions);
    }
  }

  std::vector<State> best_x_State(int x = 5) {
    std::vector<State::Action> Actions = get_actions();
    sort(Actions.rbegin(), Actions.rend());

    std::vector<State> ret;
    for (int i = 0; i < std::min<int>(Actions.size(), x); i++) {
      State tmp(*this);
      tmp.put_word(Actions[i]);
      ret.push_back(tmp);
    }
    return ret;
  }

  bool operator<(const State& s) { return evaluated_score < s.evaluated_score; }
  bool operator>(const State& s) { return evaluated_score > s.evaluated_score; }
  Score_t get_evaluated_score() const { return evaluated_score; }
};

bool operator<(const State& a, const State& b) {
  return a.get_evaluated_score() < b.get_evaluated_score();
}
bool operator>(const State& a, const State& b) {
  return a.get_evaluated_score() > b.get_evaluated_score();
}
bool operator<(const State::Action &a, const State::Action &b) {
  return a.eval < b.eval;
}
bool operator>(const State::Action &a, const State::Action &b) {
  return a.eval > b.eval;
}

State beamsearch(const std::vector<std::string> words,
                 const int beam_width,
                 const int beam_depth) {
  int n = words.size();

  using PQ =
      std::priority_queue<State, std::vector<State>, std::greater<State>>;
  PQ pq;
  for (int i = 0; i < n; i++) {
    State s(words, i);
    pq.push(s);
  }

  State ret(words);
  for (int i = 0; i < beam_depth; i++) {
    // std::cout << "beamsearch, i = " << i << std::endl;
    // ret.print();
    PQ npq;
    for (int j = 0; !pq.empty() && j < beam_width; j++) {
      State now = pq.top();
      pq.pop();
      std::vector<State> res = now.best_x_State(5);
      for (const State& s : res) {
        npq.push(s);
        if (ret < s) {
          ret = s;
        }
      }
    }
    swap(pq, npq);
  }
  return ret;
}

int main() {
  // ファイルの読み込み
  std::ifstream fin("./2022_sample.txt");
  int n = 0;                            // 使用する単語数
  std::vector<std::string> s1, s2, s3;  // 漢字, カタカナ, 年ごとの出現頻度数

  while (true) {
    std::string c1 = "", c2 = "", c3 = "";
    fin >> c1 >> c2 >> c3;
    if (c1 == "" || c2 == "" || c3 == "") break;
    s1.push_back(c1);
    s2.push_back(c2);
    s3.push_back(c3);
    n++;
  }

  // 単語をカタカナ -> int にキャストして使えるようにする
  std::vector<std::string> words;  // 使用する単語
  for (int i = 0; i < n; i++) {
    // std::cout << s1[i] << " " << s2[i] << " " << s3[i] << std::endl;
    std::vector<int> int_s2 = katakana_to_int(s2[i]);
    std::string s;
    for (auto i : int_s2) s += char(i);
    words.push_back(s);
  }

  State state(words);
  state.print_use_word();
  state.greedy();
  // state.print();
  state.print_katakana();

  State beam_res = beamsearch(words, 5, 5);
  // beam_res.print();
  beam_res.print_katakana();
}