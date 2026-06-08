
use anyhow::{anyhow, Result};
use async_openai::{
    Client, traits::RequestOptionsBuilder, types::chat::{
        ChatCompletionRequestMessage,
        ChatCompletionRequestAssistantMessage,
        ChatCompletionRequestUserMessage, CreateChatCompletionRequestArgs, ReasoningEffort,
    }
};

pub async fn generate_jp_clue(reading: &str, word_surface: &str, context: &str, difficulty: &str,) -> Result<String> {
    // 追加
    let difficulty_text = match difficulty {
    "easy" => {
        "小学生でも分かるように、答えをかなり連想しやすい具体的な説明にする。答えの単語そのものは書かないが、ほぼ答えが分かるヒントにする。"
    }
    "hard" => {
        "答えを直接連想しにくい、抽象的で遠回しな表現にする。具体名や代表的特徴を避ける。"
    }
    _ => {
        "一般的なクロスワード向けのヒントにする。"
    }
};


    let messages = [
        ChatCompletionRequestUserMessage::from(
            "次に単語とその読み、およびその単語が登場した周辺文章を与えます。クロスワードパズルに利用するためのヒント文を作成してください。"
        ).into(),
        ChatCompletionRequestAssistantMessage::from(
            "クロスワードパズルのヒント文を作成するにあたって以下に注意してください\n".to_owned() +
            "- ヒント文の中に元の単語を含めないこと\n" +
            "- ヒント文は2文以内、それぞれ長くても40文字以下にすること。\n" +
            "- 周辺文章の内容を参考にしてヒント文を作成すること。ただし、元の文脈や説明対象の単語に隣接する単語に依存しすぎないようにすること\n" +
            // "- 簡潔で分かりやすい表現を使い、難しい言い回しは避けること\n" +
            // "- 平易な日本語を心がけること。\n" +
            "- 返答はヒント文のみとすること"
        )
        .into(),
        ChatCompletionRequestUserMessage::from(
            format!{"難易度条件: {}\n単語: {}({})\n周辺文章: {}", difficulty_text, word_surface, reading, context}
        ).into(),
    ];
    

    return generate_clue(messages).await;
}

pub async fn generate_en_clue(word: &str, context: &str, difficulty: &str,) -> Result<String> {
    // 追加: 難易度に応じたプロンプトの調整
    let difficulty_text = match difficulty {
    "easy" => "Make the clue very direct and easy.",
    "hard" => "Make the clue abstract and difficult.",
    _ => "Make a normal crossword clue.",
};
    
    
    let messages = [
        ChatCompletionRequestUserMessage::from(
            "I'll give you a english word and a part of a sentence that contains the given word. Your task is create a clue text for the word for a crossword-puzzle."
        ).into(),
        ChatCompletionRequestAssistantMessage::from(
            "When creating a crossword puzzle clue, please follow these guidelines:\n".to_owned() +
            "- Do not include the original word in the clue\n" +
            "- Keep the clue to 2 sentences or less, each no more than 20 characters\n" +
            "- Create the clue based on the word context, but don't rely too heavily on the original context or words adjacent to the target word\n" +
            "- Avoid difficult word or phrasing\n" +
            "- Respond with only the clue text"
        )
        .into(),
        ChatCompletionRequestUserMessage::from(
            format!("Difficulty: {}\nWord: {}\nContext: {}", difficulty_text, word, context)
        ).into(),
    ];
    

    return generate_clue(messages).await;
}

async fn generate_clue<T: Into<Vec<ChatCompletionRequestMessage>>>(messages: T) -> Result<String> {
    let client = Client::new();

    let request = CreateChatCompletionRequestArgs::default()
        .max_completion_tokens(4096u32)
        .reasoning_effort(ReasoningEffort::Medium)
        .model("o4-mini-2025-04-16")
        .messages(messages)
        .build()?;

    let response = client
        .chat()
        .query(&vec![("limit", 10)])?
        .create(request)
        .await?;

    return match &response.choices[0].message.content {
        Some(clue_text) => {
            Ok(clue_text.clone())
        }
        None => {
            Err(anyhow!("No clue text provided."))
        }
    }
}
/*
/*
use anyhow::Result;

pub async fn generate_jp_clue(reading: &str, word_surface: &str, _context: &str) -> Result<String> {
    let len = reading.chars().count();

    Ok(format!(
        "{}文字の重要語です",
        len
    ))
}

pub async fn generate_en_clue(word: &str, _context: &str) -> Result<String> {
    let len = word.chars().count();

    Ok(format!(
        "{} letters important word",
        len
    ))
}
    */

    use anyhow::{anyhow, Result};
use reqwest::Client;
use serde_json::json;
/*
pub async fn generate_jp_clue(reading: &str, word_surface: &str, context: &str) -> Result<String> {
    let prompt = format!(
        "クロスワード用の日本語ヒントを1つ作ってください。
条件:
- 答えの単語「{}」をヒント文に含めない
- 読み「{}」も含めない
- 20文字以内
- 周辺文章を参考にする
- 返答はヒント文だけ

答え: {}
読み: {}
周辺文章: {}",
        word_surface, reading, word_surface, reading, context
    );

    generate_gemini_clue(&prompt).await
}

pub async fn generate_en_clue(word: &str, context: &str) -> Result<String> {
    let prompt = format!(
        "Create one short crossword clue.
Rules:
- Do not include the answer word '{}'
- 20 characters or less
- Use the context
- Return only the clue

Answer: {}
Context: {}",
        word, word, context
    );

    generate_gemini_clue(&prompt).await
}
*/
pub async fn generate_jp_clue(
    reading: &str,
    word_surface: &str,
    context: &str
) -> Result<String> {

    let chars: Vec<char> = reading.chars().collect();

    let len = chars.len();

    let first = chars.first().unwrap_or(&'？');

    let last = chars.last().unwrap_or(&'？');

    let short_context: String = context
        .chars()
        .take(30)
        .collect();

    Ok(format!(
        "{}。読みは{}文字。{}で始まり{}で終わる",
        short_context,
        len,
        first,
        last
    ))
}
pub async fn generate_en_clue(
    word: &str,
    context: &str
) -> Result<String> {
    let chars: Vec<char> = word.chars().collect();

    let len = chars.len();

    let first = chars.first().unwrap_or(&'?');

    let last = chars.last().unwrap_or(&'?');

    let short_context: String = context
        .chars()
        .take(30)
        .collect();

    Ok(format!(
        "{}. {} letters. Starts with {}, ends with {}",
        short_context,
        len,
        first,
        last
    ))
}


/*async fn generate_gemini_clue(prompt: &str) -> Result<String> {
    let api_key = std::env::var("GEMINI_API_KEY")
        .map_err(|_| anyhow!("GEMINI_API_KEY is not set"))?;

    let client = Client::new();

    let response = client
        .post(format!(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={}",
            api_key
        ))
        .json(&json!({
            "contents": [{
                "parts": [{
                    "text": prompt
                }]
            }]
        }))
        .send()
        .await?;

    let json: serde_json::Value = response.json().await?;

    let text = json["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or_else(|| anyhow!("Gemini returned no clue text"))?
        .trim()
        .replace('\n', " ");

    Ok(text)
}*/
async fn generate_gemini_clue(prompt: &str) -> Result<String> {
    let api_key = std::env::var("GEMINI_API_KEY")
        .map_err(|_| anyhow!("GEMINI_API_KEY is not set"))?;

    let client = Client::new();

    let response = client
        .post(format!(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={}",
            api_key
        ))
        .json(&json!({
            "contents": [{
                "parts": [{
                    "text": prompt
                }]
            }]
        }))
        .send()
        .await?;

    let status = response.status();
    let body = response.text().await?;

    println!("Gemini status: {}", status);
    println!("Gemini body: {}", body);

    if !status.is_success() {
        return Ok("ヒント生成に失敗しました".to_string());
    }

    let json: serde_json::Value = serde_json::from_str(&body)?;

    let text = json["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .unwrap_or("ヒント生成に失敗しました")
        .trim()
        .replace('\n', " ");

    Ok(text)
}
    */