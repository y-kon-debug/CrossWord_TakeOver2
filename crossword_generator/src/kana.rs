use std::collections::HashMap;

// カタカナ文字マップ
pub const KANA_MAP: &str = "アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワヲンヴガギグゲゴザジズゼゾダヂヅデドバビブベボパピプペポッャュョーァィゥェォ";

/// カタカナ文字列を整数配列に変換
///
/// # Arguments
/// * `katakana_word` - カタカナ文字列
///
/// # Returns
/// * `Vec<u8>` - 各カタカナ文字を整数値に変換した配列
pub fn katakana_to_int(katakana_word: &str) -> Vec<u8> {
    let mut katakana_map: HashMap<String, u8> = HashMap::new();
    let kana_bytes = KANA_MAP.as_bytes();

    // カタカナマップを構築（3バイト単位でUTF-8のカタカナを処理）
    for i in (0..kana_bytes.len()).step_by(3) {
        let mut tmp = String::new();
        for j in 0..3 {
            if i + j < kana_bytes.len() {
                tmp.push(kana_bytes[i + j] as char);
            }
        }
        katakana_map.insert(tmp, (i / 3 + 1) as u8);
    }

    let mut kana_int = Vec::new();
    let word_bytes = katakana_word.as_bytes();

    // 入力文字列を3バイト単位で処理
    for i in (0..word_bytes.len()).step_by(3) {
        let mut tmp = String::new();
        for j in 0..3 {
            if i + j < word_bytes.len() {
                tmp.push(word_bytes[i + j] as char);
            }
        }
        if let Some(&val) = katakana_map.get(&tmp) {
            kana_int.push(val);
        }
    }

    kana_int
}

/// 整数配列をカタカナ文字列に変換
///
/// # Arguments
/// * `katakana_int` - 整数配列
///
/// # Returns
/// * `String` - カタカナ文字列
pub fn int_to_katakana(katakana_int: &[u8]) -> String {
    let mut katakana_word: Vec<u8> = Vec::new();
    let kana_bytes = KANA_MAP.as_bytes();

    for &i in katakana_int {
        if i > 0 {
            let start = ((i - 1) * 3) as usize;
            if start + 2 < kana_bytes.len() {
                for j in 0..3 {
                    katakana_word.push(kana_bytes[start + j]);
                }
            }
        }
    }

    String::from_utf8(katakana_word).unwrap()
}
