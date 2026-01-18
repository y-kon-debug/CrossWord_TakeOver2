use crate::types::Word;

use std::error::Error;
use async_openai::{
    Client, traits::RequestOptionsBuilder, types::chat::{
        ChatCompletionRequestAssistantMessage,
        ChatCompletionRequestUserMessage, CreateChatCompletionRequestArgs, ReasoningEffort,
    }
};

pub async fn generate_clue(word: &Word, word_surface: &str) -> Result<String, Box<dyn Error + 'static>> {
    let client = Client::new();

    let request = CreateChatCompletionRequestArgs::default()
        .max_completion_tokens(4096u32)
        .reasoning_effort(ReasoningEffort::Medium)
        .model("o4-mini-2025-04-16")
        .messages([
            ChatCompletionRequestUserMessage::from(
                "次に単語とその読みを与えます。この単語について、クロスワードパズルに利用するためのヒント文を作成してください。"
            ).into(),
            ChatCompletionRequestAssistantMessage::from(
                "クロスワードパズルのヒント文を作成するにあたって以下に注意してください\n".to_owned() +
                "- ヒント文の中に元の単語を含めないこと\n" +
                "- ヒント文は長すぎず短すぎず。50文字程度の長さがベスト\n" +
                // "- ヒント文が短くなりそうな一般的な語彙については、例文などを鉤括弧で囲んでヒント文と共に示すこともできます\n" +
                "- 返答はヒント文のみとすること。仮に質問があったとしても最も適当と思われる解釈でヒント文を作成すること"
            )
            .into(),
            ChatCompletionRequestUserMessage::from(
                format!{"{}({})", word_surface, word.reading}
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
            Err("No clue text provided.".to_string().into())
        }
    }
}
