#![allow(dead_code, unused_imports)]

use std::{path::PathBuf, str::FromStr};
use std::ops::Range;
// use crossword_generator::{Word, Position, generate_clue, RIGHT, DOWN};
use pdf_text_extractor::{extract_from_url, extract_from_pdf};
use crossword_generator::en_beamsearch;
use common_models::token::{Token, ContextPosition};

fn main() {
    let words = vec![
        Token {
            word: "feed".to_string(),
            katakana: "feed".to_string(),
            importance: 1.0,
            positions: vec![ContextPosition{ text_index: 1, char_range: (0..1), byte_range: (0..1) }],
        },
        Token {
            word: "outer".to_string(),
            katakana: "outer".to_string(),
            importance: 1.0,
            positions: vec![ContextPosition{ text_index: 1, char_range: (0..1), byte_range: (0..1) }],
        },
        Token {
            word: "practical".to_string(),
            katakana: "practical".to_string(),
            importance: 1.0,
            positions: vec![ContextPosition{ text_index: 1, char_range: (0..1), byte_range: (0..1) }],
        },
        Token {
            word: "harm".to_string(),
            katakana: "harm".to_string(),
            importance: 1.0,
            positions: vec![ContextPosition{ text_index: 1, char_range: (0..1), byte_range: (0..1) }],
        },
        Token {
            word: "patent".to_string(),
            katakana: "patent".to_string(),
            importance: 1.0,
            positions: vec![ContextPosition{ text_index: 1, char_range: (0..1), byte_range: (0..1) }],
        },
        Token {
            word: "sentiment".to_string(),
            katakana: "sentiment".to_string(),
            importance: 1.0,
            positions: vec![ContextPosition{ text_index: 1, char_range: (0..1), byte_range: (0..1) }],
        },
        Token {
            word: "therapist".to_string(),
            katakana: "therapist".to_string(),
            importance: 1.0,
            positions: vec![ContextPosition{ text_index: 1, char_range: (0..1), byte_range: (0..1) }],
        },
        Token {
            word: "engine".to_string(),
            katakana: "engine".to_string(),
            importance: 1.0,
            positions: vec![ContextPosition{ text_index: 1, char_range: (0..1), byte_range: (0..1) }],
        },
        Token {
            word: "abortion".to_string(),
            katakana: "abortion".to_string(),
            importance: 1.0,
            positions: vec![ContextPosition{ text_index: 1, char_range: (0..1), byte_range: (0..1) }],
        },
        Token {
            word: "rush".to_string(),
            katakana: "rush".to_string(),
            importance: 1.0,
            positions: vec![ContextPosition{ text_index: 1, char_range: (0..1), byte_range: (0..1) }],
        },
    ];

    let en_state = en_beamsearch(words, 15, 10);

    en_state.print_board();
}

// #[tokio::main]
// async fn main() {
//     // match extract_from_url("https://www.city.hakodate.hokkaido.jp/gov/").await {
//     //     Ok(text) => {
//     //         println!{"{}", text};
//     //     },
//     //     Err(_) => {}
//     // }
//     let path = PathBuf::from_str("./assets/main.pdf").unwrap();
//     match extract_from_pdf(&path) {
//         Ok(text) => {
//             println!{"{}", text};
//         },
//         Err(e) => {
//             println!{"{}", e};
//         },
//     }
// }

// #[tokio::main]
// async fn main() {
//     // ハードコードされたテストデータ
//     let test_cases = vec![
//         // // 函館市のWikipediaから引っ張ってきたデータ
//         // (
//         //     Word {
//         //         start_position: Position { x: 0, y: 0 },
//         //         reading: "チョウカン".to_string(),
//         //         direction: RIGHT,
//         //     },
//         //     "長官",
//         //     "館も「函館」と改称された。一説には北海道開拓使の長官に着任した東久世通禧が漢字に造詣が深く「箱」の字を気に入"
//         // ),
//         // (
//         //     Word {
//         //         start_position: Position { x: 0, y: 0 },
//         //         reading: "ゲンショウ".to_string(),
//         //         direction: DOWN,
//         //     },
//         //     "減少",
//         //     "隣接する亀田市を編入合併した。1980年には函館市過去最多の34万5165人を記録した。しかし出生数の減少や、転出者などの増加により1980年から人口減少が始まった。更に北洋漁業の衰退や青函連絡船などの廃止により人口減少は更に加"
//         // ),
//         // (
//         //     Word {
//         //         start_position: Position { x: 0, y: 0 },
//         //         reading: "カメ".to_string(),
//         //         direction: RIGHT,
//         //     },
//         //     "亀",
//         //     "ー空中写真）（現・地図・空中写真閲覧サービス）の空中写真を基に作成。市街地は陸繋島となった函館山から函館平野や亀田半島の函館段丘[24]に繋がる陸繋砂州（トンボロ）上（函館市史通説編1,1980年）[25]だけではなく、市域の北東の袴腰岳を水源とする亀田川の扇状"
//         // ),
//         // // 深さ優先探索のWikipediaから引っ張ってきたデータ
//         // (
//         //     Word {
//         //         start_position: Position { x: 0, y: 0 },
//         //         reading: "クウカン".to_string(),
//         //         direction: RIGHT,
//         //     },
//         //     "空間",
//         //     "ックして、最も近くの探索の終わっていないノードまで戻る。非再帰的な実装では、新しく見つかったノードはスタックに貯める。深さ優先探索の空間計算量は幅優先探索の空間計算量より最悪のケースでは同じだが一般的なケースではずっと小さい。また、探索の"
//         // ),
//         // (
//         //     Word {
//         //         start_position: Position { x: 0, y: 0 },
//         //         reading: "スタック".to_string(),
//         //         direction: RIGHT,
//         //     },
//         //     "スタック",
//         //     "着くまで、深く伸びていく探索である。その後はバックトラックして、最も近くの探索の終わっていないノードまで戻る。非再帰的な実装では、新しく見つかったノードはスタックに貯める。深さ優先探索の空間計算量は幅優先探索の空間計算量より最悪のケースでは同じだが一般的なケースではずっと小さい。また、"
//         // ),
//         (
//             Word {
//                 start_position: Position { x: 0, y: 0 },
//                 reading: "ハコダテ".to_string(),
//                 direction: RIGHT,
//             },
//             "函館",
//             "、札幌市・旭川市に次ぐ北海道第3位の人口（約24万人[1]）を有する中核市である[2]。北海道南端の渡島半島南東部で天然の良港である函館港によって北海道と本州を結ぶ交通結節点、及び道南地域の中心都市として発展してきた港湾都市である[3]。函館港（箱館港）は幕末に"
//         )
//     ];

//     for (i, (word, word_surface, context)) in test_cases.iter().enumerate() {
//         match generate_clue(&word.reading, word_surface, context).await {
//             Ok(clue_text) => {
//                 println!("生成されたヒント: {}\n", clue_text);
//             }
//             Err(e) => {
//                 println!("エラー: {}\n", e);
//             }
//         }
//         println!("{}\n", "=".repeat(50));
//     }
// }