//! 出題語リストから盤面の候補語を作る。
//!
//! コースの単元には、理解度を測る語としてあらかじめ選んで固定した出題語リストがある
//! （webcrossword/src/courses/terms/）。リストがあるときは、資料の語の出現頻度（TF-IDF）ではなく
//! リストの語を盤面の候補にする。資料本文は、ヒントの文脈（語の周りの文章）を探すのに使う。

use common_models::token::{ContextPosition, Token};
use crossword_generator::katakana_to_int;
use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::{HashMap, HashSet};

use crate::models::request::TermEntry;
use crate::services::mastery::{concept_id_for, MasteryState};

/// リストの語がこれより少なくしか資料で見つからないときは、リストをあきらめて
/// 従来どおり資料の語から選ぶ（盤面が組めなくならないように）。
pub const MIN_TERM_LIST_WORDS: usize = 8;

/// easy で「基本」の語だけにしたとき、これより少なければ「発展」の語も混ぜる。
const EASY_MIN_BASIC_WORDS: usize = 10;

/// easy で候補にする読みの最大文字数。前から順に試し、語が足りる最初の上限を使う。
/// （「6文字以下」まで絞ると、多くの単元で語が数語しか残らず盤面が組めない）
const EASY_MAX_READING_LENS: [usize; 2] = [7, 8];
/// 長い語を外した結果がこれより少なければ、次の（ゆるい）上限を試す。どれも足りなければ外さない。
const EASY_MIN_WORDS: usize = 9;

/// 盤面に入る読みの最大文字数。これより長い語はリストにあっても候補にしない。
const MAX_READING_LEN: usize = crossword_generator::State::MAX_WORD_LEN;

/// 作り直すたびに違う盤面になるよう、毎回リストの一部をランダムに選んで候補にする。
/// 盤面に入るのは7〜9語ほどなので、候補をこれくらい残せば盤面の詰まり具合は落ちない。
const SUBSET_RATIO: f64 = 0.7;
const SUBSET_MIN_WORDS: usize = 9;
/// 難易度で優先する区分の語（normal・easy は基本、hard は発展）が、候補に選ばれやすい度合い。
const PREFERRED_PICK_WEIGHT: f64 = 3.0;

/// 重要度（盤面づくりで、どの語を優先して置くか）。TF-IDF のときの偏差値と同じくらいの大きさにする。
const PREFERRED_IMPORTANCE: f64 = 60.0;
const OTHER_IMPORTANCE: f64 = 50.0;
/// リストの上の方（単元の中心に近い語）ほど少し優先する幅。
const RANK_BONUS: f64 = 5.0;

/// 資料の中で語が最初に出てくる位置（テキスト番号・文字範囲・バイト範囲）を探す。
/// 表記どおりに無ければ、英字の大文字小文字を区別せずに探す（「Turingテスト」と「turingテスト」など）。
fn find_in_texts(term: &str, texts: &[String]) -> Option<ContextPosition> {
    let lowered_term = term.to_ascii_lowercase();
    for (text_index, text) in texts.iter().enumerate() {
        let found = text
            .find(term)
            // to_ascii_lowercase は英字だけを変えるので、バイト位置は元の文字列と同じまま使える
            .or_else(|| text.to_ascii_lowercase().find(&lowered_term));
        if let Some(byte_start) = found {
            let byte_end = byte_start + term.len();
            let char_start = text[..byte_start].chars().count();
            let char_end = char_start + term.chars().count();
            return Some(ContextPosition {
                text_index,
                char_range: char_start..char_end,
                byte_range: byte_start..byte_end,
            });
        }
    }
    None
}

/// 難易度に応じて、優先する語の区分を決める。
/// easy: 基本の語だけ（少なすぎるときは発展も混ぜる）／normal: 基本を優先／hard: 発展を優先。
fn preferred_level(difficulty: &str) -> &'static str {
    if difficulty == "hard" { "advanced" } else { "basic" }
}

/// 学習者のその語の到達度（適応出題で使う）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LearnerZone {
    /// まだ出題されていない
    Unseen,
    Unknown,
    Boundary,
    Known,
}

impl LearnerZone {
    pub fn of(entry: &TermEntry) -> Self {
        if entry.attempts == 0 {
            return LearnerZone::Unseen;
        }
        match entry.zone.as_deref() {
            Some("known") => LearnerZone::Known,
            Some("boundary") => LearnerZone::Boundary,
            Some("unknown") => LearnerZone::Unknown,
            _ => LearnerZone::Unseen,
        }
    }

    /// 記録（CSV）に書く表記。
    pub fn label(self) -> &'static str {
        match self {
            LearnerZone::Unseen => "未出題",
            LearnerZone::Unknown => "未知",
            LearnerZone::Boundary => "境界",
            LearnerZone::Known => "既知",
        }
    }

    /// 盤面に置く優先度（重要度）への上乗せ。解いたが身についていない語（要復習）だけに付ける。
    /// 盤面づくりの点数（語1つ 200・交差1つ 1000）に対して十分大きくし、
    /// 交差さえ作れればほぼ必ず盤面に入るようにする（数回の出題で適応がはっきり見えるように）。
    fn review_bonus(self) -> f64 {
        match self {
            LearnerZone::Boundary => BOUNDARY_BONUS,
            LearnerZone::Unknown => UNKNOWN_BONUS,
            LearnerZone::Unseen | LearnerZone::Known => 0.0,
        }
    }

    /// 解いたが身についていない語（境界・未知）。
    fn needs_review(self) -> bool {
        matches!(self, LearnerZone::Boundary | LearnerZone::Unknown)
    }
}

/// 適応出題での、要復習の語の重要度への上乗せ（境界＝もう少しで分かる語を優先）。
const BOUNDARY_BONUS: f64 = 1500.0;
const UNKNOWN_BONUS: f64 = 1200.0;
/// 適応出題で、1枚の盤面に入れる要復習の語の数。盤面は7〜8語なので、約半分を復習、残りを新しい語にする
/// （復習だけで埋めると、同じ日に答えを見た語などが何度も続けて出て、新しい語に進めなくなるため）。
const REVIEW_PER_BOARD: usize = 4;
/// 要復習の語が多いとき、どれを選ぶかの選ばれやすさ（境界は未知の倍）。毎回同じ語にならないよう抽選する。
const BOUNDARY_PICK_WEIGHT: f64 = 2.0;
/// 適応出題で、既知の語を候補に入れる上限（復習としてときどき出す）。
const KNOWN_REVIEW_MAX: usize = 1;

/// サーバで計算した到達度を出題語リストの各語に入れる（解答回数が端末から送られた値以上のときだけ）。
/// 入れた語の数を返す。
pub fn apply_learner_states(terms: &mut [TermEntry], lecture_id: &str, states: &[MasteryState]) -> usize {
    let by_id: HashMap<&str, &MasteryState> = states.iter().map(|s| (s.concept_id.as_str(), s)).collect();
    let mut used = 0;
    for t in terms.iter_mut() {
        let Some(s) = by_id.get(concept_id_for(lecture_id, &t.reading).as_str()) else { continue };
        if s.attempt_count >= t.attempts {
            t.zone = Some(s.zone.to_string());
            t.mastery = Some(s.mastery);
            t.attempts = s.attempt_count;
            used += 1;
        }
    }
    used
}

/// 出題語リストを、盤面づくりに渡す候補語にする。
/// 使える語のうち一部をランダムに選ぶので、作り直すたびに違う盤面になる。
///
/// adaptive のときは、学習者の語ごとの到達度（TermEntry の zone・attempts）に合わせて候補を組む:
/// 1. 要復習の語（解いたが境界・未知の語。答えを見た語も含む）から REVIEW_PER_BOARD 語（盤面の約半分）を
///    抽選で選び（境界が選ばれやすい）、盤面にもほぼ必ず置く。選ばれなかった要復習の語は今回は出さない
/// 2. 既知の語は復習として KNOWN_REVIEW_MAX 語まで
/// 3. 残りはまだ出していない語で埋める（難易度に合う語ほど選ばれやすい）。足りなければ既知の語、
///    それでも足りなければ残りの要復習の語で埋める
pub fn tokens_from_term_list(terms: &[TermEntry], texts: &[String], difficulty: &str, adaptive: bool) -> Vec<Token> {
    let learner: HashMap<&str, LearnerZone> = terms.iter().map(|t| (t.term.as_str(), LearnerZone::of(t))).collect();
    let zone_of = |t: &Token| learner.get(t.word.as_str()).copied().unwrap_or(LearnerZone::Unseen);

    let tokens = usable_tokens(terms, texts, difficulty);
    let usable = tokens.len();
    let size = subset_size(usable);
    let mut rng = rand::thread_rng();
    // 難易度で優先する区分の語・難易度に合う長さの語ほど選ばれやすい順に並べる
    // （重み付きの抽選: キー = 乱数^(1/重み) の大きい順）。
    // 盤面づくりでの重要度の差は、語数・交差のボーナスに比べて小さく、それだけでは難易度の差が出にくいため。
    let mut keyed: Vec<(f64, Token)> = tokens
        .into_iter()
        .map(|t| {
            let level_weight = if t.importance >= PREFERRED_IMPORTANCE { PREFERRED_PICK_WEIGHT } else { 1.0 };
            let weight = level_weight * length_pick_weight(reading_len(&t), difficulty);
            (rng.gen::<f64>().powf(1.0 / weight), t)
        })
        .collect();
    keyed.sort_by(|a, b| b.0.total_cmp(&a.0));
    let ordered: Vec<Token> = keyed.into_iter().map(|(_, t)| t).collect();

    let mut tokens: Vec<Token> = if adaptive {
        let (mut review, mut fresh, mut known) = (Vec::new(), Vec::new(), Vec::new());
        for t in ordered {
            match zone_of(&t) {
                z if z.needs_review() => review.push(t),
                LearnerZone::Known => known.push(t),
                _ => fresh.push(t),
            }
        }
        // 要復習の語から盤面の約半分ぶんを抽選（境界が選ばれやすい。毎回同じ語ばかりにならない）
        let mut review: Vec<(f64, Token)> = review
            .into_iter()
            .map(|t| {
                let w = if zone_of(&t) == LearnerZone::Boundary { BOUNDARY_PICK_WEIGHT } else { 1.0 };
                (rng.gen::<f64>().powf(1.0 / w), t)
            })
            .collect();
        review.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut review = review.into_iter().map(|(_, t)| t);

        let mut picked: Vec<Token> = Vec::with_capacity(size);
        for mut t in review.by_ref().take(REVIEW_PER_BOARD) {
            t.importance += zone_of(&t).review_bonus();
            picked.push(t);
        }
        let mut known = known.into_iter();
        picked.extend(known.by_ref().take(KNOWN_REVIEW_MAX));
        let room = size.saturating_sub(picked.len());
        picked.extend(fresh.into_iter().take(room));
        let room = size.saturating_sub(picked.len());
        picked.extend(known.take(room));
        // 新しい語も既知の語も尽きたら、残りの要復習の語で埋める（上乗せなし）
        let room = size.saturating_sub(picked.len());
        picked.extend(review.take(room));
        picked
    } else {
        ordered.into_iter().take(size).collect()
    };
    tokens.shuffle(&mut rng);

    println!(
        "[出題語リスト] difficulty={} 出題方式={}: リスト{}語（使える語{}語）から{}語を選んで盤面の候補にします: {}",
        difficulty,
        if adaptive { "適応" } else { "固定" },
        terms.len(),
        usable,
        tokens.len(),
        tokens
            .iter()
            .map(|t| if adaptive { format!("{}({})", t.word, zone_of(t).label()) } else { t.word.clone() })
            .collect::<Vec<_>>()
            .join(", ")
    );
    tokens
}

/// 使える語 n 語のうち、1回の生成で候補にする語数。
fn subset_size(n: usize) -> usize {
    ((n as f64 * SUBSET_RATIO).ceil() as usize).max(SUBSET_MIN_WORDS).min(n)
}

/// リストのうち、この難易度で盤面の候補にできる語（重要度つき）。
/// 資料に見つからない語・盤面に入らない読みの語・読みが重複する語は除く。
fn usable_tokens(terms: &[TermEntry], texts: &[String], difficulty: &str) -> Vec<Token> {
    let total = terms.len().max(1) as f64;
    let mut seen_readings = HashSet::new();
    let mut missing: Vec<&str> = Vec::new();
    let mut tokens: Vec<(Token, bool)> = Vec::new();
    let preferred = preferred_level(difficulty);

    for (rank, entry) in terms.iter().enumerate() {
        let reading_len = katakana_to_int(&entry.reading).len();
        if reading_len < 2 || reading_len > MAX_READING_LEN || reading_len != entry.reading.chars().count() {
            println!("[出題語リスト] 読みが盤面に入らないため除外: {}({})", entry.term, entry.reading);
            continue;
        }
        if !seen_readings.insert(entry.reading.clone()) {
            continue;
        }
        let Some(position) = find_in_texts(&entry.term, texts) else {
            missing.push(&entry.term);
            continue;
        };
        let is_preferred = entry.level == preferred;
        let base = if is_preferred { PREFERRED_IMPORTANCE } else { OTHER_IMPORTANCE };
        let importance = base + RANK_BONUS * (1.0 - rank as f64 / total);
        tokens.push((
            Token {
                word: entry.term.clone(),
                katakana: entry.reading.clone(),
                importance,
                positions: vec![position],
            },
            entry.level == "basic",
        ));
    }

    if !missing.is_empty() {
        println!("[出題語リスト] 資料に見つからなかった語（{}語）: {}", missing.len(), missing.join(", "));
    }

    // easy は基本の語だけにする（語が少なすぎて盤面が組めないときは発展も残す）
    if difficulty == "easy" {
        // easy は長い語を外す（基本の語にも複合語が多く、区分だけでは短くならないため）。
        // 外すと語が足りなくなる単元では外さずに続ける（盤面が組めなくならないように）。
        let cap = EASY_MAX_READING_LENS
            .iter()
            .copied()
            .find(|&cap| tokens.iter().filter(|(t, _)| reading_len(t) <= cap).count() >= EASY_MIN_WORDS);
        match cap {
            Some(cap) => {
                tokens.retain(|(t, _)| reading_len(t) <= cap);
                println!("[出題語リスト] easy: 読み{}文字以下の語{}語に絞りました", cap, tokens.len());
            }
            None => println!("[出題語リスト] easy: 短い語が少ないため、長い語も使います"),
        }
        let basic_count = tokens.iter().filter(|(_, is_basic)| *is_basic).count();
        if basic_count >= EASY_MIN_BASIC_WORDS {
            tokens.retain(|(_, is_basic)| *is_basic);
        } else {
            println!("[出題語リスト] easy: 基本の語が{}語と少ないため、発展の語も使います", basic_count);
        }
    }

    tokens.into_iter().map(|(t, _)| t).collect()
}

fn reading_len(token: &Token) -> usize {
    token.katakana.chars().count()
}

/// 候補に選ばれやすさの、読みの長さによる倍率。
/// easy: 短い語ほど選ばれやすい／hard: 長い語ほど選ばれやすい／normal: 長さは関係ない。
fn length_pick_weight(len: usize, difficulty: &str) -> f64 {
    let len = len as f64;
    let max = MAX_READING_LEN as f64;
    match difficulty {
        // 4文字で約2.0倍、8文字で約0.4倍（10文字以下の語の中での比）
        "easy" => ((max + 1.0 - len) / 5.0).powi(2),
        // 4文字で約0.4倍、10文字で約2.8倍
        "hard" => (len / 6.0).powi(2),
        _ => 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(term: &str, reading: &str, level: &str) -> TermEntry {
        TermEntry { term: term.into(), reading: reading.into(), level: level.into(), ..Default::default() }
    }

    #[test]
    fn finds_positions_in_chars_and_bytes() {
        let texts = vec!["前置き。".to_string(), "深さ優先探索とTuringテストを学ぶ。".to_string()];
        let p = find_in_texts("深さ優先探索", &texts).unwrap();
        assert_eq!(p.text_index, 1);
        assert_eq!(p.char_range, 0..6);
        assert_eq!(&texts[1][p.byte_range.clone()], "深さ優先探索");

        // 英字の大文字小文字が違っても見つかり、範囲は元の文字列で正しい
        let p = find_in_texts("turingテスト", &texts).unwrap();
        assert_eq!(&texts[1][p.byte_range.clone()], "Turingテスト");
        assert_eq!(p.char_range, 7..16); // 「深さ優先探索と」の7文字の後ろから「Turingテスト」の9文字

        assert!(find_in_texts("幅優先探索", &texts).is_none());
    }

    #[test]
    fn skips_missing_long_and_duplicate_readings() {
        let texts = vec!["探索木と状態空間と最良優先探索と探索木。".to_string()];
        let terms = vec![
            entry("探索木", "タンサクギ", "basic"),
            entry("状態空間", "ジョウタイクウカン", "basic"),
            entry("深さ優先探索", "フカサユウセンタンサク", "basic"),     // 11文字は盤面に入らない
            entry("探索木", "タンサクギ", "advanced"),                     // 読みの重複
            entry("幅優先探索", "ハバユウセンタンサク", "basic"),          // 資料に無い
            entry("状態空間", "じょうたい", "basic"),                      // カタカナでない
        ];
        let tokens = usable_tokens(&terms, &texts, "normal");
        let mut words: Vec<&str> = tokens.iter().map(|t| t.word.as_str()).collect();
        words.sort();
        assert_eq!(words, vec!["探索木", "状態空間"]);
        assert!(tokens.iter().all(|t| t.positions.len() == 1));
    }

    #[test]
    fn difficulty_changes_which_level_is_used_or_preferred() {
        let basics: Vec<TermEntry> = (0..12)
            .map(|i| entry(&format!("基本語{}", i), &format!("キホン{}", ["ア", "イ", "ウ", "エ", "オ", "カ", "キ", "ク", "ケ", "コ", "サ", "シ"][i]), "basic"))
            .collect();
        let mut terms = basics;
        terms.push(entry("発展語", "ハッテン", "advanced"));
        let text = terms.iter().map(|t| t.term.clone()).collect::<Vec<_>>().join("、");
        let texts = vec![text];

        // easy: 基本が10語以上あれば発展は使わない
        let easy = usable_tokens(&terms, &texts, "easy");
        assert_eq!(easy.len(), 12);
        assert!(easy.iter().all(|t| t.word != "発展語"));

        // normal: 全部使い、基本の方を優先する
        let normal = usable_tokens(&terms, &texts, "normal");
        assert_eq!(normal.len(), 13);
        let imp = |ts: &[Token], w: &str| ts.iter().find(|t| t.word == w).unwrap().importance;
        assert!(imp(&normal, "基本語11") > imp(&normal, "発展語"));

        // hard: 全部使い、発展の方を優先する
        let hard = usable_tokens(&terms, &texts, "hard");
        assert_eq!(hard.len(), 13);
        assert!(imp(&hard, "発展語") > imp(&hard, "基本語0"));

        // easy でも基本が少なければ発展を混ぜる
        let few = vec![entry("基本語0", "キホンア", "basic"), entry("発展語", "ハッテン", "advanced")];
        assert_eq!(usable_tokens(&few, &texts, "easy").len(), 2);
    }

    #[test]
    fn easy_drops_long_readings_only_when_enough_remain() {
        const KANA: [&str; 12] = ["ア", "イ", "ウ", "エ", "オ", "カ", "キ", "ク", "ケ", "コ", "サ", "シ"];
        let mut terms: Vec<TermEntry> = (0..10)
            .map(|i| entry(&format!("短語{}", i), &format!("ミジカ{}", KANA[i]), "basic"))
            .collect();
        terms.push(entry("長語", "ナガイナガイコトバ", "basic")); // 9文字
        let text = terms.iter().map(|t| t.term.clone()).collect::<Vec<_>>().join("、");
        let texts = vec![text];

        // 7文字以下が10語あるので、9文字の語は外す
        let easy = usable_tokens(&terms, &texts, "easy");
        assert_eq!(easy.len(), 10);
        assert!(easy.iter().all(|t| t.word != "長語"));
        // normal では外さない
        assert_eq!(usable_tokens(&terms, &texts, "normal").len(), 11);
        // 7文字以下では足りないが8文字以下なら足りるときは、8文字の語までは残す
        terms.truncate(7);
        terms.push(entry("中語", "ナカグライノゴ", "basic")); // 7文字（7文字以下は計8語で足りない）
        terms.push(entry("八字語", "ハチモジノコトバ", "basic")); // 8文字
        terms.push(entry("長語", "ナガイナガイコトバ", "basic")); // 9文字
        let text = terms.iter().map(|t| t.term.clone()).collect::<Vec<_>>().join("、");
        let texts = vec![text];
        let mut words: Vec<String> = usable_tokens(&terms, &texts, "easy").into_iter().map(|t| t.word).collect();
        words.sort();
        assert_eq!(words.len(), 9);
        assert!(words.contains(&"八字語".to_string()) && !words.contains(&"長語".to_string()));
        // どの上限でも足りなければ外さずに続ける
        terms.truncate(7);
        terms.push(entry("長語", "ナガイナガイコトバ", "basic"));
        assert_eq!(usable_tokens(&terms, &texts, "easy").len(), 8);

        // 選ばれやすさ: easy は短い語、hard は長い語ほど重い
        assert!(length_pick_weight(4, "easy") > length_pick_weight(8, "easy"));
        assert!(length_pick_weight(10, "hard") > length_pick_weight(4, "hard"));
        assert_eq!(length_pick_weight(4, "normal"), length_pick_weight(10, "normal"));
    }

    /// 実際の出題語リスト（人工知能基礎2026）を読み込む。
    fn load_course_terms() -> Vec<(String, Vec<TermEntry>)> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../webcrossword/src/courses/terms/basicai2026.json");
        let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        json["units"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(slug, items)| {
                let terms = items
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| entry(x["term"].as_str().unwrap(), x["reading"].as_str().unwrap(), x["level"].as_str().unwrap()))
                    .collect();
                (slug.clone(), terms)
            })
            .collect()
    }

    /// リストの語の区分が正しく、どの単元も盤面を作れるだけの語があるか。
    /// 盤面に入らない長い読みの語は、ここで一覧を出す（リストを直すときの参考）。
    #[test]
    fn course_term_list_is_usable() {
        let units = load_course_terms();
        assert_eq!(units.len(), 11);
        for (slug, terms) in &units {
            assert!(terms.iter().all(|t| t.level == "basic" || t.level == "advanced"), "{}: level", slug);
            let text = terms.iter().map(|t| t.term.clone()).collect::<Vec<_>>().join("、");
            let tokens = usable_tokens(terms, &[text], "normal");
            assert!(tokens.len() >= MIN_TERM_LIST_WORDS, "{}: 使える語が{}語しかない", slug, tokens.len());
            let too_long: Vec<&str> = terms.iter()
                .filter(|t| t.reading.chars().count() > MAX_READING_LEN)
                .map(|t| t.term.as_str())
                .collect();
            assert_eq!(tokens.len() + too_long.len(), terms.len(), "{}: 長さ以外の理由で使えない語がある", slug);
        }
    }

    /// 作り直すと候補の語が変わる（毎回同じ盤面にならない）。
    #[test]
    fn regenerating_picks_different_words() {
        let units = load_course_terms();
        let (_, terms) = units.iter().find(|(s, _)| s == "logic").unwrap();
        let text = terms.iter().map(|t| t.term.clone()).collect::<Vec<_>>().join("、");
        let texts = vec![text];
        let pick = || {
            let mut w: Vec<String> = tokens_from_term_list(terms, &texts, "normal", false).into_iter().map(|t| t.word).collect();
            w.sort();
            w
        };
        let first = pick();
        assert!(first.len() >= SUBSET_MIN_WORDS && first.len() < usable_tokens(terms, &texts, "normal").len());
        assert!((0..10).any(|_| pick() != first));
    }

    #[test]
    fn server_states_replace_older_client_states() {
        let mut terms = vec![entry("探索", "タンサク", "basic"), entry("状態", "ジョウタイ", "basic")];
        terms[1].attempts = 5;
        terms[1].zone = Some("known".into());
        let s = |reading: &str, zone: &'static str, n: u32| MasteryState {
            concept_id: concept_id_for("u", reading),
            mastery: 0.5,
            zone,
            attempt_count: n,
        };
        let used = apply_learner_states(&mut terms, "u", &[s("タンサク", "boundary", 2), s("ジョウタイ", "unknown", 3)]);
        assert_eq!(used, 1);
        assert_eq!(terms[0].zone.as_deref(), Some("boundary"));
        assert_eq!(terms[0].attempts, 2);
        // 端末のほうが解答回数が多い（まだサーバに届いていない解答がある）ので端末の値のまま
        assert_eq!(terms[1].zone.as_deref(), Some("known"));
    }

    #[test]
    fn learner_zone_comes_from_attempts_and_zone() {
        let mut e = entry("探索木", "タンサクギ", "basic");
        assert_eq!(LearnerZone::of(&e), LearnerZone::Unseen);
        e.zone = Some("boundary".into());
        assert_eq!(LearnerZone::of(&e), LearnerZone::Unseen); // 解答が0回なら未出題
        e.attempts = 2;
        assert_eq!(LearnerZone::of(&e), LearnerZone::Boundary);
        e.zone = Some("known".into());
        assert_eq!(LearnerZone::of(&e), LearnerZone::Known);
    }

    /// 適応出題では、盤面の約半分（REVIEW_PER_BOARD 語）が要復習の語になり、既知の語は1語までになる。
    /// 記号論理の語の4分の1を「境界」、4分の1を「既知」、残りを未出題とした学習者で、固定と比べる。
    #[test]
    fn adaptive_fills_about_half_the_board_with_review_words() {
        let units = load_course_terms();
        let (_, terms) = units.iter().find(|(s, _)| s == "logic").unwrap();
        let mut terms = terms.clone();
        for (i, t) in terms.iter_mut().enumerate() {
            match i % 4 {
                0 => { t.attempts = 2; t.zone = Some("boundary".into()); }
                1 => { t.attempts = 2; t.zone = Some("known".into()); }
                _ => {}
            }
        }
        let zone: HashMap<String, LearnerZone> = terms.iter().map(|t| (t.term.clone(), LearnerZone::of(t))).collect();
        let text = terms.iter().map(|t| t.term.clone()).collect::<Vec<_>>().join("、");
        let texts = vec![text];

        const TRIALS: usize = 10;
        let per_board = |adaptive: bool| {
            let (mut boundary, mut known, mut all) = (0usize, 0usize, 0usize);
            for _ in 0..TRIALS {
                let tokens = tokens_from_term_list(&terms, &texts, "normal", adaptive);
                let words: Vec<Vec<u8>> = tokens.iter().map(|t| katakana_to_int(&t.katakana)).collect();
                let surfaces: Vec<String> = tokens.iter().map(|t| t.word.clone()).collect();
                let importances: Vec<f64> = tokens.iter().map(|t| t.importance).collect();
                let n = words.len();
                let state = crossword_generator::beamsearch(words, surfaces.clone(), vec![(0, 0..0); n], importances, 10, 15);
                for i in state.used_word_indices() {
                    all += 1;
                    match zone[&surfaces[i]] {
                        LearnerZone::Boundary => boundary += 1,
                        LearnerZone::Known => known += 1,
                        _ => {}
                    }
                }
            }
            let t = TRIALS as f64;
            (boundary as f64 / t, known as f64 / t, all as f64 / t)
        };
        let (fb, fk, fa) = per_board(false);
        let (ab, ak, aa) = per_board(true);
        println!("RESULT 盤面1枚あたり: 固定 境界{:.1}・既知{:.1}／{:.1}語 → 適応 境界{:.1}・既知{:.1}／{:.1}語", fb, fk, fa, ab, ak, aa);
        assert!(ab >= REVIEW_PER_BOARD as f64 - 1.0 && ab <= REVIEW_PER_BOARD as f64, "適応の境界 {:.1}語", ab);
        assert!(ak <= KNOWN_REVIEW_MAX as f64, "適応の既知 {:.1}語", ak);
    }

    /// 第1単元で、適応と固定で盤面に入る語がどう変わるかを測る（ヒント文は作らない）。
    /// 手動実行: cargo test --release adaptive_vs_fixed_intro -- --ignored --nocapture
    #[test]
    #[ignore]
    fn adaptive_vs_fixed_intro() {
        const TRIALS: usize = 100;
        let units = load_course_terms();
        let (_, base) = units.iter().find(|(s, _)| s == "intro").unwrap();
        let text = base.iter().map(|t| t.term.clone()).collect::<Vec<_>>().join("、");
        let texts = vec![text];

        // 学習者の想定
        // A: 1枚目を解いた直後（7語に解答。既知3・境界2・未知2、残りは未出題）
        // B: 何枚か解いた後（使える語を順に 既知・境界・未知・未出題 に4等分）
        let set = |terms: &mut Vec<TermEntry>, term: &str, zone: &str| {
            let t = terms.iter_mut().find(|t| t.term == term).unwrap();
            t.zone = Some(zone.into());
            t.attempts = 2;
        };
        let mut a = base.clone();
        for (w, z) in [("単語", "known"), ("対話", "known"), ("学習", "known"), ("文脈", "boundary"), ("翻訳", "boundary"), ("要約", "unknown"), ("推論", "unknown")] {
            set(&mut a, w, z);
        }
        let mut b = base.clone();
        let mut i = 0;
        for t in b.iter_mut() {
            if t.reading.chars().count() > MAX_READING_LEN {
                continue;
            }
            match i % 4 {
                0 => { t.zone = Some("known".into()); t.attempts = 2; }
                1 => { t.zone = Some("boundary".into()); t.attempts = 2; }
                2 => { t.zone = Some("unknown".into()); t.attempts = 2; }
                _ => {}
            }
            i += 1;
        }

        let zones = [LearnerZone::Boundary, LearnerZone::Unknown, LearnerZone::Unseen, LearnerZone::Known];
        for (name, terms) in [("A 1枚目の直後", &a), ("B 何枚か解いた後", &b)] {
            let zone_of: HashMap<&str, LearnerZone> = terms.iter().map(|t| (t.term.as_str(), LearnerZone::of(t))).collect();
            for difficulty in ["easy", "normal", "hard"] {
                // 抽選の元になる「使える語」の内訳（偶然ならこの割合に近くなる）
                let usable = usable_tokens(terms, &texts, difficulty);
                let mut pool = [0usize; 4];
                for t in &usable {
                    pool[zones.iter().position(|z| *z == zone_of[t.word.as_str()]).unwrap()] += 1;
                }
                println!(
                    "RESULT [{}] {} 使える語{}語の内訳: 境界{} 未知{} 未出題{} 既知{}",
                    name, difficulty, usable.len(), pool[0], pool[1], pool[2], pool[3]
                );
                for adaptive in [false, true] {
                    let mut per_zone = [0usize; 4];
                    let mut total = 0usize;
                    let mut example = String::new();
                    for trial in 0..TRIALS {
                        let tokens = tokens_from_term_list(terms, &texts, difficulty, adaptive);
                        let words: Vec<Vec<u8>> = tokens.iter().map(|t| katakana_to_int(&t.katakana)).collect();
                        let surfaces: Vec<String> = tokens.iter().map(|t| t.word.clone()).collect();
                        let importances: Vec<f64> = tokens.iter().map(|t| t.importance).collect();
                        let n = words.len();
                        let state = crossword_generator::beamsearch(words, surfaces.clone(), vec![(0, 0..0); n], importances, 10, 15);
                        let used = state.used_word_indices();
                        for &i in &used {
                            let z = zone_of[surfaces[i].as_str()];
                            per_zone[zones.iter().position(|x| *x == z).unwrap()] += 1;
                            total += 1;
                        }
                        if trial == 0 {
                            example = used.iter().map(|&i| format!("{}({})", surfaces[i], zone_of[surfaces[i].as_str()].label())).collect::<Vec<_>>().join(" ");
                        }
                    }
                    let per_board = |k: usize| per_zone[k] as f64 / TRIALS as f64;
                    let share = |k: usize| 100.0 * per_zone[k] as f64 / total.max(1) as f64;
                    println!(
                        "RESULT   {} 盤面1枚あたり {:.1}語: 境界{:.2}語({:.0}%) 未知{:.2}語({:.0}%) 未出題{:.2}語({:.0}%) 既知{:.2}語({:.0}%)  例: {}",
                        if adaptive { "適応" } else { "固定" },
                        total as f64 / TRIALS as f64,
                        per_board(0), share(0), per_board(1), share(1), per_board(2), share(2), per_board(3), share(3),
                        example
                    );
                }
            }
        }
    }

    /// 数回だけ「作って解く」をくり返したときに、適応と固定で出題がどう変わるかを測る（ヒント文は作らない）。
    /// 学習者の模型: 単元の語の3分の1ずつを「本当は分かる」「あいまい」「分からない」とし、
    /// 盤面に出た語を解くと、その状態に応じた点数（画面の採点と同じ 0〜1）を取る。
    /// 解いた語は少し身につく（あいまい・分からない語が、出題されるたびに一定の確率で1段上がる）。
    /// 分からない語は、SIM_REVEAL の確率（既定0.5）で「答えを表示」する。答えを見た語は、同じ日のうちは
    /// 8割の確率で書けるが、点数は上限0.5（画面の afterRevealCap と同じ）。全部の回を同じ日として数える。
    /// 到達度は画面と同じ計算（初回はその点数、以後は 新0.6＋旧0.4。既知0.75以上・境界0.35以上）。
    /// 手動実行: cargo test --release adaptive_over_rounds -- --ignored --nocapture
    /// （SIM_ROUNDS=回数、SIM_UNIT=単元、SIM_REVEAL=答えを見る確率）
    #[test]
    #[ignore]
    fn adaptive_over_rounds() {
        const MAX_ROUNDS: usize = 12;
        let rounds: usize = std::env::var("SIM_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(4).min(MAX_ROUNDS);
        const LEARNERS: usize = 40;
        const LEARN_RATE: f64 = 0.35;
        let reveal_p: f64 = std::env::var("SIM_REVEAL").ok().and_then(|v| v.parse().ok()).unwrap_or(0.5);
        let slug = std::env::var("SIM_UNIT").unwrap_or_else(|_| "intro".into());
        let units = load_course_terms();
        let (_, base) = units.iter().find(|(s, _)| *s == slug).unwrap();
        let text = base.iter().map(|t| t.term.clone()).collect::<Vec<_>>().join("、");
        let texts = vec![text];
        let mut rng = rand::thread_rng();

        for difficulty in ["easy", "normal", "hard"] {
            for adaptive in [false, true] {
                // 回ごとの集計: 盤面の語数・そのときの判定ごとの語数・前回までに間違えた語の再出題
                let mut board_n = [0f64; MAX_ROUNDS];
                let mut by_zone = [[0f64; 4]; MAX_ROUNDS]; // 境界・未知・未出題・既知
                let mut review_due = [0f64; MAX_ROUNDS];
                let mut review_hit = [0f64; MAX_ROUNDS];
                let mut known_end = 0f64;
                let mut weak_practice = 0f64; // 「本当は分からない・あいまい」語を解いた回数
                let mut seen_on_board = [0f64; MAX_ROUNDS]; // 盤面のうち、その日に答えを見た語
                let mut repeat_on_board = [0f64; MAX_ROUNDS]; // 盤面のうち、直前の盤面にもあった語

                for _ in 0..LEARNERS {
                    let mut terms = base.clone();
                    // 0=分かる 1=あいまい 2=分からない
                    let mut truth: HashMap<String, u8> = HashMap::new();
                    let mut order: Vec<usize> = (0..terms.len()).collect();
                    order.shuffle(&mut rng);
                    for (k, &i) in order.iter().enumerate() {
                        truth.insert(terms[i].term.clone(), (k % 3) as u8);
                    }
                    let mut seen_today: HashSet<String> = HashSet::new();
                    let mut prev_board: HashSet<String> = HashSet::new();
                    for r in 0..rounds {
                        let zone_now: HashMap<String, LearnerZone> = terms.iter().map(|t| (t.term.clone(), LearnerZone::of(t))).collect();
                        let due: HashSet<String> = terms.iter().filter(|t| LearnerZone::of(t).needs_review()).map(|t| t.term.clone()).collect();
                        let tokens = tokens_from_term_list(&terms, &texts, difficulty, adaptive);
                        let words: Vec<Vec<u8>> = tokens.iter().map(|t| katakana_to_int(&t.katakana)).collect();
                        let surfaces: Vec<String> = tokens.iter().map(|t| t.word.clone()).collect();
                        let importances: Vec<f64> = tokens.iter().map(|t| t.importance).collect();
                        let n = words.len();
                        let state = crossword_generator::beamsearch(words, surfaces.clone(), vec![(0, 0..0); n], importances, 10, 15);
                        let used: Vec<String> = state.used_word_indices().into_iter().map(|i| surfaces[i].clone()).collect();
                        board_n[r] += used.len() as f64;
                        // 前回までに要復習になった語（この難易度で使える語のうち）のうち、盤面に戻ってきた割合
                        let due_all = usable_tokens(&terms, &texts, difficulty).iter().filter(|t| due.contains(&t.word)).count();
                        review_due[r] += due_all as f64;
                        review_hit[r] += used.iter().filter(|w| due.contains(*w)).count() as f64;
                        seen_on_board[r] += used.iter().filter(|w| seen_today.contains(*w)).count() as f64;
                        repeat_on_board[r] += used.iter().filter(|w| prev_board.contains(*w)).count() as f64;
                        prev_board = used.iter().cloned().collect();
                        for w in &used {
                            let k = match zone_now[w] {
                                LearnerZone::Boundary => 0,
                                LearnerZone::Unknown => 1,
                                LearnerZone::Unseen => 2,
                                LearnerZone::Known => 3,
                            };
                            by_zone[r][k] += 1.0;
                            // 解く
                            let tr = truth[w];
                            if tr > 0 {
                                weak_practice += 1.0;
                            }
                            let x: f64 = rng.gen();
                            let mut score: f64 = match tr {
                                0 => if x < 0.9 { 1.0 } else { 0.6 },
                                1 => if x < 0.3 { 1.0 } else if x < 0.8 { 0.5 } else { 0.0 },
                                _ => if x < 0.15 { 0.5 } else { 0.0 },
                            };
                            if seen_today.contains(w) {
                                // 今日答えを見た語: 覚えたてで書けることが多いが、点数は上限0.5
                                score = if rng.gen::<f64>() < 0.8 { 0.5 } else { score.min(0.5) };
                            } else if tr == 2 && score == 0.0 && rng.gen::<f64>() < reveal_p {
                                seen_today.insert(w.clone()); // 答えを表示（この回は0点）
                            }
                            let t = terms.iter_mut().find(|t| &t.term == w).unwrap();
                            let m = match t.mastery { Some(prev) if t.attempts > 0 => 0.6 * score + 0.4 * prev, _ => score };
                            t.mastery = Some(m);
                            t.attempts += 1;
                            t.zone = Some(if m >= 0.75 { "known" } else if m >= 0.35 { "boundary" } else { "unknown" }.into());
                            // 解いた語は少し身につく
                            if tr > 0 && rng.gen::<f64>() < LEARN_RATE {
                                truth.insert(w.clone(), tr - 1);
                            }
                        }
                    }
                    known_end += terms.iter().filter(|t| LearnerZone::of(t) == LearnerZone::Known).count() as f64;
                }
                let l = LEARNERS as f64;
                println!("RESULT [{} {}] {}", slug, difficulty, if adaptive { "適応" } else { "固定" });
                for r in 0..rounds {
                    let z = by_zone[r];
                    println!(
                        "RESULT   {}回目 盤面{:.1}語 = 境界{:.1} 未知{:.1} 未出題{:.1} 既知{:.1} (今日答えを見た語{:.1} 直前の盤面と同じ語{:.1}) | 要復習の語{:.1}語のうち盤面に戻った {:.1}語({:.0}%)",
                        r + 1,
                        board_n[r] / l,
                        z[0] / l, z[1] / l, z[2] / l, z[3] / l,
                        seen_on_board[r] / l, repeat_on_board[r] / l,
                        review_due[r] / l,
                        review_hit[r] / l,
                        if review_due[r] > 0.0 { 100.0 * review_hit[r] / review_due[r] } else { 0.0 }
                    );
                }
                println!(
                    "RESULT   {}回後: 既知になった語 {:.1}語 / 分からない・あいまいな語に取り組んだ回数 {:.1}回",
                    rounds, known_end / l, weak_practice / l
                );
            }
        }
    }

    /// 単元・難易度ごとに、盤面に何語入るかを測る。
    /// 手動実行: cargo test --release term_list_board_density -- --ignored --nocapture
    #[test]
    #[ignore]
    fn term_list_board_density() {
        const TRIALS: usize = 10;
        for (slug, terms) in load_course_terms() {
            let text = terms.iter().map(|t| t.term.clone()).collect::<Vec<_>>().join("、");
            let texts = vec![text];
            let mut line = format!("{:20}", slug);
            for difficulty in ["easy", "normal", "hard"] {
                let mut counts = Vec::new();
                let mut basic_share = 0.0;
                let mut max_len = 0;
                let mut boards = HashSet::new();
                let (mut placed_len, mut placed_n, mut cand_len, mut cand_n) = (0usize, 0usize, 0usize, 0usize);
                for _ in 0..TRIALS {
                    let tokens = tokens_from_term_list(&terms, &texts, difficulty, false);
                    let words: Vec<Vec<u8>> = tokens.iter().map(|t| katakana_to_int(&t.katakana)).collect();
                    let surfaces: Vec<String> = tokens.iter().map(|t| t.word.clone()).collect();
                    let importances: Vec<f64> = tokens.iter().map(|t| t.importance).collect();
                    let n = words.len();
                    let state = crossword_generator::beamsearch(words, surfaces.clone(), vec![(0, 0..0); n], importances, 10, 15);
                    let used: Vec<&String> = state.used_word_indices().into_iter().map(|i| &surfaces[i]).collect();
                    for i in state.used_word_indices() {
                        max_len = max_len.max(tokens[i].katakana.chars().count());
                        placed_len += tokens[i].katakana.chars().count();
                        placed_n += 1;
                    }
                    cand_len += tokens.iter().map(|t| t.katakana.chars().count()).sum::<usize>();
                    cand_n += tokens.len();
                    let basic = used.iter()
                        .filter(|w| terms.iter().any(|t| t.term == ***w && t.level == "basic"))
                        .count();
                    basic_share += basic as f64 / used.len().max(1) as f64;
                    counts.push(used.len());
                    let mut key: Vec<String> = used.iter().map(|w| w.to_string()).collect();
                    key.sort();
                    boards.insert(key);
                }
                let avg = counts.iter().sum::<usize>() as f64 / TRIALS as f64;
                line.push_str(&format!(
                    " | {} 平均{:.1}語({}〜{}) 基本{:.0}% 最長{}字 盤面{}種 読み平均 候補{:.1}字→盤面{:.1}字",
                    difficulty, avg, counts.iter().min().unwrap(), counts.iter().max().unwrap(),
                    100.0 * basic_share / TRIALS as f64, max_len, boards.len(),
                    cand_len as f64 / cand_n.max(1) as f64, placed_len as f64 / placed_n.max(1) as f64
                ));
            }
            println!("RESULT {}", line);
        }
    }
}
