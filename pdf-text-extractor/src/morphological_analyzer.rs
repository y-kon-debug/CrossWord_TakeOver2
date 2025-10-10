use anyhow::{Context, Result};
use vibrato::{Dictionary, Tokenizer};
use std::path::Path;
use std::fs::File;
use std::io::BufReader;
use std::collections::HashMap;

pub struct MorphologicalAnalyzer {
    tokenizer: Tokenizer,
}

impl MorphologicalAnalyzer {
    pub fn new(dict_path: &Path) -> Result<Self> {
        let file = File::open(dict_path)
            .with_context(|| format!("Failed to open dictionary file: {}", dict_path.display()))?;

        let reader = BufReader::new(file);

        let dict = Dictionary::read(reader)
            .with_context(|| "Failed to parse dictionary data")?;

        let tokenizer = Tokenizer::new(dict);

        Ok(Self { tokenizer })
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
                let features = token.feature();
                let parts: Vec<&str> = features.split(',').collect();

                if parts.len() > 0 && parts[0] == "名詞" {
                    let surface = token.surface();
                    if !surface.trim().is_empty() && is_meaningful_noun(surface) {
                        let reading = if parts.len() > 9 && !parts[9].is_empty() && parts[9] != "*" {
                            parts[9].to_string() // カタカナ読みを最優先
                        } else if parts.len() > 10 && !parts[10].is_empty() && parts[10] != "*" {
                            parts[10].to_string() // 別のカタカナ読みフィールド
                        } else if parts.len() > 8 && !parts[8].is_empty() && parts[8] != "*" {
                            parts[8].to_string() // 発音形
                        } else if parts.len() > 7 && !parts[7].is_empty() && parts[7] != "*" {
                            parts[7].to_string() // 語彙素読み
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