use anyhow::Result;
use vibrato::{Dictionary, Tokenizer};
use std::collections::HashMap;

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
        /*
         思いっきり解析がバグってる。が、形態素解析で利用したい部分は問題なく利用できるので無視できる。
         具体的には、アクセントの出力結果周辺を正しくパースできていない
         */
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

pub struct MorphologicalAnalyzer {
    tokenizer: Tokenizer,
}

impl MorphologicalAnalyzer {
    pub fn new(dict: Dictionary) -> Self {
        Self {
            tokenizer: Tokenizer::new(dict)
        }
    }

    pub fn extract_nouns(&self, text: &str) -> Result<Vec<String>> {
        let mut worker = self.tokenizer.new_worker();
        let mut noun_counts: HashMap<(String, String), u32> = HashMap::new();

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
                // println!{"{:?}", feature};

                if feature.pos1 == Some("名詞".to_string()) {
                    let surface = token.surface();
                    if !surface.trim().is_empty() && is_meaningful_noun(surface) {
                        let reading = if feature.l_form.is_some() {
                            feature.l_form.clone().unwrap()
                        } else if feature.kana_token.is_some() {
                            feature.kana_token.clone().unwrap()
                        } else {
                            surface.to_string()
                        };

                        let key = (surface.to_string(), reading);
                        *noun_counts.entry(key).or_insert(0) += 1;
                    }
                }
            }
        }

        let mut results: Vec<String> = noun_counts
            .into_iter()
            .map(|((surface, reading), count)| format!("{} {} {}", surface, reading, count))
            .collect();

        results.sort();

        Ok(results)
    }
}

fn is_meaningful_noun(noun: &str) -> bool {
    let trimmed = noun.trim();

    if trimmed.is_empty() || trimmed.len() < 2 {
        return false;
    }

    if trimmed.chars().all(|c| c.is_ascii_punctuation() || c.is_whitespace()) {
        return false;
    }

    // if trimmed.chars().all(|c| c.is_ascii_digit()) {
    //     return false;
    // }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_meaningful_noun() {
        assert!(is_meaningful_noun("日本"));
        assert!(is_meaningful_noun("技術"));
        assert!(is_meaningful_noun("コンピュータ"));

        assert!(!is_meaningful_noun("こと"));
        assert!(!is_meaningful_noun("123"));
        assert!(!is_meaningful_noun(""));
        assert!(!is_meaningful_noun("  "));
        assert!(!is_meaningful_noun("!@#"));
        assert!(!is_meaningful_noun("English"));
        assert!(!is_meaningful_noun("computer"));
        assert!(!is_meaningful_noun("ABC123"));
    }
}