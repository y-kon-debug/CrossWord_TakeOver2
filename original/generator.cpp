#include "generator.h"
#include <algorithm>
#include <queue>
#include <fstream>
#include <string_view>
#include <ranges>

using namespace std;

static std::string KANA_MAP = "アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワヲンヴガギグゲゴザジズゼゾダヂヅデドバビブベボパピプペポッャュョーァィゥェォ";

// 疑似乱数ではない乱数
int64_t rand_int(int64_t l, int64_t r) {  // [l, r]
    static std::random_device rd;
    static std::mt19937 gen(rd());
    std::uniform_int_distribution<> dis(l, r);
    return dis(gen);
}

std::string random_katakana_word(int len_l, int len_r, int char_l, int char_r) {
    std::string ret = "";
    int len = rand_int(len_l, len_r - 1);
    for (int i = 0; i < len; i++) {
        ret += (char)(rand_int(char_l, char_r - 1));
    }
    return ret;
}

template <class X, class L, class R>
bool is_range(X x, L l, R r) {
    return l <= x && x < r;
}

template <class X, class Y, class XL, class YL, class XR, class YR>
bool is_range(X x, Y y, XL xl, YL yl, XR xr, YR yr) {
    return is_range(x, xl, xr) && is_range(y, yl, yr);
}

// カタカナ -> int に
std::vector<int> katakana_to_int(std::string katakana_word) {
    std::map<std::string, int> katakanaMap;
    for (int i = 0; i < KANA_MAP.size(); i += 3) {
        std::string tmp = "";
        for (int j = 0; j < 3; j++) {
            tmp += KANA_MAP[i + j];
        }
        katakanaMap[tmp] = i / 3 + 1;
    }

    std::vector<int> kana_int;
    for (int i = 0; i < katakana_word.size() / 3; i ++) {
        std::string tmp = "";
        for (int j = 0; j < 3; j++) {
            tmp += katakana_word[i * 3 + j];
        }
        kana_int.push_back(katakanaMap[tmp]);
    }

    return kana_int;
}

// int -> カタカナに
std::string int_to_katakana(const std::vector<int> &katakana_int) {
    // for(auto x : katakana_int) std::cout << x << " ";
    // std::cout << std::endl;
    std::string katakana_word = "";
    for (int i = 0; i < katakana_int.size(); i++) {
        // std::cout << katakana_int[i] << std::endl;
        std::string tmp = KANA_MAP.substr((katakana_int[i] - 1) * 3, 3);
        katakana_word += tmp;
    }

    return katakana_word;
}

// Stateクラスの実装

// state[xi][yi], state[xj][yj] が out_of_range にならないように盤面を広げる
// xi <= xj, yi <= yj
// xi < 0 なら xi = 0 となるように上を広げる
// yi も同様
void State::expand_state(int xi, int yi, int xj, int yj) {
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

void State::put_word(const size_t word_index, int x, int y, Dir dir) {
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

void State::put_word(const Action& act) {
    put_word(act.word_index, act.x, act.y, act.dir);
}

// 単語数1の初期盤面を作成
void State::init_state(int init_word_index) {
    size_t idx = init_word_index;
    if (idx == -1) idx = rand_int(0, word_num - 1);

    size_t word_len = words[idx].size();
    // std::cout << "[init] word_len: " << word_len << std::endl;
    is_used_words[idx] = true;
    expand_state(0, 0, 0, word_len + 1);

    put_word(idx, 0, 0, RIGHT);
}

// error -> true
bool State::detecting_overlap_error(char c, size_t x, size_t y, Dir dir) {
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
uint8_t State::get_overlap_count(const std::string& word, int x, int y, Dir dir) {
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

int State::count_expand_tile(const Action& a) {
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

Score_t State::evaluate_action(const Action& a) {
    Score_t ret = 0;
    int oc = a.overlap_count;
    int oc2 = oc * oc;
    ret += a.overlap_weight * oc2;
    // ret += a.char_weight * words[a.word_index].size();
    ret += a.expand_state_weight * count_expand_tile(a);
    return ret;
}

State::Action State::make_action(int x, int y, Dir dir, size_t word_index) {
    Action ret = {0, x, y, dir, word_index};
    ret.overlap_count = get_overlap_count(words[word_index], x, y, dir);
    ret.eval = evaluate_action(ret);
    return ret;
}

// O(HW \sum{words[i].size()}) になりそう
std::vector<State::Action> State::get_actions() {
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

void State::greedy_action(std::vector<Action>& actions) {
    static const int INF = 1 << 30;
    Action best = {-INF, 0, 0, 0, 0, 0};
    for (Action& act : actions) {
        if (best < act) best = act;
    }
    if (best.overlap_count > 0) {
        put_word(best);
    }
}

Score_t State::evaluate() {
    Score_t eval = 0;

    static const int overlap_weight = 1000;
    static const int expand_state_weight = 1;
    // static const int char_weight = 3;
    int cnt1 = 0, cnt2 = 0;
    int white = 0;
    for (int i = 0; i < H; i++) {
        for (int j = 0; j < W; j++) {
            int tmp = right[i][j] + down[i][j];
            if (tmp == 2) cnt2++;
            // if (tmp == 1) cnt1++;
            if (tmp > 0) white++;
        }
    }
    eval += cnt2 * overlap_weight;
    // eval += cnt1 * char_weight;
    // eval -= H * W * expand_state_weight;
    eval = eval + (double)eval * (white / (double)(H * W));
    // eval *= 1000;

    // std::vector<Score_t> best(word_num);
    // for (Action& act : get_actions()) {
    //     best[act.word_index] = std::max(best[act.word_index], act.eval);
    // }
    // for (Score_t& x : best) eval += x;
    evaluated_score = eval;
    return eval;
}

State::State(const std::vector<std::string>& _words, int init_word_index)
    : word_num(_words.size()), words(_words), is_used_words(word_num) {
    init_state(init_word_index);
}

// コピーコンストラクタ
State::State(const State& other)
    : H(other.H), W(other.W), state(other.state), right(other.right), down(other.down),
      word_num(other.word_num), words(other.words), is_used_words(other.is_used_words),
      evaluated_score(other.evaluated_score) {
}

// int による出力
void State::print(std::ostream& os) {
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
void State::print_katakana(std::ostream& os) {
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
void State::print_use_word(std::ostream& os) {
    std::cout << "単語数：" << word_num << std::endl;
    for (size_t i = 0; i < word_num; i++) {
        for (auto word : words[i]) std::cout << int_to_katakana({word});
        std::cout << "\n";
    }
}

// O(HW \sum{words[i].size()}) になりそう
void State::greedy_action() {
    Action best = {-(1 << 30), 0, 0, 0, 0, 0};
    std::vector<Action> actions = get_actions();
    for (Action& act : actions) {
        if (best < act) best = act;
    }
    if (best.overlap_count > 0) {
        put_word(best);
    }
}

void State::greedy(int loop_num) {
    if (loop_num == -1) loop_num = word_num - 1;

    for (int i = 0; i < loop_num; i++) {
        std::vector<Action> actions = get_actions();
        greedy_action(actions);
    }
}

// 評価値上位x個の次状態を生成
std::vector<State> State::best_x_State(int x) {
    std::vector<State::Action> actions = get_actions();
    sort(actions.rbegin(), actions.rend());

    std::vector<State> ret;
    for (int i = 0; i < std::min<int>(actions.size(), x); i++) {
        State tmp(*this);
        tmp.put_word(actions[i]);
        ret.push_back(tmp);
    }
    return ret;
}

// ビームサーチによるクロスワード生成
State beamsearch(const std::vector<std::string>& words,
                 const int beam_width,
                 const int beam_depth) {
    int n = words.size();

    using PQ = std::priority_queue<State, std::vector<State>, std::greater<State>>;
    PQ pq;

    // 各単語を初期単語として状態を初期化
    for (int i = 0; i < n; i++) {
        State s(words, i);
        pq.push(s);
    }

    State ret(words);
    for (int depth = 0; depth < beam_depth; depth++) {
        std::cout << "ビームサーチ深度: " << depth + 1 << "/" << beam_depth << std::endl;

        PQ npq;
        for (int j = 0; !pq.empty() && j < beam_width; j++) {
            State current = pq.top();
            pq.pop();

            std::vector<State> next_states = current.best_x_State(5);
            for (const State& s : next_states) {
                npq.push(s);
                if (ret < s) {
                    ret = s;
                }
            }
        }
        pq = npq;

        // 進行状況を表示
        if (!pq.empty()) {
            State best_current = pq.top();
            std::cout << "  現在の最高評価値: " << best_current.get_evaluated_score() << std::endl;
        }
    }
    return ret;
}

// サンプル単語データ（整数表現で）
std::vector<std::string> getSampleWords() {
    std::vector<std::string> sample_words;

    // カタカナを整数値に変換した単語リスト
    // "ア"=1, "イ"=2, "ウ"=3, "エ"=4, "オ"=5
    // "カ"=6, "キ"=7, "ク"=8, "ケ"=9, "コ"=10
    // "サ"=11, "シ"=12, "ス"=13, "セ"=14, "ソ"=15
    // "タ"=16, "チ"=17, "ツ"=18, "テ"=19, "ト"=20
    // 実際の単語例（整数値として格納）
    sample_words.push_back({1, 7, 16});      // "アキタ" (秋田)
    sample_words.push_back({11, 20, 3});     // "サトウ" (砂糖)
    sample_words.push_back({6, 2, 12, 73});  // "カイシャ" (会社) ※73="ャ"
    sample_words.push_back({16, 6, 48});     // "タカギ" (高木) ※48="ギ"
    sample_words.push_back({47, 72, 7});     // "ガッキ" (楽器) ※47="ガ", 72="ッ"
    sample_words.push_back({6, 2, 16, 8});   // "カイタク" (開拓)
    sample_words.push_back({11, 8, 9, 2});   // "サクケイ" (作計)

    return sample_words;
}

// メイン関数
int main() {
    std::ifstream ifs("./sample1_unidic3-1-1.txt");
    if (!ifs) {
        std::cout << "Failed to open the file" << std::endl;
        return 0;
    }

    // std::vector<std::string> words = getSampleWords();
    std::vector<std::string> words;
    std::string data;
    while(!ifs.eof()) {
        std::getline(ifs, data);
        std::string buf = "";
        int cnt = 0;
        for (auto c : data) {
            if (c == ' ') {
                cnt++;
                continue;
            }
            if (cnt == 1) buf += c;
        }
        std::string istr = "";
        for (auto x : katakana_to_int(buf)) {
            istr += (char)x;
        }
        words.push_back(istr);
    }

    // std::cout << "単語リスト:" << std::endl;
    // for (size_t i = 0; i < words.size(); i++) {
    //     std::cout << "  " << (i + 1) << ". ";

    //     // 整数値をカタカナに変換して表示
    //     std::vector<int> int_values;
    //     for (char c : words[i]) {
    //         int_values.push_back((int)c);
    //     }
    //     std::cout << int_to_katakana(int_values);

    //     std::cout << " (";
    //     for (size_t j = 0; j < words[i].size(); j++) {
    //         if (j > 0) std::cout << ", ";
    //         std::cout << (int)words[i][j];
    //     }
    //     std::cout << ")" << std::endl;
    // }

    // Greedyの場合
    // State state(words);
    // state.greedy();

    // ビームサーチの場合
    int width = 10, depth = 15;
    State beam_result = beamsearch(words, width, depth);

    std::cout << std::string(50, '=') << std::endl;
    beam_result.print_katakana();

    std::cout << "\n最終評価値: " << beam_result.get_evaluated_score() << std::endl;
    return 0;
}