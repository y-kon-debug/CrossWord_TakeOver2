use anyhow::{anyhow, Result};
use async_openai::{
    Client, traits::RequestOptionsBuilder, types::chat::{
        ChatCompletionRequestAssistantMessage,
        ChatCompletionRequestUserMessage, CreateChatCompletionRequestArgs, ReasoningEffort,
    }
};

pub async fn generate_clue(reading: &str, word_surface: &str, context: &str) -> Result<String> {
    let client = Client::new();

    // println!{"crossword_generator: generating clue for {}({}), context: {}", word_surface, reading, context};

    let request = CreateChatCompletionRequestArgs::default()
        .max_completion_tokens(4096u32)
        .reasoning_effort(ReasoningEffort::Medium)
        .model("o4-mini-2025-04-16")
        .messages([
            ChatCompletionRequestUserMessage::from(
                "次に単語とその読み、およびその単語が登場した周辺文章を与えます。クロスワードパズルに利用するためのヒント文を作成してください。"
            ).into(),
            ChatCompletionRequestAssistantMessage::from(
                "クロスワードパズルのヒント文を作成するにあたって以下に注意してください\n".to_owned() +
                "- ヒント文の中に元の単語を含めないこと\n" +
                "- ヒント文は2文以内、それぞれ長くても20文字以下にすること。\n" +
                "- 周辺文章の内容を参考にしてヒント文を作成すること。ただし、元の文脈や説明対象の単語に隣接する単語に依存しすぎないようにすること\n" +
                // "- 簡潔で分かりやすい表現を使い、難しい言い回しは避けること\n" +
                // "- 平易な日本語を心がけること。\n" +
                "- 返答はヒント文のみとすること"
            )
            .into(),
            ChatCompletionRequestUserMessage::from(
                format!{"単語: {}({})\n周辺文章: {}", word_surface, reading, context}
            ).into(),
        ])
        .build()?;

    // println!("{}", serde_json::to_string(&request).unwrap());

    let response = client
        .chat()
        .query(&vec![("limit", 10)])?
        .create(request)
        .await?;

    // for choice in &response.choices {
    //     println!(
    //         "{}: Role: {}  Content: {:?}",
    //         choice.index, choice.message.role, choice.message.content
    //     );
    // }

    return match &response.choices[0].message.content {
        Some(clue_text) => {
            Ok(clue_text.clone())
        }
        None => {
            Err(anyhow!("No clue text provided."))
        }
    }
}
