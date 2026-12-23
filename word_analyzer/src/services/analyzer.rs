use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use vibrato::{Dictionary, Tokenizer};

use common_models::token::RemoteToken;

#[derive(Debug)]
#[allow(dead_code)]
pub struct WordFeature {
    pub pos1: Option<String>,
    pub pos2: Option<String>,
    pub pos3: Option<String>,
    pub pos4: Option<String>,
    pub c_type: Option<String>,
    pub c_form: Option<String>,
    pub l_form: Option<String>,
    pub lemma: Option<String>,
    pub orth_token: Option<String>,
    pub orth_base: Option<String>,
    pub pron_token: Option<String>,
    pub pron_base: Option<String>,
    pub kana_token: Option<String>,
    pub kana_base: Option<String>,
    pub w_type: Option<String>,
    pub l_type: Option<String>,
    pub form: Option<String>,
    pub form_base: Option<String>,
    pub i_type: Option<String>,
    pub i_form: Option<String>,
    pub i_con_type: Option<String>,
    pub f_type: Option<String>,
    pub f_form: Option<String>,
    pub f_con_type: Option<String>,
    pub lid: Option<String>,
    pub lemma_id: Option<String>
}

impl WordFeature {
    pub fn new(features: Vec<String>) -> Self {
        Self {
            pos1: unwrap_feature(features.get(0)),
            pos2: unwrap_feature(features.get(1)),
            pos3: unwrap_feature(features.get(2)),
            pos4: unwrap_feature(features.get(3)),
            c_type: unwrap_feature(features.get(4)),
            c_form: unwrap_feature(features.get(5)),
            l_form: unwrap_feature(features.get(6)),
            lemma: unwrap_feature(features.get(7)),
            orth_token: unwrap_feature(features.get(8)),
            orth_base: unwrap_feature(features.get(9)),
            pron_token: unwrap_feature(features.get(10)),
            pron_base: unwrap_feature(features.get(11)),
            kana_token: unwrap_feature(features.get(12)),
            kana_base: unwrap_feature(features.get(13)),
            w_type: unwrap_feature(features.get(14)),
            l_type: unwrap_feature(features.get(15)),
            form: unwrap_feature(features.get(16)),
            form_base: unwrap_feature(features.get(17)),
            i_type: unwrap_feature(features.get(18)),
            i_form: unwrap_feature(features.get(19)),
            i_con_type: unwrap_feature(features.get(20)),
            f_type: unwrap_feature(features.get(21)),
            f_form: unwrap_feature(features.get(22)),
            f_con_type: unwrap_feature(features.get(23)),
            lid: unwrap_feature(features.get(24)),
            lemma_id: unwrap_feature(features.get(25))
        }
    }
}

fn unwrap_feature(x: Option<&String>) -> Option<String> {
    match x {
        None => None,
        Some(f) => if f == "*" { None } else { Some(f.to_string()) }
    }
}

/// 文字列がカタカナ（と長音符ー）のみで構成されているかを判定する。
/// 辞書フォーマット（UniDicの26カラム形式 / IPAdic互換の9カラム形式など）によって
/// 「読み」が格納されるフィールドのインデックスが異なるため、
/// 固定インデックスに依存せず「実際にカタカナの文字列が入っているフィールド」を
/// 優先的に採用することで、どちらの形式でも正しく読みを取得できるようにする。
fn is_katakana_reading(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| matches!(c, '\u{30A0}'..='\u{30FF}'))
}

fn extract_katakana_reading(feature: &WordFeature, surface: &str) -> String {
    let candidates = [
        &feature.l_form,
        &feature.kana_token,
        &feature.lemma,
        &feature.pron_token,
        &feature.kana_base,
        &feature.pron_base,
    ];

    for candidate in candidates {
        if let Some(reading) = candidate {
            if is_katakana_reading(reading) {
                return reading.clone();
            }
        }
    }

    surface.to_string()
}

fn is_meaningful_noun(noun: &str) -> bool {
    let trimmed = noun.trim();

    if trimmed.is_empty() || trimmed.len() < 2 {
        return false;
    }

    if trimmed.chars().all(|c| c.is_ascii_punctuation() || c.is_whitespace()) {
        return false;
    }

    if trimmed.chars().any(|c| c.is_ascii()) {
        return false;
    }

    let meaningless_nouns = [
        "こと", "もの", "ため", "とき", "よう", "そう", "ところ", "はず",
        "わけ", "つもり", "ほう", "ほど", "くらい", "ぐらい", "など",
        "それ", "これ", "あれ", "どれ", "何", "誰", "いつ", "どこ",
    ];

    if meaningless_nouns.contains(&trimmed) {
        return false;
    }

    true
}

/// 語の出現を1回分登録する（初めての語なら作り、既出なら出現位置を足す）。
fn add_occurrence(
    word_tokens: &mut HashMap<(String, String), RemoteToken>,
    surface: &str,
    reading: &str,
    char_range: &std::ops::Range<usize>,
    byte_range: &std::ops::Range<usize>,
) {
    let key = (surface.to_string(), reading.to_string());
    if let Some(existing) = word_tokens.get_mut(&key) {
        existing.add_position(char_range.start, char_range.end, byte_range.start, byte_range.end);
    } else {
        word_tokens.insert(
            key,
            RemoteToken::new(
                surface.to_string(),
                reading.to_string(),
                char_range.start,
                char_range.end,
                byte_range.start,
                byte_range.end,
            ),
        );
    }
}

pub struct MorphologicalWebAnalyzer {
    tokenizer: Arc<Tokenizer>,
}

impl MorphologicalWebAnalyzer {
    pub fn new(dict: Dictionary) -> Self {
        Self {
            tokenizer: Arc::new(Tokenizer::new(dict)),
        }
    }

    pub async fn extract_noun_tokens(&self, text: &str) -> Result<Vec<RemoteToken>> {
        let tokenizer = Arc::clone(&self.tokenizer);
        let text = text.to_string();

        // 非同期ブロッキングタスクで実行
        tokio::task::spawn_blocking(move || {
            let mut worker = tokenizer.new_worker();
            let mut word_tokens: HashMap<(String, String), RemoteToken> = HashMap::new();

            for line in text.lines() {
                let trimmed_line = line.trim();
                if trimmed_line.is_empty() {
                    continue;
                }

                worker.reset_sentence(trimmed_line);
                worker.tokenize();

                // 複合語を組み立てるため、この行の形態素を順に覚えておく
                let mut morphs: Vec<Morph> = Vec::new();

                for token in worker.token_iter() {
                    let parts: Vec<String> = token.feature()
                        .split(',')
                        .map(|x| x.to_string())
                        .collect();
                    let feature = WordFeature::new(parts);
                    let surface = token.surface();
                    let char_range = token.range_char();
                    let byte_range = token.range_byte();

                    let reading = extract_katakana_reading(&feature, surface);
                    morphs.push(Morph {
                        surface: surface.to_string(),
                        reading: is_katakana_reading(&reading).then(|| reading.clone()),
                        role: morph_role(
                            feature.pos1.as_deref(),
                            feature.pos2.as_deref(),
                            feature.pos3.as_deref(),
                        ),
                        char_range: char_range.clone(),
                        byte_range: byte_range.clone(),
                    });

                    // 単独の名詞（従来どおり）
                    if feature.pos1 == Some("名詞".to_string()) {
                        if !surface.trim().is_empty() && is_meaningful_noun(surface) {
                            if reading == surface {
                                println!(
                                    "[診断] 読み取得失敗 surface={} 生のfeature文字列=\"{}\"",
                                    surface, token.feature()
                                );
                            }
                            add_occurrence(&mut word_tokens, surface, &reading, &char_range, &byte_range);
                        }
                    }
                }

                // 続けて現れる名詞をつないだ複合語（自然言語処理、合理的エージェント など）
                for c in compound_candidates(&morphs) {
                    add_occurrence(&mut word_tokens, &c.surface, &c.reading, &c.char_range, &c.byte_range);
                }
            }

            // HashMapからVecに変換して返す
            let tokens: Vec<RemoteToken> = word_tokens
                .into_iter()
                .map(|(_, token)| token)
                .collect();

            Ok(tokens)
        })
        .await
        .map_err(|e| anyhow::anyhow!("Task join error: {}", e))?
    }
}

// ── 複合語（専門用語）の組み立て ─────────────────────────────────────
// 形態素解析は「自然言語処理」を「自然／言語／処理」のように細かく切るため、
// 単独の名詞だけを候補にすると、分野の用語そのものが候補に入らず、
// 「処理」「理論」のような一般語ばかりが残る。そこで、続けて現れる名詞を
// つないだ複合語も候補に加える（単独の名詞も従来どおり残す）。
// どの複合語が「用語」として自然か（人工知能 か 人工知能研究 か）は、
// 後段（サーバ側）で LLM に選ばせる。

/// 複合語に含める最大の形態素数。
const MAX_COMPOUND_PARTS: usize = 5;
/// 複合語の読みの最大文字数（長すぎる語は盤面にまず入らない）。
const MAX_COMPOUND_READING_CHARS: usize = 12;

/// 複合語を組み立てるときの、形態素の役割。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MorphRole {
    /// 複合語の先頭・途中・末尾のどこにでも置ける名詞（言語、処理、エージェント）
    Noun,
    /// 名詞の後ろにだけ付く接尾辞（合理「的」、多様「性」、最適「化」）
    Suffix,
    /// 名詞の前にだけ付く接頭辞（「非」線形、「超」知能）
    Prefix,
    /// 複合語を区切るもの（助詞・記号・数・こと/それ などの名詞）
    Break,
}

/// 品詞情報から、複合語の中での役割を決める（IPADIC 形式の品詞体系）。
pub(crate) fn morph_role(pos1: Option<&str>, pos2: Option<&str>, pos3: Option<&str>) -> MorphRole {
    match (pos1, pos2) {
        (Some("名詞"), Some("非自立" | "代名詞" | "数" | "副詞可能")) => MorphRole::Break,
        (Some("名詞"), Some("接尾")) => match pos3 {
            // 「第1次」「3回」「田中さん」のような数・人名につく接尾は用語にならない
            Some("助数詞" | "人名" | "地域" | "副詞可能") => MorphRole::Break,
            _ => MorphRole::Suffix,
        },
        (Some("名詞"), _) => MorphRole::Noun,
        (Some("接頭詞"), Some("名詞接続")) => MorphRole::Prefix,
        _ => MorphRole::Break,
    }
}

/// 複合語を作るための1形態素分の情報。
#[derive(Debug, Clone)]
pub(crate) struct Morph {
    pub surface: String,
    /// カタカナの読み（取れないときは None。読みのない語は複合語に含めない）
    pub reading: Option<String>,
    pub role: MorphRole,
    pub char_range: std::ops::Range<usize>,
    pub byte_range: std::ops::Range<usize>,
}

/// 組み立てた複合語。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Compound {
    pub surface: String,
    pub reading: String,
    pub char_range: std::ops::Range<usize>,
    pub byte_range: std::ops::Range<usize>,
}

/// 1文分の形態素列から、続けて現れる名詞をつないだ複合語を列挙する。
/// 「人工知能研究」のような長い並びからは「人工知能」「知能研究」「人工知能研究」の
/// ように連続する部分をすべて候補にする（どれが用語として自然かは後段で選ぶ）。
pub(crate) fn compound_candidates(morphs: &[Morph]) -> Vec<Compound> {
    let mut out = Vec::new();
    let mut start = 0;
    while start < morphs.len() {
        // 区切りまでの連続区間 [start, end) を取り出す
        if morphs[start].role == MorphRole::Break || morphs[start].reading.is_none() {
            start += 1;
            continue;
        }
        let mut end = start + 1;
        while end < morphs.len()
            && morphs[end].role != MorphRole::Break
            && morphs[end].reading.is_some()
            && morphs[end].char_range.start == morphs[end - 1].char_range.end
        {
            end += 1;
        }

        for i in start..end {
            for j in (i + 2)..=end.min(i + MAX_COMPOUND_PARTS) {
                let span = &morphs[i..j];
                // 接尾辞から始まる・接頭辞で終わる並び（「的エージェント」「人工知能非」）は語にならない
                if span[0].role == MorphRole::Suffix || span[span.len() - 1].role == MorphRole::Prefix {
                    continue;
                }
                let reading: String = span.iter().filter_map(|m| m.reading.as_deref()).collect();
                if reading.chars().count() > MAX_COMPOUND_READING_CHARS {
                    continue;
                }
                let surface: String = span.iter().map(|m| m.surface.as_str()).collect();
                if !is_meaningful_noun(&surface) {
                    continue;
                }
                out.push(Compound {
                    surface,
                    reading,
                    char_range: span[0].char_range.start..span[span.len() - 1].char_range.end,
                    byte_range: span[0].byte_range.start..span[span.len() - 1].byte_range.end,
                });
            }
        }
        start = end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(surface: &str, reading: &str, role: MorphRole, at: usize) -> Morph {
        let len = surface.chars().count();
        Morph {
            surface: surface.into(),
            reading: Some(reading.into()),
            role,
            char_range: at..at + len,
            byte_range: at * 3..(at + len) * 3,
        }
    }

    fn surfaces(c: &[Compound]) -> Vec<&str> {
        c.iter().map(|x| x.surface.as_str()).collect()
    }

    #[test]
    fn roles_follow_ipadic_pos() {
        assert_eq!(morph_role(Some("名詞"), Some("一般"), None), MorphRole::Noun);
        assert_eq!(morph_role(Some("名詞"), Some("サ変接続"), None), MorphRole::Noun);
        assert_eq!(morph_role(Some("名詞"), Some("接尾"), Some("形容動詞語幹")), MorphRole::Suffix);
        assert_eq!(morph_role(Some("名詞"), Some("接尾"), Some("助数詞")), MorphRole::Break);
        assert_eq!(morph_role(Some("名詞"), Some("副詞可能"), None), MorphRole::Break);
        assert_eq!(morph_role(Some("名詞"), Some("数"), None), MorphRole::Break);
        assert_eq!(morph_role(Some("接頭詞"), Some("名詞接続"), None), MorphRole::Prefix);
        assert_eq!(morph_role(Some("助詞"), Some("並立助詞"), None), MorphRole::Break);
    }

    #[test]
    fn joins_consecutive_nouns_into_terms() {
        // 自然言語処理と合理的エージェント
        let morphs = vec![
            m("自然", "シゼン", MorphRole::Noun, 0),
            m("言語", "ゲンゴ", MorphRole::Noun, 2),
            m("処理", "ショリ", MorphRole::Noun, 4),
            m("と", "ト", MorphRole::Break, 6),
            m("合理", "ゴウリ", MorphRole::Noun, 7),
            m("的", "テキ", MorphRole::Suffix, 9),
            m("エージェント", "エージェント", MorphRole::Noun, 10),
        ];
        let c = compound_candidates(&morphs);
        assert_eq!(
            surfaces(&c),
            vec!["自然言語", "自然言語処理", "言語処理", "合理的", "合理的エージェント"]
        );
        let nlp = c.iter().find(|x| x.surface == "自然言語処理").unwrap();
        assert_eq!(nlp.reading, "シゼンゲンゴショリ");
        assert_eq!(nlp.char_range, 0..6);
        // 接尾辞から始まる「的エージェント」は作らない
        assert!(!surfaces(&c).contains(&"的エージェント"));
    }

    #[test]
    fn skips_words_without_reading_and_too_long_terms() {
        let mut no_reading = m("ＸＹ", "", MorphRole::Noun, 2);
        no_reading.reading = None;
        let morphs = vec![
            m("深層", "シンソウ", MorphRole::Noun, 0),
            no_reading,
            m("学習", "ガクシュウ", MorphRole::Noun, 4),
        ];
        assert!(compound_candidates(&morphs).is_empty());

        let long = vec![
            m("超長", "チョウチョウチョウ", MorphRole::Noun, 0),
            m("名前", "ナマエナマエナマエ", MorphRole::Noun, 2),
        ];
        assert!(compound_candidates(&long).is_empty());
    }

    /// 実際の辞書で、講義資料の言い回しから用語が取れることを確かめる（辞書ファイルが要るので手動実行）。
    /// cargo test --lib real_dictionary -- --ignored --nocapture
    #[tokio::test]
    #[ignore]
    async fn real_dictionary_extracts_domain_terms() {
        let dict = vibrato::Dictionary::read(std::io::BufReader::new(
            std::fs::File::open("system.dic").unwrap(),
        ))
        .unwrap();
        let analyzer = MorphologicalWebAnalyzer::new(dict);
        let tokens = analyzer
            .extract_noun_tokens("自然言語処理と合理的エージェント、ゲーム理論、強化学習。第1次人工知能ブームのすべてのアプローチ。")
            .await
            .unwrap();
        let words: Vec<String> = tokens.iter().map(|t| format!("{}({})", t.word, t.katakana)).collect();
        println!("{}", words.join(", "));
        for term in ["自然言語処理", "合理的エージェント", "ゲーム理論", "強化学習", "人工知能"] {
            assert!(tokens.iter().any(|t| t.word == term), "{} が候補にない", term);
        }
        // 「第1次」のような数がらみは複合語にしない
        assert!(!tokens.iter().any(|t| t.word.contains("次人工")));
    }
}