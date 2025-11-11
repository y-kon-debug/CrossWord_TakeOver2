#include <Siv3D.hpp> // Siv3D v0.6.13
#include <strings.h>
#include <algorithm>
#include <cassert>
#include <fstream>
#include <iostream>
#include <queue>
#include <string>
#include <random>
#include <cmath>
#include <string>
#include <vector>
#include <chrono>
#include "generator.h"

using namespace std;

bool is_generate = true;

string genre = "経済"; // ジャンル
string file_name; // 開くファイル名
std::vector<std::string> words;  // 使用する単語

string category_s_utf8;
// 以下、クロスワードパズルのゲーム

const size_t width = 1440; // 画面の横サイズ
const size_t height = 780; // 画面の縦サイズ
int32 scene = 1; // シーン管理
TextEditState input_word; // 単語を入力するテキストボックス
size_t category1 = -1; // ジャンル選択画面で選ぶ時のラジオボタンの変数
size_t category2 = -1; // ジャンル選択画面で選ぶ時のラジオボタンの変数
size_t category3 = -1; // ジャンル選択画面で選ぶ時のラジオボタンの変数
int32 now_x = 0, now_y = 0; // カーソルを合わせている(x, y)座標
Grid<int32> grid_h_hint; // 縦のヒントのマスを入れる場所
Grid<int32> grid_w_hint; // 横のヒントのマスを入れる場所
HashTable<int32, String> h_hint_sentence = {}; // 縦のヒントを格納するハッシュテーブル
HashTable<int32, String> w_hint_sentence = {}; // 横のヒントを格納するハッシュテーブル
HashTable<int32, String> h_header_sentence = {}; // 縦の本文を格納するハッシュテーブル
HashTable<int32, String> w_header_sentence = {}; // 横の本文を格納するハッシュテーブル
HashTable<int32, String> h_sentence_sentence = {}; // 縦の本文を格納するハッシュテーブル
HashTable<int32, String> w_sentence_sentence = {}; // 横の本文を格納するハッシュテーブル
HashTable<String, String> hint_sentence = {}; // ヒント文
HashTable<String, String> header_sentence = {}; // 見出し文
HashTable<String, String> sentence_sentence = {}; // 本文
Grid<char32_t> grid_input_word; // 盤面の状態を保持する配列
bool is_error = false; // 入力形式にエラーがあるかどうか
bool is_initialize_start = false; // generate ボタンを押したかどうか（タイマーの初期値がおかしくなるため使用）
bool is_show_article = false; // 記事の詳細を表示するかどうかの判定
bool is_draw_log = false; // ログに答えを埋め込んだかどうかの変数
bool is_first_article_push = false; // 「新聞記事を読む」ボタンを初めて押したかどうか
int32 article_h_ind = -1; // 表示する縦の記事の index
int32 article_w_ind = -1; // 表示する横の記事の index
DateTime start_time;
DateTime end_time;
DateTime now_time;
DateTime play_time;
DateTime article_time; // 新聞記事を読み始めた時間
int32 sum_article_time = 0; // 合計の新聞記事を読んだ時間
int32 dir_parity = -1; // hover のために使う向きを管理するもの（0 := 下, 1 := 右）
int32 cell_click_x = -1; // 存在するマスを押した時の x マス座標
int32 cell_click_y = -1; // 存在するマスを押した時の y マス座標
Array<bool> seen_article_h(100, false); // 縦の単語の新聞記事を開いたかどうか
Array<bool> seen_article_w(100, false); // 横の単語の新聞記事を開いたかどうか
Array<String> one_word; // 新聞記事を読む & 正解
Array<String> two_word; // 新聞記事を読まない & 正解
Array<String> three_word; // 新聞記事を読む & 不正解
Array<String> four_word; // 新聞記事を読まない & 不正解

// キーボードのログ
TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/sample.txt", OpenMode::Append };

// 以下は実験参加者
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/TomokaSinoda.txt", OpenMode::Append }; // 12/12-4
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/MoeSawada.txt", OpenMode::Append }; // 12-12-5
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/HirokiTasaka.txt", OpenMode::Append }; // 12-13-2
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/AguriKato.txt", OpenMode::Append }; // 12-13-3
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/KentaSaito.txt", OpenMode::Append }; // 12-16-1
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/HodorigoYamamoto.txt", OpenMode::Append }; // 12-16-4
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/SumieShibuya.txt", OpenMode::Append }; // 12-17-2
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/NaotakaIzumi.txt", OpenMode::Append }; // 12-17-4
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/YukiOtaga.txt", OpenMode::Append }; // 12-18-2
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/YukiMatumura.txt", OpenMode::Append }; // 12-18-3
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/AkihitoYoda.txt", OpenMode::Append }; // 12-19-2


//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/.txt", OpenMode::Append };

// 以下は IMLab
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/TakumiOhara.txt", OpenMode::Append };
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/ShunsukeJyozawa.txt", OpenMode::Append };
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/TomoyaNakamura.txt", OpenMode::Append };
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/SoratakaNegishi.txt", OpenMode::Append };
//TextWriter writer{ U"/Users/imlab/Documents/ryusuke920/クロスワードパズル/examples/empty/App/log/YasuyukiSumi.txt", OpenMode::Append };


// def.cpp は generator.cpp に移動しました

// クロスワード生成関連の関数は generator.cpp に移動しました


// State クラスは generator.h と generator.cpp に移動しました
/*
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

    for (size_t i = 0; i < len; i++) {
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
    int yj = yi + word_len + 2;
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
    for (size_t i = 0; i < word_num; i++) {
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
      if ( 14 <= H && H <= 14 && 14 <= W && W <= 14 ) {
          is_generate = true;
          grid_input_word = Grid<char32_t>(W, H);
          writer.writeln( U"H: " + Format(H) + U", W: " + Format(W));
            for (size_t i = 0; i < H; i++) {
                for (size_t j = 0; j < W; j++) {
                    if (state[i][j] == 0) {
                        writer.write( U"　" );
                    } else {
                        std::string katakana = int_to_katakana({state[i][j]});
                        String S_katakana = Unicode::FromUTF8(katakana);
                        writer.write(S_katakana);
                    }
                    if (j + 1 == W) writer.writeln();
                    else writer.write(Format( U"\t" ));
                }
            }
        }
    }
    
    // クロスワードパズルの盤面色々を描く
    void draw_grid(Font fh1, Font fh2, Font fh3, Font fh4, Font fh5, Font fh6, Font fh7) {
        // 背景色を変更する
        Scene::SetBackground( Color(33, 47, 84) );
        
        // BFS で黒マスを発見する（マス目を描く時に同時に行いたいのであらかじめ計算しておく）
        deque<pair<int, int>> que;
        vector<vector<bool>> visited(H, vector<bool>(W, false));

        que.push_back({0, 0});
        visited[0][0] = true;
        vector<pair<int, int>> d = {{1, 0}, {-1, 0}, {0, 1}, {0, -1}};
        while (!que.empty()) {
            int vy, vx;
            tie(vy, vx) = que.front();
            que.pop_front();

            for (const auto& [dy, dx] : d) {
                size_t ny = vy + dy;
                size_t nx = vx + dx;

                if (!(0 <= nx && nx < W && 0 <= ny && ny < H)) {
                    continue;
                }

                if (!visited[ny][nx] && state[ny][nx] == 0) {
                    visited[ny][nx] = true;
                    que.push_back({ny, nx});
                }
            }
        }
        
        // 周囲の線を描く
        // クロスワードパズルの盤面のサイズ（width*0,7, height*0.8）

        const int32 grid_size_w = width * 0.7; // 盤面の横のサイズ
        const int32 grid_size_h = height * 0.8; // 盤面の縦のサイズ
        const int32 start_w = width * 0.01; // 盤面の始点のx座標
        const int32 start_h = height * 0.19; // 盤面の始点のy座標
        
        // 盤面の背景色
        Rect{ 0, start_h, grid_size_w, height - start_h }.drawFrame(6, Color(229, 236, 254) );
        
        const int32 cell_size = min(grid_size_w / (W - 2), grid_size_h / (H - 2) ) * 0.97;
//        Print << cell_size; // セルサイズの出力
        const int32 span_w = (grid_size_w - (cell_size * (W - 2))) / 2; // 左上詰めにならないように余白を計算して中央に寄せる（続く）↓
        // [grid_size_w - {cell_size * (W - 2)}] / 2
        const int32 span_h = (grid_size_h - (cell_size * (H - 2))) / 2; // 左上詰めにならないように余白を計算して中央に寄せる（続く）↓
        // [grid_size_h - {cell_size * (H - 2)}] / 2
        for (size_t i = 1; i < H - 1; i++) {
            for (size_t j = 1; j < W - 1; j++) {
                // セルの背景色を付ける
                if (state[i][j] != 0) {
                    Rect{ start_w + cell_size * (j - 1) + span_w, start_h + cell_size * (i - 1) + span_h, cell_size, cell_size }.draw( Color( 229, 236, 254 ) ).drawFrame(3, Color(33, 47, 84) );
                } else {
//                    Rect{ start_w + cell_size * (j - 1) + span_w, start_h + cell_size * (i - 1) + span_h, cell_size, cell_size }.draw( Color(83, 83, 83) );
                }
            }
        }
        // hover を付ける
        Point mouse;
        mouse = Cursor::Pos();
//        Print << mouse.x;
//        Print << mouse.y;
        for (size_t i = 1; i < H - 1; i++) {
            for (size_t j = 1; j < W - 1; j++) {
                // 各セルの(sx, sy), (gx, gy)
                const size_t s_w = start_w + cell_size * (j - 1) + span_w;
                const size_t e_w = start_w + cell_size * j + span_w;
                const size_t s_h = start_h + cell_size * (i - 1) + span_h;
                const size_t e_h = start_h + cell_size * i + span_h;
                
                if (is_show_article) continue; // 新聞記事を開いている間は操作をしない（戻った時に初期化されるバグ）
                
                if (s_w <= mouse.x && mouse.x < e_w && s_h <= mouse.y && mouse.y < e_h) {
                    if (MouseL.down()) {
                        
                        // 存在するマスを押しているかどうか
                        if (state[i][j] == 0) {
                            cell_click_y = -1;
                            cell_click_x = -1;
                            dir_parity = -1;
                        }
                        
                        if (dir_parity == -1) { // 未選択の場合
                            if (grid_h_hint[i][j] != 0 and grid_w_hint[i][j] != 0) {
                                dir_parity = 0; // 未選択から始めて押した時は縦方向にする
                                cell_click_y = i;
                                cell_click_x = j;
                            } else if (grid_h_hint[i][j] != 0) {
                                dir_parity = 0; // 縦方向のみ単語が存在する場合は縦にする
                                cell_click_y = i;
                                cell_click_x = j;
                            } else if (grid_w_hint[i][j] != 0) {
                                dir_parity = 1; // 横方向のみ単語が存在する場合は横にする
                                cell_click_y = i;
                                cell_click_x = j;
                            }
                        } else if (dir_parity == 0) { // 縦方向に単語が存在する場合
                            if (grid_h_hint[i][j] != 0 and grid_w_hint[i][j] != 0) {
                                dir_parity = 1; // 未選択から始めて押した時は縦方向にする
                                cell_click_y = i;
                                cell_click_x = j;
                            } else if (grid_h_hint[i][j] != 0) {
                                dir_parity = 0; // 縦方向のみ単語が存在する場合は縦にする
                                cell_click_y = i;
                                cell_click_x = j;
                            } else if (grid_w_hint[i][j] != 0) {
                                dir_parity = 1; // 横方向のみ単語が存在する場合は横にする
                                cell_click_y = i;
                                cell_click_x = j;
                            }
                        }  else if (dir_parity == 1) { // 横方向に単語が存在する場合
                            if (grid_h_hint[i][j] != 0 and grid_w_hint[i][j] != 0) {
                                dir_parity = 0; // 未選択から始めて押した時は縦方向にする
                                cell_click_y = i;
                                cell_click_x = j;
                            } else if (grid_h_hint[i][j] != 0) {
                                dir_parity = 0; // 縦方向のみ単語が存在する場合は縦にする
                                cell_click_y = i;
                                cell_click_x = j;
                            } else if (grid_w_hint[i][j] != 0) {
                                dir_parity = 1; // 横方向のみ単語が存在する場合は横にする
                                cell_click_y = i;
                                cell_click_x = j;
                            }
                        }
                    }
                    // 何もマスを選択していない場合には hover　を適用する
                    if (dir_parity == -1 and state[i][j] != 0) {
                        Rect{ s_w, s_h, cell_size, cell_size }.draw( ColorF{ 1.0, 1.0, 0.0, 0.8 });
                    }
                }
            }
        }
        
        // Print << U"向き = " << dir_parity << U", 選択マス（x, y）= (" << cell_click_x << U", " << cell_click_y << U")";
        
        // 特定のマスを選択している時の hover 処理
        if (dir_parity == 0 and cell_click_x != -1 and cell_click_y != -1) {
            int32 t = 0;
            while (true) {
                const size_t s_w = start_w + cell_size * (cell_click_x - 1) + span_w;
                const size_t s_h = start_h + cell_size * (cell_click_y + t - 1) + span_h;
                if (state[cell_click_y + t][cell_click_x] != 0) {
                    Rect{ s_w, s_h, cell_size, cell_size }.draw( ColorF{ 1.0, 1.0, 0.0, 0.5 });
                } else {
                    break;
                }
                t++;
            }
        } else if (dir_parity == 1 and cell_click_x != -1 and cell_click_y != -1) {
            int32 t = 0;
            while (true) {
                const size_t s_w = start_w + cell_size * (cell_click_x + t - 1) + span_w;
                const size_t s_h = start_h + cell_size * (cell_click_y - 1) + span_h;
                if (state[cell_click_y][cell_click_x + t] != 0) {
                    Rect{ s_w, s_h, cell_size, cell_size }.draw( ColorF{ 1.0, 1.0, 0.0, 0.5 });
                } else {
                    break;
                }
                t++;
            }
        }

        // 座標を特定する
        // ゼロ除算対策
        if (cell_size > 0) {
            now_x = (mouse.x - (start_w + span_w)) / cell_size + 1;
            now_y = (mouse.y - (start_h + span_h)) / cell_size + 1;
//            Print << now_x << U" " << now_y;
        }
        
        // ヒントの番号を決める
        grid_h_hint = Grid<int32>(W, H, 0);
        grid_w_hint = Grid<int32>(W, H, 0);
        // 縦方向について
        int32 hint_num = 1; // ヒントのindex
        for (size_t i = 1; i < H - 1; i++) {
            for (size_t j = 1; j < W - 1; j++) {
                if (state[i][j] != 0) {
                    size_t hint_start_h = i;
                    while (state[hint_start_h - 1][j] != 0) {
                        hint_start_h -= 1;
                    }
                    // 縦に１のマスを数えないようにする
                    if (grid_h_hint[hint_start_h][j] == 0 && state[hint_start_h + 1][j] != 0) {
                        grid_h_hint[hint_start_h][j] = hint_num;
                        hint_num += 1;
                    }
                }
            }
        }
        // 横方向について
        for (size_t i = 1; i < H - 1; i++) {
            for (size_t j = 1; j < W - 1; j++) {
                if (state[i][j] != 0) {
                    int32 hint_start_w = j;
                    while (state[i][hint_start_w - 1] != 0) {
                        hint_start_w -= 1;
                    }
                    // 横に１のマスを数えないようにする
                    if (grid_w_hint[i][hint_start_w] == 0 && state[i][hint_start_w + 1] != 0) {
                        // 縦の番号が振られていない時は新しく番号を作成する
                        if (grid_h_hint[i][hint_start_w] == 0) {
                            grid_w_hint[i][hint_start_w] = hint_num;
                            hint_num += 1;
                        } else {
                            // 縦の番号が既に振られている時には番号を新規で作成しない
                            grid_w_hint[i][hint_start_w] = grid_h_hint[i][hint_start_w];
                        }
                    }
                }
            }
        }
        
        // ヒントの番号を表示する
        for (size_t i = 1; i < H - 1; i++) {
            for (size_t j = 1; j < W - 1; j++) {
                // 両方のヒントが存在する場合は片方のみ出力する
                if (grid_h_hint[i][j] != 0 && grid_w_hint[i][j] != 0) {
                    fh1(grid_h_hint[i][j]).draw(start_w + cell_size * (j - 1) + span_w, start_h + cell_size * (i - 1) + span_h, Color(0, 0, 0) );
                } else {
                    // 縦のヒントの番号表示
                    if (grid_h_hint[i][j] != 0) {
                        fh1(grid_h_hint[i][j]).draw(start_w + cell_size * (j - 1) + span_w, start_h + cell_size * (i - 1) + span_h, Color(0, 0, 0) );
                    }
                    // 横のヒントの番号表示
                    if (grid_w_hint[i][j] != 0) {
                        fh1(grid_w_hint[i][j]).draw(start_w + cell_size * (j - 1) + span_w, start_h + cell_size * (i - 1) + span_h, Color(0, 0, 0) );
                    }
                }
            }
        }

        // テキストボックス（単語の入力欄）
        {
            Mat3x2 mat1 = Mat3x2::Identity();
            mat1 = Mat3x2::Scale(1.9, Scene::Center());
            // 座標変換行列を適用する（マウスカーソルにも適用）
            const Transformer2D transformer1{ mat1, TransformCursor::Yes };
            SimpleGUI::TextBox(input_word, Vec2{ width * 0.565, 205 }, 273 );
        }
        
        constexpr StringView PlaceholderText = U"単語を入力してください";
        // 空文字列かつ入力欄を非選択の場合にのみ補完する
        if (input_word.text.isEmpty() and !input_word.active) {
            fh3(PlaceholderText).draw( Vec2{ width * 0.63 + 14, 48 }, ColorF{ 0.80 } );
        }

        // 方向・選択しているヒント番号のデバッグ
//        if (dir_parity == 0) fh4( U"縦：", grid_h_hint[cell_click_y][cell_click_x] ).draw( Vec2{ width * 0.65, 183 }, Color(255, 255, 255) );
//        else if (dir_parity == 1) fh4( U"横：", grid_w_hint[cell_click_y][cell_click_x] ).draw( Vec2{ width * 0.65, 183 }, Color(255, 255, 255) );

        // 挿入ボタン
        if (SimpleGUI::Button( U"単語を挿入する", Vec2{ width * 0.865 - 10, 170 } )) {
            // 単語を挿入できるか判定する
            bool is_push_word = true;
            
            int32 input_word_size = input_word.text.size(); // 入力した単語の長さ
            
            // 未入力の場合の処理
            if (input_word_size == 0) {
                is_push_word = false;
            }
            
            // そもそもマスを選択していない場合の処理
            if (dir_parity != 0 and dir_parity != 1) {
                is_push_word = false;
            }
            
            // 入力した文字列長と埋めるマスの長さが一致するかどうか調べる
            // 縦方向
            if (dir_parity == 0) {
                int32 grid_word_size = 0;
                while (true) {
                    if (state[cell_click_y + grid_word_size][cell_click_x] != 0) {
                        grid_word_size++;
                    } else {
                        break;
                    }
                }
                if (input_word_size != grid_word_size) is_push_word = false;
            }
            
            // 横方向
            if (dir_parity == 1) {
                int32 grid_word_size = 0;
                while (true) {
                    if (state[cell_click_y][cell_click_x + grid_word_size] != 0) {
                        grid_word_size++;
                    } else {
                        break;
                    }
                }
                if (input_word_size != grid_word_size) is_push_word = false;
            }
            
            int32 start_second = start_time.day * 86400 + start_time.hour * 3600 + start_time.minute * 60 + start_time.second; // generate を押した時刻（秒）
            now_time = DateTime::Now();
            int32 now_second = now_time.day * 86400 + now_time.hour * 3600 + now_time.minute * 60 + now_time.second; // 現在の時刻（秒）

            int32 play_time = (now_second - start_second);
            int32 play_hour = play_time / 3600;
            int32 play_minute = (play_time - play_hour * 3600) / 60;
            int32 play_second = play_time % 60;
            int32 digit_hour = 2 - (to_string(play_hour).size());
            int32 digit_minute = 2 - (to_string(play_minute).size());
            int32 digit_second = 2 - (to_string(play_second).size());
            String S1, S2, S3;
            Rect{ 1030, 236, 390, 100 }.draw( Color( 255, 255, 255 ) );
            for (int i = 0; i < digit_hour; i++) S1 << U'0';
            for (int i = 0; i < digit_minute; i++) S2 << U'0';
            for (int i = 0; i < digit_second; i++) S3 << U'0';
            
            if (is_push_word) {
                // 入れる場所の文字列と入力文字列の長さが等しいか判定する
                
                // 正しい場合のログの追記
                writer.writeln(U"(" + Format(cell_click_y) + U", " + Format(cell_click_x) + U"), " + Format(input_word.text) + U", " + Format(dir_parity), U", " + S1 + Format(play_hour) + U":" + S2 + Format(play_minute) + U":" + S3 + Format(play_second) );

                // 縦方向
                if (dir_parity == 0) {
                    for (size_t k = 0; k < input_word_size; k++) {
                        grid_input_word[cell_click_y + k][cell_click_x] = input_word.text[k];
                    }
                }
                // 横方向
                if (dir_parity == 1) {
                    for (size_t k = 0; k < input_word_size; k++) {
                        grid_input_word[cell_click_y][cell_click_x + k] = input_word.text[k];
                    }
                }
                input_word.text = U"";
                is_error = false; // エラー文を非表示にする
            } else { // エラーで単語が挿入できない場合
                // エラー場合のログの追記
                writer.writeln(U"error: (" + Format(cell_click_y) + U", " + Format(cell_click_x) + U"), " + Format(input_word.text) + U", " + Format(dir_parity) +  U", " + S1 + Format(play_hour) + U":" + S2 + Format(play_minute) + U":" + S3 + Format(play_second) );
                is_error = true;
            }
            //            Print << input_word.text;
            //            Print << grid_input_word;
        }
    
        // エラー文の表示
        if (is_error) {
            fh2(U"※入力形式に誤りがあります").draw( Vec2{ width * 0.745 - 10, 120 }, Color(255, 0, 0) );
        }
        
        
        // ヒントテーブルを初期化する
        h_hint_sentence.clear();
        w_hint_sentence.clear();
        h_header_sentence.clear();
        w_header_sentence.clear();
        h_sentence_sentence.clear();
        w_sentence_sentence.clear();
        // ヒント文を単語と紐付ける
        for (size_t i = 1; i < H - 1; i++) {
            for (size_t j = 1; j < W - 1; j++) {
                // 縦のヒントを探す
                if (grid_h_hint[i][j] != 0) {
                    int32 ii = i;
                    string hint_word = "";
                    while (true) {
                        if (state[ii][j] != 0) {
                            hint_word += int_to_katakana({state[ii][j]});
                            ii += 1;
                        } else {
                            break;
                        }
                    }
                    // UTF32に変換(string -> String に変換)
                    String hint_word_utf32 = Unicode::FromUTF8(hint_word);
                    h_hint_sentence[grid_h_hint[i][j]] = hint_sentence[hint_word_utf32];
                    h_header_sentence[grid_h_hint[i][j]] = header_sentence[hint_word_utf32];
                    h_sentence_sentence[grid_h_hint[i][j]] = sentence_sentence[hint_word_utf32];
                }
                // 横のヒントを探す
                if (grid_w_hint[i][j] != 0) {
                    int32 jj = j;
                    string hint_word = "";
                    while (true) {
                        if (state[i][jj] != 0) {
                            hint_word += int_to_katakana({state[i][jj]});
                            jj += 1;
                        } else {
                            break;
                        }
                    }
                    // UTF32に変換(string -> String に変換)
                    String hint_word_utf32 = Unicode::FromUTF8(hint_word);
                    w_hint_sentence[grid_w_hint[i][j]] = hint_sentence[hint_word_utf32];
                    w_header_sentence[grid_w_hint[i][j]] = header_sentence[hint_word_utf32];
                    w_sentence_sentence[grid_w_hint[i][j]] = sentence_sentence[hint_word_utf32];
                }
            }
        }
        
        // 焦点を当ててるマスのヒント文を表示する
        
        Rect( 1030, 365, 390, 300 ).draw( Color( 255, 255, 255 ) );
        const int32 hint_sentence_span = 14; // ヒント文を表示する横幅の最大値
        if (dir_parity == 0) { // 縦向きのヒントを表示する場合
            RoundRect{ 1100, 375, 250, 40, 20 }.draw( Color( 232, 126, 233 ) );
            fh2( U"縦のヒント：", Format(grid_h_hint[cell_click_y][cell_click_x]) ).draw( Vec2{ 1146, 377 }, Color( 255, 255, 255 ) );
            size_t show_hint_row = (hint_sentence_span + h_hint_sentence[grid_h_hint[cell_click_y][cell_click_x]].size() - 1) / hint_sentence_span; // ヒントの行数
            for (size_t i = 0; i < show_hint_row; i++) {
                fh2(h_hint_sentence[grid_h_hint[cell_click_y][cell_click_x]].substr(hint_sentence_span * i, hint_sentence_span)).draw( Vec2{ 1050, 425 + 30 * i }, Color(0, 0, 0) );
            }
        } else if (dir_parity == 1) { // 横向きのヒントを表示する場合
            RoundRect{ 1100, 375, 250, 40, 20 }.draw( Color( 51, 160, 198 ) );
            fh2( U"横のヒント：", Format(grid_w_hint[cell_click_y][cell_click_x]) ).draw( Vec2{ 1146, 377 }, Color( 255, 255, 255 ) );
            size_t show_hint_row = (hint_sentence_span + w_hint_sentence[grid_w_hint[cell_click_y][cell_click_x]].size() - 1) / hint_sentence_span; // ヒントの行数
            for (size_t i = 0; i < show_hint_row; i++) {
                fh2(w_hint_sentence[grid_w_hint[cell_click_y][cell_click_x]].substr(hint_sentence_span * i, hint_sentence_span)).draw( Vec2{ 1050, 425 + 30 * i }, Color(0, 0, 0) );
            }
        } else { // ヒントを表示しない場合の処理（どうする？）
            
        }
        
        // 盤面の文字を出力する
        const int32 input_color_R = 64;
        const int32 input_color_G = 64;
        const int32 input_color_B = 64;
        for (size_t i = 1; i < H - 1; i++) {
            for (size_t j = 1; j < W - 1; j++) {
                if (cell_size <= 25) {
                    fh1(grid_input_word[i][j]).draw(start_w + cell_size * (j - 1) + span_w + (cell_size - 15) / 2, start_h + cell_size * (i - 1) + span_h + (cell_size - fh1.height()) / 2, Color(input_color_R, input_color_G, input_color_B));
                } else if (cell_size <= 35) {
                    fh2(grid_input_word[i][j]).draw(start_w + cell_size * (j - 1) + span_w + (cell_size - 25) / 2, start_h + cell_size * (i - 1) + span_h + (cell_size - fh2.height()) / 2, Color(input_color_R, input_color_G, input_color_B));
                } else if (cell_size <= 45) {
                    fh3(grid_input_word[i][j]).draw(start_w + cell_size * (j - 1) + span_w + (cell_size - 35) / 2, start_h + cell_size * (i - 1) + span_h + (cell_size - fh3.height()) / 2, Color(input_color_R, input_color_G, input_color_B));
                } else if (cell_size <= 55) {
                    fh4(grid_input_word[i][j]).draw(start_w + cell_size * (j - 1) + span_w + (cell_size - 45) / 2, start_h + cell_size * (i - 1) + span_h + (cell_size - fh4.height()) / 2, Color(input_color_R, input_color_G, input_color_B));
                } else if (cell_size <= 65) {
                    fh5(grid_input_word[i][j]).draw(start_w + cell_size * (j - 1) + span_w + (cell_size - 55) / 2, start_h + cell_size * (i - 1) + span_h + (cell_size - fh5.height()) / 2, Color(input_color_R, input_color_G, input_color_B));
                } else if (cell_size <= 75) {
                    fh6(grid_input_word[i][j]).draw(start_w + cell_size * (j - 1) + span_w + (cell_size - 65) / 2, start_h + cell_size * (i - 1) + span_h + (cell_size - fh6.height()) / 2, Color(input_color_R, input_color_G, input_color_B));
                } else {
                    fh7(grid_input_word[i][j]).draw(start_w + cell_size * (j - 1) + span_w + (cell_size - 75) / 2, start_h + cell_size * (i - 1) + span_h + (cell_size - fh7.height()) / 2, Color(input_color_R, input_color_G, input_color_B));
                }
            }
        }
        
        // ヒント画面への遷移
        if (SimpleGUI::Button( U"ヒント一覧", Vec2{ width - 385, 170 } )) {
            scene = 4;
        }
        
        // タイマーの描画
        int32 start_second = start_time.day * 86400 + start_time.hour * 3600 + start_time.minute * 60 + start_time.second; // generate を押した時刻（秒）
        now_time = DateTime::Now();
        int32 now_second = now_time.day * 86400 + now_time.hour * 3600 + now_time.minute * 60 + now_time.second; // 現在の時刻（秒）

        int32 play_time = (now_second - start_second);
        int32 play_hour = play_time / 3600;
        int32 play_minute = (play_time - play_hour * 3600) / 60;
        int32 play_second = play_time % 60;
        // Print << play_hour << play_minute << play_second; // プレイ時間のデバッグ
        int32 digit_hour = 2 - (to_string(play_hour).size());
        int32 digit_minute = 2 - (to_string(play_minute).size());
        int32 digit_second = 2 - (to_string(play_second).size());
        String S1, S2, S3;
        Rect{ 1030, 236, 390, 100 }.draw( Color( 255, 255, 255 ) );
        for (int i = 0; i < digit_hour; i++) S1 << U'0';
        for (int i = 0; i < digit_minute; i++) S2 << U'0';
        for (int i = 0; i < digit_second; i++) S3 << U'0';
        if (is_initialize_start) {
            fh6( S1, Format(play_hour), U":", S2, Format(play_minute), U":", S3, Format(play_second) ).draw( Vec2{ 1073, 239 }, Color(0, 0, 0) );
        } else {
            fh6( U"00:00:00" ).draw( Vec2{ 1073, 239 }, Color(0, 0, 0) );
        }
        
        // 新聞記事のボタン
        if (SimpleGUI::Button( U"新聞記事を読む", Vec2{ 1135, 620 } ) && cell_click_y != -1 && cell_click_x != -1) {
            
            is_first_article_push = true;
            // 縦の新聞記事
            if (dir_parity == 0) {
                article_h_ind = grid_h_hint[cell_click_y][cell_click_x];
                seen_article_h[article_h_ind] = true;
            }
            
            // 横の新聞記事
            if (dir_parity == 1) {
                article_w_ind = grid_w_hint[cell_click_y][cell_click_x];
                seen_article_w[article_w_ind] = true;
            }
            
            is_show_article = true;
            
            // 新聞記事を読み始めた時間
            article_time = DateTime::Now();
        }
        
        // 新聞記事の表示（縦）
        if (is_show_article && article_h_ind != -1) {
            
            // 0: 完全透明, 255: 普通の色なので後ろを透明にする
            RoundRect{ 100, 85, width - 200, height - 150, 20 }.draw( Color(255, 255, 255, 200) );
            
            fh2(h_header_sentence[article_h_ind]).draw( Vec2{ 150, 100 }, Color(0, 0, 0) );

            int32 sentence_span = 77;
            String h_sentence = h_sentence_sentence[article_h_ind];
            int32 h_sentence_line = (sentence_span + h_sentence.size() - 1) / sentence_span;
            for (int i = 0; i < h_sentence_line; i++) {
                fh1(h_sentence.substr(sentence_span * i, sentence_span)).draw( Vec2{ width / 4 - 220, 150 + 30*i }, Color(0, 0, 0) );
            }
            
            // 何の単語についての新聞記事を表示しているのか探索する（ログ用）
            string word = "";
            for (int i = 1; i < H - 1; i++) {
                for (int j = 1; j < W - 1; j++) {
                    if (grid_h_hint[i][j] == article_h_ind) {
                        int ii = i;
                        while (true) {
                            if (state[ii][j] == 0) break;
                            word += int_to_katakana({state[ii][j]});
                            ii += 1;
                        }
                    }
                }
            }
            
            String word_utf32 = Unicode::FromUTF8(word);
            
            if (SimpleGUI::Button( U"戻る", Vec2{ width / 2 - 40, height - 130 } )) {
                now_time = DateTime::Now();
                int32 time = static_cast<int32>(std::chrono::duration_cast<std::chrono::seconds>(now_time - article_time).count());
                sum_article_time += time;
                Duration newspaper_start_time = (article_time - start_time); // 新聞記事を読み始めた時刻
//                // タイマーの描画
                
                int32 play_hour = std::chrono::duration_cast<std::chrono::hours>(newspaper_start_time).count();
                int32 play_minute = std::chrono::duration_cast<std::chrono::minutes>(newspaper_start_time).count() % 60;
                int32 play_second = std::chrono::duration_cast<std::chrono::seconds>(newspaper_start_time).count() % 60;
                int32 digit_hour = 2 - (to_string(play_hour).size());
                int32 digit_minute = 2 - (to_string(play_minute).size());
                int32 digit_second = 2 - (to_string(play_second).size());
                String S1, S2, S3;
                Rect{ 1030, 236, 390, 100 }.draw( Color( 255, 255, 255 ) );
                for (int i = 0; i < digit_hour; i++) S1 << U'0';
                for (int i = 0; i < digit_minute; i++) S2 << U'0';
                for (int i = 0; i < digit_second; i++) S3 << U'0';
                writer.writeln( U"新聞記事を読んだ, 単語: " + word_utf32 +  U", 閲覧開始時刻: " + S1, Format(play_hour), U":", S2, Format(play_minute), U":", S3, Format(play_second) + U", 閲覧秒数: " + Format(time) + U"s, 累計閲覧秒数: " + Format(sum_article_time) + U"s");
                
                is_show_article = false;
                article_h_ind = -1;
            }
        }
        
        // error 処理
        if (dir_parity == -1 && is_first_article_push && !is_error) {
            fh2(U"※マスを選択してください").draw( Vec2{ width * 0.745 - 10, 120 }, Color(255, 0, 0) );
        }
        
        // 新聞記事の表示（横）
        if (is_show_article && article_w_ind != -1) {
            
            RoundRect{ 100, 85, width - 200, height - 150, 20 }.draw( Color(255, 255, 255, 200) );
            
            fh2(w_header_sentence[article_w_ind]).draw( Vec2{ 150, 100 }, Color(0, 0, 0) );
            
            int32 sentence_span = 77;
            String w_sentence = w_sentence_sentence[article_w_ind];
            int32 w_sentence_line = (sentence_span + w_sentence.size() - 1) / sentence_span;
            for (int i = 0; i < w_sentence_line; i++) {
                fh1(w_sentence.substr(sentence_span * i, sentence_span)).draw( Vec2{ width / 4 - 220, 150 + 30*i}, Color(0, 0, 0) );
            }
            
            // 何の単語についての新聞記事を表示しているのか探索する（ログ用）
            string word = "";
            for (int i = 1; i < H - 1; i++) {
                for (int j = 1; j < W - 1; j++) {
                    if (grid_w_hint[i][j] == article_w_ind) {
                        int jj = j;
                        while (true) {
                            if (state[i][jj] == 0) break;
                            word += int_to_katakana({state[i][jj]});
                            jj += 1;
                        }
                    }
                }
            }
            
            String word_utf32 = Unicode::FromUTF8(word);
            
            if (SimpleGUI::Button( U"戻る", Vec2{ width / 2 - 40, height - 130 } )) {
                now_time = DateTime::Now();
                int32 time = static_cast<int32>(std::chrono::duration_cast<std::chrono::seconds>(now_time - article_time).count());
                sum_article_time += time;
                Duration newspaper_start_time = (article_time - start_time); // 新聞記事を読み始めた時刻
                // タイマーの描画
                int32 play_hour = std::chrono::duration_cast<std::chrono::hours>(newspaper_start_time).count();
                int32 play_minute = std::chrono::duration_cast<std::chrono::minutes>(newspaper_start_time).count() % 60;
                int32 play_second = std::chrono::duration_cast<std::chrono::seconds>(newspaper_start_time).count() % 60;
                int32 digit_hour = 2 - (to_string(play_hour).size());
                int32 digit_minute = 2 - (to_string(play_minute).size());
                int32 digit_second = 2 - (to_string(play_second).size());
                String S1, S2, S3;
                Rect{ 1030, 236, 390, 100 }.draw( Color( 255, 255, 255 ) );
                for (int i = 0; i < digit_hour; i++) S1 << U'0';
                for (int i = 0; i < digit_minute; i++) S2 << U'0';
                for (int i = 0; i < digit_second; i++) S3 << U'0';

                writer.writeln( U"新聞記事を読んだ, 単語: " + word_utf32 +  U", 閲覧開始時刻: " + S1, Format(play_hour), U":", S2, Format(play_minute), U":", S3, Format(play_second) + U", 閲覧秒数: " + Format(time) + U"s, 累計閲覧秒数: " + Format(sum_article_time) + U"s");
                is_show_article = false;
                article_w_ind = -1;
            }
        }
        
//        Print << H << U" " << W ;
//        Print << grid_h_hint;
//        Print << hint_sentence;
        Console.open();
    }
    
    // ヒントの画面
    void draw_hint(Font fh1, Font fh2, Font fh3, Font fh4, Font fh5, Font fh6, Font fh7) {
        // 背景色を変更する
        Scene::SetBackground( Color(33, 47, 84) );
        
        // 「タテ・ヨコのヒント」の描画
        RoundRect{ 40 + 110, 95, 400, 40, 20 }.draw( Color(232, 126, 233) );
        RoundRect{ 40 + 110 + width / 2, 95, 400, 40, 20 }.draw( Color(51, 160, 198) );
        fh2( U"縦のヒント" ).draw( Vec2{ 290, 97 }, Color(255, 255, 255) );
        fh2( U"横のヒント" ).draw( Vec2{ width / 2 + 290, 97 }, Color(255, 255, 255) );
        const int32 hint_sentence_span = 40; // ヒント文を表示する横幅の最大値
        
        // 縦のヒント文がいくつあるかカウントする
        int32 max_h_hint_num = -1;
        for (auto [key, value]: h_hint_sentence) {
            max_h_hint_num = max(max_h_hint_num, key);
        }
        
        // 各番号のヒントが何文字あるのか取得し何行必要なのかを vector<int> a に格納する
        vector<int> a(max_h_hint_num, 0);
        for (auto [key, value]: h_hint_sentence) {
            a[key - 1] = (hint_sentence_span + value.size() - 1) / hint_sentence_span;
        }

        // 累積和を取る
        for (int i = 1; i < max_h_hint_num; i++) {
            a[i] += a[i - 1];
        }
        
        // 縦のヒント文を表示する
        for (auto [key, value] : h_hint_sentence) {
            const int32 hint_sx = 40;
            const int32 hint_sy = 130;
            if (value.size() > hint_sentence_span) {
                int32 hint_line_size = (hint_sentence_span + value.size() - 1) / hint_sentence_span;
                for (int i = 0; i < hint_line_size; i++) {
                    if (i == 0) fh1(Format(key) + U":" + value.substr(0, hint_sentence_span)).draw( Vec2{ hint_sx, hint_sy + 30 * (a[key - 1] - hint_line_size + (i + 1)) }, Color(255, 255, 255));
                    // ○: ぶんだけ右にずらす
                    else fh1(value.substr(hint_sentence_span * i, hint_sentence_span)).draw( Vec2{ hint_sx + 15, hint_sy + 30 * (a[key - 1] - hint_line_size + (i + 1)) }, Color(255, 255, 255));
                }
            } else {
                fh1(Format(key) + U":" + value).draw( Vec2{ hint_sx, hint_sy + 30 * a[key - 1] }, Color(255, 255, 255));
            }
        }
        
        // 横のヒント文がいくつあるかカウントする
        max_h_hint_num = -1; // 初期化
        for (auto [key, value]: w_hint_sentence) {
            max_h_hint_num = max(max_h_hint_num, key);
        }
        
        // 各番号のヒントが何文字あるのか取得し何行必要なのかを vector<int> a に格納する
        a.assign(max_h_hint_num, 0); // 初期化
        for (auto [key, value]: w_hint_sentence) {
            a[key - 1] = (hint_sentence_span + value.size() - 1) / hint_sentence_span;
        }
        // 累積和を取る
        for (int i = 1; i < max_h_hint_num; i++) {
            a[i] += a[i - 1];
        }
        
        // 縦のヒント文を表示する
        for (auto [key, value] : w_hint_sentence) {
            const int32 hint_sx = 40 + width / 2;
            const int32 hint_sy = 130;
            if (value.size() > hint_sentence_span) {
                int32 hint_line_size = (hint_sentence_span + value.size() - 1) / hint_sentence_span;
                for (int i = 0; i < hint_line_size; i++) {
                    if (i == 0) fh1(Format(key) + U":" + value.substr(0, hint_sentence_span)).draw( Vec2{ hint_sx, hint_sy + 30 * (a[key - 1] - hint_line_size + (i + 1)) }, Color(255, 255, 255));
                    // ○: ぶんだけ右にずらす
                    else fh1(value.substr(hint_sentence_span * i, hint_sentence_span)).draw( Vec2{ hint_sx + 15, hint_sy + 30 * (a[key - 1] - hint_line_size + (i + 1)) }, Color(255, 255, 255));
                }
            } else {
                fh1(Format(key) + U":" + value).draw( Vec2{ hint_sx, hint_sy + 30 * a[key - 1] }, Color(255, 255, 255));
            }
        }
        
        //Print << h_hint_sentence; // 縦のヒント文の Print
        //Print << w_hint_sentence; // 横のヒント文の Print
        
        // クロスワードパズルの盤面画面への遷移
        if (SimpleGUI::Button( U"クロスワードパズルへ戻る", Vec2{ 40, 40 } )) {
            scene = 3;
        }
    }
    
    void draw_result(Font fh1, Font fh2, Font fh3, Font fh4, Font fh5, Font fh6, Font fh7) {
        // 背景色を変更する
        Scene::SetBackground( Color(33, 47, 84) );

        // 周囲の線を描く
        // クロスワードパズルの盤面のサイズ（width*0,7, height*0.8）

        const int32 grid_size_w = width * 0.7; // 盤面の横のサイズ
        const int32 grid_size_h = height * 0.8; // 盤面の縦のサイズ
        const int32 start_w = width * 0.01; // 盤面の始点のx座標
        const int32 start_h = height * 0.19; // 盤面の始点のy座標
        
        // 盤面の背景色
        Rect{ 0, start_h, grid_size_w, height - start_h }.drawFrame(6, Color(229, 236, 254) );
        
        const int32 cell_size = min(grid_size_w / (W - 2), grid_size_h / (H - 2) ) * 0.97;
        const int32 span_w = (grid_size_w - (cell_size * (W - 2))) / 2; // 左上詰めにならないように余白を計算して中央に寄せる（続く）↓
        // [grid_size_w - {cell_size * (W - 2)}] / 2
        const int32 span_h = (grid_size_h - (cell_size * (H - 2))) / 2; // 左上詰めにならないように余白を計算して中央に寄せる（続く）↓
        // [grid_size_h - {cell_size * (H - 2)}] / 2
        for (size_t i = 1; i < H - 1; i++) {
            for (size_t j = 1; j < W - 1; j++) {
                // セルの背景色を付ける
                if (state[i][j] != 0) {
                    Rect{ start_w + cell_size * (j - 1) + span_w, start_h + cell_size * (i - 1) + span_h, cell_size, cell_size }.draw( Color( 229, 236, 254 ) ).drawFrame(3, Color(33, 47, 84) );
                }
            }
        }
        
        //        Print << U"縦マスの番号: " << grid_h_hint;
        //        Print << U"横マスの番号: " << grid_w_hint;
        //        Array<String> one_word; // 新聞記事を読む & 正解
        //        Array<String> two_word; // 新聞記事を読まない & 正解
        //        Array<String> three_word; // 新聞記事を読む & 不正解
        //        Array<String> four_word; // 新聞記事を読まない & 不正解
                
        // 配列の初期化
        one_word.clear();
        two_word.clear();
        three_word.clear();
        four_word.clear();
        
        
        for (size_t i = 1; i < H - 1; i++) {
            for (size_t j = 1; j < W - 1; j++) {
                if (state[i][j] == 0) continue;
                // 縦の単語の正誤判定・配列追加の全探索
                if (grid_h_hint[i][j] != 0) { // 縦の単語の開始
                    String h_correct_word = U""; // 正しい単語
                    int32 ii = 0;
                    bool is_same = true;
                    while (true) {
                        if (state[i + ii][j] == 0)
                            break;
                        string katakana_utf8 = int_to_katakana({state[i + ii][j]});
                        String katakana_utf32 = Unicode::FromUTF8(katakana_utf8);
                        char32_t katakana_char = katakana_utf32[0];
                        // 埋めた文字と異なれば bool を false にする
                        if (katakana_char != grid_input_word[i + ii][j]) is_same = false;
                        ii += 1;
                        h_correct_word += katakana_utf32;
                    }
                    if (is_same && seen_article_h[grid_h_hint[i][j]]) { // 正しく埋めてる & 新聞記事を読んだ
                        one_word.push_back(h_correct_word);
                    } else if (is_same && !seen_article_h[grid_h_hint[i][j]]) { // 正しく埋めてる & 新聞記事を読んでいない
                        two_word.push_back(h_correct_word);
                    } else if (!is_same && seen_article_h[grid_h_hint[i][j]]) { // 正しく埋めてない & 新聞記事を読んだ
                        three_word.push_back(h_correct_word);
                    } else if (!is_same && !seen_article_h[grid_h_hint[i][j]]) { // 正しく埋めてない & 新聞記事を読んでいない
                        four_word.push_back(h_correct_word);
                    }
                }
                
                // 横の単語の正誤判定・配列追加の全探索
                if (grid_w_hint[i][j] != 0) { // 横の単語の開始
                    String w_correct_word = U""; // 正しい単語
                    int32 jj = 0;
                    bool is_same = true;
                    while (true) {
                        if (state[i][j + jj] == 0)
                            break;
                        string katakana_utf8 = int_to_katakana({state[i][j + jj]});
                        String katakana_utf32 = Unicode::FromUTF8(katakana_utf8);
                        char32_t katakana_char = katakana_utf32[0];
                        // 埋めた文字と異なれば bool を false にする
                        if (katakana_char != grid_input_word[i][j + jj]) is_same = false;
                        jj += 1;
                        w_correct_word += katakana_utf32;
                    }
                    if (is_same && seen_article_w[grid_w_hint[i][j]]) { // 正しく埋めてる & 新聞記事を読んだ
                        one_word.push_back(w_correct_word);
                    } else if (is_same && !seen_article_w[grid_w_hint[i][j]]) { // 正しく埋めてる & 新聞記事を読んでいない
                        two_word.push_back(w_correct_word);
                    } else if (!is_same && seen_article_w[grid_w_hint[i][j]]) { // 正しく埋めてない & 新聞記事を読んだ
                        three_word.push_back(w_correct_word);
                    } else if (!is_same && !seen_article_w[grid_w_hint[i][j]]) { // 正しく埋めてない & 新聞記事を読んでいない
                        four_word.push_back(w_correct_word);
                    }
                }
            }
        }
        
//        Print << grid_h_hint;
//        Print << grid_w_hint;
//        
//        Print << one_word;
//        Print << two_word;
//        Print << three_word;
//        Print << four_word;
        
        if (is_draw_log == false) {
        }

        const int32 correct_color_R = 64; // 正しく埋めている文字の色 R
        const int32 correct_color_G = 64; // 正しく埋めている文字の色 G
        const int32 correct_color_B = 64; // 正しく埋めている文字の色 B
        const int32 wrong_color_R = 255; // 正しく埋めていない文字の色 R
        const int32 wrong_color_G = 0; // 正しく埋めていない文字の色 G
        const int32 wrong_color_B = 0; // 正しく埋めていない文字の色 B
        int32 result_color_R, result_color_G, result_color_B; // 最終的に出力する色
        
        int32 correct_num = 0; // 正しく埋めた単語数
        int32 wrong_num = 0; // 間違って埋めた単語数
        
        // 正解の盤面を表示する
        for (size_t i = 1; i < H - 1; i++) {
            for (size_t j = 1; j < W - 1; j++) {
                if (state[i][j] == 0) {
                    continue;
                }
                string katakana_utf8 = int_to_katakana({state[i][j]});
                String katakana_utf32 = Unicode::FromUTF8(katakana_utf8);
                char32_t katakana_char = katakana_utf32[0];
                if ( katakana_char == grid_input_word[i][j] ) { // 正しく埋めてていた場合
                    result_color_R = correct_color_R;
                    result_color_G = correct_color_G;
                    result_color_B = correct_color_B;
                    correct_num += 1;
                } else { // 誤って埋めていた場合
                    result_color_R = wrong_color_R;
                    result_color_G = wrong_color_G;
                    result_color_B = wrong_color_B;
                    wrong_num += 1;
                }
                
//                Print << start_h << U"  " << cell_size << U"  " << span_h << U"   " << (cell_size - 15);
                if (cell_size <= 25) {
                    fh1( katakana_utf32 ).draw(start_w + cell_size * (j - 1) + span_w + (cell_size - fh1.fontSize()) / 2, start_h + cell_size * (i - 1) + span_h + (cell_size - fh1.height()) / 2, Color(result_color_R, result_color_G, result_color_B));
                } else if (cell_size <= 35) {
                    fh2( katakana_utf32 ).draw(start_w + cell_size * (j - 1) + span_w + (cell_size - fh2.fontSize()) / 2, start_h + cell_size * (i - 1) + span_h + (cell_size - fh2.height()) / 2, Color(result_color_R, result_color_G, result_color_B));
                } else if (cell_size <= 45) {
                    fh3( katakana_utf32 ).draw(start_w + cell_size * (j - 1) + span_w + (cell_size - fh3.fontSize()) / 2, start_h + cell_size * (i - 1) + span_h + (cell_size - fh3.height()) / 2, Color(result_color_R, result_color_G, result_color_B));
                } else if (cell_size <= 55) {
                    fh4( katakana_utf32 ).draw(start_w + cell_size * (j - 1) + span_w + (cell_size - fh4.fontSize()) / 2, start_h + cell_size * (i - 1) + span_h + (cell_size - fh4.height()) / 2, Color(result_color_R, result_color_G, result_color_B));
                } else if (cell_size <= 65) {
                    fh5( katakana_utf32 ).draw(start_w + cell_size * (j - 1) + span_w + (cell_size - fh5.fontSize()) / 2, start_h + cell_size * (i - 1) + span_h + (cell_size - fh5.height()) / 2, Color(result_color_R, result_color_G, result_color_B));
                } else if (cell_size <= 75) {
                    fh6( katakana_utf32 ).draw(start_w + cell_size * (j - 1) + span_w + (cell_size - fh6.fontSize()) / 2, start_h + cell_size * (i - 1) + span_h + (cell_size - fh6.height()) / 2, Color(result_color_R, result_color_G, result_color_B));
                } else {
                    fh7( katakana_utf32 ).draw(start_w + cell_size * (j - 1) + span_w + (cell_size - fh7.fontSize()) / 2, start_h + cell_size * (i - 1) + span_h + (cell_size - fh7.height()) / 2, Color(result_color_R, result_color_G, result_color_B));
                }
            }
        }

        // スタート画面への遷移
        if (SimpleGUI::Button( U"ゲームに戻る", Vec2{ 250, 40 } )) {
            scene = 3;
            is_draw_log = false;
        }
        if (SimpleGUI::Button( U"スタートに戻る", Vec2{ 40, 40 } )) {
            scene = 1;
            is_draw_log = false;
        }
        
        
        Rect{ 1030, 20, 400, 750 }.draw( Color( 255, 255, 255 ) );
        fh3( U"統計" ).draw( 1195, 50, Color(255, 0, 255) );
        fh3( U"マス目の数：", correct_num + wrong_num ).draw( 1040, 120, Color(0, 0, 0) );
        fh3( U"正答数：", correct_num ).draw( 1040, 190, Color(0, 0, 0) );
        double percentage = static_cast<double>(correct_num) / (correct_num + wrong_num) * 100;
        percentage = std::round(percentage * 10) / 10.0;
        fh3( U"正答率：", percentage, U" %" ).draw( 1040, 260, Color(0, 0, 0) );
        fh3( U"プレイ時間: " + Format(static_cast<int>((end_time - start_time).count())), U" 秒").draw( 1040, 330, Color(0, 0, 0) );
        
        if (is_draw_log == false) {
            is_draw_log = true;
            writer.writeln(U"マス目の個数: " + Format(correct_num + wrong_num) + U", 正答数: " + Format(correct_num) + U", 正答率: " + Format(percentage) + U" %");
            
            writer.writeln( U"==== 正解の盤面 ====" );
              for (size_t i = 0; i < H; i++) {
                  for (size_t j = 0; j < W; j++) {
                      
                      if (state[i][j] == 0) {
                        writer.write( U"　" );
                      } else {
                        std::string katakana = int_to_katakana({state[i][j]});
                        String S_katakana = Unicode::FromUTF8(katakana);
                        char32_t katakana_char = S_katakana[0];
                        writer.write(S_katakana);
                      }
                      if (j + 1 == W) writer.writeln();
                      else writer.write(Format( U"\t" ));
                  }
              }
            
            writer.writeln( U"==== 提出結果 ====" );
              for (size_t i = 0; i < H; i++) {
                  for (size_t j = 0; j < W; j++) {
                      if (state[i][j] == 0) {
                          writer.write( U"　" );
                      } else {
                          if (grid_input_word[i][j] == U'\0') {
                              writer.write( U"　" );
                          } else {
                              writer.write(grid_input_word[i][j]);
                          }
                      }
                      if (j + 1 == W) writer.writeln();
                      else writer.write(Format( U"\t" ));
                  }
              }

            writer.writeln( U"↓単語の正誤結果↓" );
            writer.writeln( one_word );
            writer.writeln( two_word );
            writer.writeln( three_word );
            writer.writeln( four_word );
        }
       
    }
    
    // 出来上がった盤面確認のデバッグ用
    void debug_grid(Font fontJP) {
        int32 base_cell;
        // H, W の min を取る
        if (width * 0.7 / W < height * 0.8 / H) {
            base_cell = width * 0.7 / W;
        } else {
            base_cell = height * 0.8 / H;
        }
        
        // 周囲のマスは壁なので考慮する
        for (size_t i = 1; i < H - 1; i++ ) {
            for (size_t j = 1; j < W - 1; j++) {
                // 文字が存在する場合には描画する
                if (state[i][j] != 0) {
                    string katakana_utf8 = int_to_katakana({state[i][j]});
                    String katakana_utf32 = Unicode::FromUTF8(katakana_utf8);
                    fontJP( katakana_utf32 ).draw(width * 0.15 + base_cell * (j - 1), height * 0.1 + base_cell * (i - 1), ColorF{ 0.0 });
                }
            }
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
*/

// operator関数も generator.cpp に移動しました
/*
bool operator<(const State& a, const State& b) {
  return a.get_evaluated_score() < b.get_evaluated_score();
}
bool operator>(const State& a, const State& b) {
  return a.get_evaluated_score() > b.get_evaluated_score();
}
*/
//bool operator<(const State::Action &a, const State::Action &b) {
//  return a.eval < b.eval;
//}
//bool operator>(const State::Action &a, const State::Action &b) {
//  return a.eval > b.eval;
//}

// ビームサーチ
//State beamsearch(const std::vector<std::string> words,
//                 const int beam_width,
//                 const int beam_depth,
//                 const int) {
//  int n = words.size();
//
//  using PQ = std::priority_queue<State, std::vector<State>, std::greater<State>>;
//  PQ pq;
//  for (int i = 0; i < n; i++) {
//    State s(words, i);
//    pq.push(s);
//  }
//
//  State ret(words);
//  for (int i = 0; i < beam_depth; i++) {
//    // std::cout << "beamsearch, i = " << i << std::endl;
//    // ret.print();
//    PQ npq;
//    for (int j = 0; !pq.empty() && j < beam_width; j++) {
//      State now = pq.top();
//      pq.pop();
//      std::vector<State> res = now.best_x_State(5);
//      for (const State& s : res) {
//        npq.push(s);
//        if (ret < s) {
//          ret = s;
//        }
//      }
//    }
//    swap(pq, npq);
//  }
//  return ret;
//}

// スタート画面
void title() {
    if (SimpleGUI::Button(U"始める", Vec2{ width / 2, height / 2 })) {
        scene = 2;
    }
}

// ジャンルに基づいたテキストファイルを読み込む
void read_genre_file(string category_genre) {
    file_name = "genre/" + category_genre + ".txt";

    // ファイルの読み込み
    std::ifstream fin(file_name);
    int n = 0;                            // 使用する単語数
    std::vector<std::string> s1, s2, s3, s4, s5;  // 漢字, カタカナ, 年ごとの出現頻度数, 見出し, 文章
    hint_sentence.clear(); // ヒントの[単語, 文章]のハッシュテーブルを初期化する
    while (true) {
        std::string c1 = "", c2 = "", c3 = "", c4 = "", c5 = "";
        fin >> c1 >> c2 >> c3 >> c4 >> c5;
        if (c1 == "" || c2 == "" || c3 == "" || c4 == "" || c5 == "") break;
        s1.push_back(c1);
        s2.push_back(c2);
        s3.push_back(c3);
        s4.push_back(c4);
        s5.push_back(c5);
        String c2_utf32 = Unicode::FromUTF8(c2);
        String c3_utf32 = Unicode::FromUTF8(c3);
        String c4_utf32 = Unicode::FromUTF8(c4);
        String c5_utf32 = Unicode::FromUTF8(c5);
        hint_sentence[c2_utf32] = c3_utf32;
        header_sentence[c2_utf32] = c4_utf32;
        sentence_sentence[c2_utf32] = c5_utf32;
        n++;
    }
    // 単語をカタカナ -> int にキャストして使えるようにする
    words.clear();
    for (int i = 0; i < n; i++) {
        std::vector<int> int_s2 = katakana_to_int(s2[i]);
        std::string s;
        for (auto i : int_s2) s += char(i);
        words.push_back(s);
    }
}


// ジャンル選択画面
void choice_genre(Font fontJP) {
    // スタート画面へ戻る
    if (SimpleGUI::Button(U"戻る", Vec2{ 40, 40 })) {
        scene = 1;
    }
    
//    Print << U"カテゴリ：" << category1 << U" " << category2 << U" " << category3;
    
    fontJP( U"好きなカテゴリを選んでください" ).draw(width / 2 - 150, 60, ColorF{ 1.0 });
    
    if (SimpleGUI::RadioButtons( category1, { U"函館", U"札幌" }, Vec2{ 370, 150 })) {
        category2 = -1;
        category3 = -1;
    };
    if (SimpleGUI::RadioButtons( category2, { U"社会", U"総合", U"経済", U"本" }, Vec2{ 670, 150 })) {
        category3 = -1;
        category1 = -1;
    };
    if (SimpleGUI::RadioButtons( category3, { U"2011", U"2012", U"2013", U"2014", U"2015", U"2016", U"2017", U"2018", U"2019", U"2020" }, Vec2{ 970, 150 })) {
        category1 = -1;
        category2 = -1;
    };
    
    if (SimpleGUI::Button(U"クロスワードパズルへ", Vec2{ 600, 600 })) {
        scene = 3;
        // ジャンル別のテキストファイルを読み込みクロスワードパズルを自動生成できる準備をする
        if (category1 == 0) category_s_utf8 = "函館";
        if (category1 == 1) category_s_utf8 = "札幌";
        if (category2 == 0) category_s_utf8 = "社会";
        if (category2 == 1) category_s_utf8 = "総合";
        if (category2 == 2) category_s_utf8 = "経済";
        if (category2 == 3) category_s_utf8 = "本";
        if (category3 == 0) category_s_utf8 = "2011";
        if (category3 == 1) category_s_utf8 = "2012";
        if (category3 == 2) category_s_utf8 = "2013";
        if (category3 == 3) category_s_utf8 = "2014";
        if (category3 == 4) category_s_utf8 = "2015";
        if (category3 == 5) category_s_utf8 = "2016";
        if (category3 == 6) category_s_utf8 = "2017";
        if (category3 == 7) category_s_utf8 = "2018";
        if (category3 == 8) category_s_utf8 = "2019";
        if (category3 == 9) category_s_utf8 = "2020";
        
        String S_category_s_utf8 = Unicode::FromUTF8(category_s_utf8);
        writer.writeln( U"選択したジャンル: " + S_category_s_utf8 );
        
        read_genre_file(category_s_utf8);
    }
}


void Main() {

    // 画面サイズの変更
    Window::Resize(width, height);
    
    Window::SetTitle( U"新聞記事の特徴語を用いたクロスワードパズル" );
    
    if (not writer) {
        throw Error{ U"Failed to open *.txt" };
    }
    
    writer.writeln( U"---------------------------------------------------------" );
    
    // フォント一覧
    const Font fontJP{ 20, Typeface::CJK_Regular_JP };
    const Font font_input{ 50, Typeface::CJK_Regular_JP };
    const Font font_alert{ 30, Typeface::Medium };
    const Font fontEmoji{ 30, Typeface::ColorEmoji };
    const Font font_hint_1{ 15, Typeface::Bold };
    const Font font_hint_2{ 25, Typeface::Bold };
    const Font font_hint_3{ 35, Typeface::Bold };
    const Font font_hint_4{ 45, Typeface::Bold };
    const Font font_hint_5{ 55, Typeface::Bold };
    const Font font_hint_6{ 65, Typeface::Bold };
    const Font font_hint_7{ 75, Typeface::Bold };
    const Font header_font{ 19, Typeface::Regular };
    const Font sentence_font{ 13, Typeface::Light };
    font_alert.addFallback(fontEmoji);

    genre = "2020";
    file_name = "genre/" + genre + ".txt";

    // ファイルの読み込み
    std::ifstream fin(file_name);
    int n = 0;                            // 使用する単語数
    std::vector<std::string> s1, s2, s3, s4, s5;  // 漢字, カタカナ, 年ごとの出現頻度数, 見出し, 本文
    hint_sentence.clear(); // ヒントの[単語, 文章]のハッシュテーブルを初期化する
    while (true) {
      std::string c1 = "", c2 = "", c3 = "", c4 = "", c5 = "";
      fin >> c1 >> c2 >> c3 >> c4 >> c5;
      if (c1 == "" || c2 == "" || c3 == "" || c4 == "" || c5 == "") break;
      s1.push_back(c1);
      s2.push_back(c2);
      s3.push_back(c3);
      s4.push_back(c4);
      s5.push_back(c5);
      String c2_utf32 = Unicode::FromUTF8(c2);
      String c3_utf32 = Unicode::FromUTF8(c3);
      String c4_utf32 = Unicode::FromUTF8(c4);
      String c5_utf32 = Unicode::FromUTF8(c5);
      hint_sentence[c2_utf32] = c3_utf32;
      header_sentence[c2_utf32] = c4_utf32;
      sentence_sentence[c2_utf32] = c5_utf32;
      n++;
    }

    // 単語をカタカナ -> int にキャストして使えるようにする

    for (int i = 0; i < n; i++) {
      std::vector<int> int_s2 = katakana_to_int(s2[i]);
      std::string s;
      for (auto i : int_s2) s += char(i);
      words.push_back(s);
    }
    
    State state(words);

    while (System::Update()) {
        
        ClearPrint();
        
        if (scene == 1) {
            title();
        }
        
        if (scene == 2) {
            choice_genre(fontJP);
        }

        if (scene == 3) {
            // ジャンル選択画面へ戻る
            if (SimpleGUI::Button( U"戻る", Vec2{ 40, 55 })) {
                scene = 2;
            }
            // ヒント画面へ遷移する
            
            // ボタンが押された時の処理
            if (SimpleGUI::Button( U"⚠️generate", Vec2{ width - 365, height - 75 })) {
                is_generate = false;
                is_initialize_start = true;
                // 貪欲法による自動生成
                while (true) {
                    // state.print_use_word();
                    if (is_generate) break;
                    state = State(words);
                    state.greedy();
                    state.print_katakana();
                }
                start_time = DateTime::Now(); // ゲーム開始時刻を記録
                // 配列の中身を、全て false （新聞記事の未読）に設定
                seen_article_h.assign(100, false);
                seen_article_w.assign(100, false);
            }
            
            if (SimpleGUI::Button( U"提出する", Vec2{ width - 185, height - 75 })) {
                end_time = DateTime::Now(); // ゲーム提出時の時刻
                writer.writeln( U"プレイ時間: " + Format(end_time - start_time) );
                writer.writeln( U"新聞記事を読んだ時間: " + Format(sum_article_time) + U"s" );
                scene = 5;
            }
            
            state.draw_grid(font_hint_1, font_hint_2, font_hint_3, font_hint_4, font_hint_5, font_hint_6, font_hint_7);
        }
        
        if (scene == 4) {
            state.draw_hint(font_hint_1, font_hint_2, font_hint_3, font_hint_4, font_hint_5, font_hint_6, font_hint_7);
        }
        
        if (scene == 5) {
            state.draw_result(font_hint_1, font_hint_2, font_hint_3, font_hint_4, font_hint_5, font_hint_6, font_hint_7);
        }
        
    }
}
