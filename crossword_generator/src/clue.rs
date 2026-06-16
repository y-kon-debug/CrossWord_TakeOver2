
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
