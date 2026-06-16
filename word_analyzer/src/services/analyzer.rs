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

                for token in worker.token_iter() {
                    let parts: Vec<String> = token.feature()
                        .split(',')
                        .map(|x| x.to_string())
                        .collect();
                    let feature = WordFeature::new(parts);

                    if feature.pos1 == Some("名詞".to_string()) {
                        let surface = token.surface();
                        if !surface.trim().is_empty() && is_meaningful_noun(surface) {
                            let reading = extract_katakana_reading(&feature, surface);
                            if reading == surface {
                                println!(
                                    "[診断] 読み取得失敗 surface={} 生のfeature文字列=\"{}\"",
                                    surface, token.feature()
                                );
                            }
                            let word_key = (surface.to_string(), reading.clone());

                            // 位置情報を取得
                            let char_range = token.range_char();
                            let byte_range = token.range_byte();

                            // 既に存在する場合は新しい位置を追加、新規の場合はトークンを作成
                            if let Some(existing_token) = word_tokens.get_mut(&word_key) {
                                // 既存の単語の場合、新しい位置を追加
                                existing_token.add_position(
                                    char_range.start,
                                    char_range.end,
                                    byte_range.start,
                                    byte_range.end
                                );
                            } else {
                                // 新しい単語の場合、トークンを作成
                                let new_token = RemoteToken::new(
                                    surface.to_string(),
                                    reading,
                                    char_range.start,
                                    char_range.end,
                                    byte_range.start,
                                    byte_range.end
                                );
                                word_tokens.insert(word_key, new_token);
                            }
                        }
                    }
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