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
