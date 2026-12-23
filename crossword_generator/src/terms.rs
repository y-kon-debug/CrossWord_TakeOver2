//! 講義資料から取り出した候補語のうち、「その科目の専門用語」だけを LLM に選ばせる。
//!
//! 形態素解析で取り出した名詞には、「すべて」「アプローチ」「対話」のような一般語が
//! 大量に混ざる。出現回数（TF-IDF）だけではこれらと専門用語を区別できないため、
//! 候補の一覧を1回だけ LLM に渡して、学習者が理解すべき用語を選ばせる。

use std::collections::HashSet;

use anyhow::{anyhow, Result};
use async_openai::{
    types::chat::{
        ChatCompletionRequestSystemMessage, ChatCompletionRequestUserMessage,
        CreateChatCompletionRequestArgs, ReasoningEffort,
    },
    Client,
};

use crate::clue::clue_model;

/// 科目の内容を伝えるために LLM に見せる資料の最大文字数。
const MATERIAL_EXCERPT_CHARS: usize = 3000;

const INSTRUCTIONS: &str = "あなたは大学講義の教材作成を手伝う専門家です。\
講義資料から機械的に取り出した語の候補一覧が与えられます。\
この講義の学習者が意味を理解しておくべき、この分野の専門用語・重要概念だけを選んでください。\n\
- 一般的な日常語や、どの分野でも使う語（例: すべて、アプローチ、対話、効果、方法、場合）は除く\n\
- 人名・地名・年号・資料の構成を表す語（例: 以下、上記、図、第1回）は除く\n\
- 「探索」「推論」「知識」「論理」のような、この分野で特有の意味をもつ短い基本語も選ぶ\
（短い語は盤面で長い用語と交差させるのに必要）\n\
- 当てはまる語は漏らさず選ぶ\n\
- 同じ概念を表す候補が複数あるときは、用語として自然な方だけを選ぶ\
（例: 「人工知能」と「人工知能研究」なら「人工知能」、「強化」と「強化学習」なら「強化学習」）\n\
- 候補一覧にある表記をそのまま使い、新しい語を作らない\n\
- 返答は JSON の文字列配列だけにする（例: [\"強化学習\", \"探索\"]）";

/// 候補語の一覧から、科目の専門用語として選ばれた語を返す（候補にない語は含めない）。
pub async fn select_subject_terms(candidates: &[String], material: &str) -> Result<Vec<String>> {
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let excerpt: String = material.chars().take(MATERIAL_EXCERPT_CHARS).collect();
    let user = format!(
        "## 講義資料（冒頭）\n{}\n\n## 候補一覧（{}語）\n{}",
        excerpt,
        candidates.len(),
        candidates.join("\n")
    );

    let request = CreateChatCompletionRequestArgs::default()
        // 推論に使う分も含めた上限。候補が数百語あっても選んだ一覧が切れないよう多めにとる
        .max_completion_tokens(16000u32)
        .reasoning_effort(ReasoningEffort::Medium)
        .model(clue_model())
        .messages([
            ChatCompletionRequestSystemMessage::from(INSTRUCTIONS).into(),
            ChatCompletionRequestUserMessage::from(user).into(),
        ])
        .build()?;

    let response = Client::new().chat().create(request).await?;
    let text = response
        .choices
        .first()
        .and_then(|c| c.message.content.clone())
        .ok_or_else(|| anyhow!("用語選択の応答が空でした"))?;

    parse_selection(&text, candidates)
}

/// LLM の応答（JSON の文字列配列。前後に説明やコードブロックが付いていてもよい）を読み、
/// 候補にある語だけを、重複なく応答の順に返す。
pub(crate) fn parse_selection(text: &str, candidates: &[String]) -> Result<Vec<String>> {
    let start = text.find('[').ok_or_else(|| anyhow!("用語選択の応答に配列がありません"))?;
    let end = text.rfind(']').ok_or_else(|| anyhow!("用語選択の応答に配列がありません"))?;
    if end < start {
        return Err(anyhow!("用語選択の応答を読めません"));
    }
    let picked: Vec<String> = serde_json::from_str(&text[start..=end])
        .map_err(|e| anyhow!("用語選択の応答を読めません: {}", e))?;

    let allowed: HashSet<&str> = candidates.iter().map(String::as_str).collect();
    let mut seen = HashSet::new();
    Ok(picked
        .into_iter()
        .map(|w| w.trim().to_string())
        .filter(|w| allowed.contains(w.as_str()) && seen.insert(w.clone()))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cands(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn keeps_only_candidates_in_response_order() {
        let c = cands(&["強化学習", "すべて", "探索", "人工知能"]);
        let text = "```json\n[\"探索\", \"強化学習\", \"機械学習\", \"探索\", \" 人工知能 \"]\n```";
        // 候補にない「機械学習」と重複は落ち、前後の空白は無視する
        assert_eq!(parse_selection(text, &c).unwrap(), cands(&["探索", "強化学習", "人工知能"]));
    }

    #[test]
    fn rejects_responses_without_an_array() {
        let c = cands(&["探索"]);
        assert!(parse_selection("選べませんでした", &c).is_err());
        assert!(parse_selection("[\"探索\"", &c).is_err());
    }
}
