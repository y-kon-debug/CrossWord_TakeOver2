
use anyhow::{anyhow, Result};
use async_openai::{
    Client, traits::RequestOptionsBuilder, types::chat::{
        ChatCompletionRequestMessage,
        ChatCompletionRequestAssistantMessage,
        ChatCompletionRequestSystemMessage,
        ChatCompletionRequestUserMessage, CreateChatCompletionRequestArgs, ReasoningEffort,
    }
};

/// 科目コースの単元から作るパズルのヒント文に使う、科目の情報。
/// これがあるときは、汎用のヒント文（自由生成）ではなく、その科目の学習内容に沿ったヒント文にする。
#[derive(Debug, Clone)]
pub struct CourseClueContext {
    /// 科目名（例: 人工知能基礎）
    pub course_title: String,
    /// 科目の内容と受講者（プロンプトに入れる説明）
    pub course_summary: String,
    /// 単元名（資料のページ名）。分かれば入れる
    pub unit_title: Option<String>,
}

/// 科目コース用のヒント文の指示（system）と、語ごとの入力（user）を作る。
pub fn course_clue_prompt(
    reading: &str,
    word_surface: &str,
    context: &str,
    difficulty: &str,
    course: &CourseClueContext,
) -> (String, String) {
    let difficulty_text = match difficulty {
        "easy" => "易しい：その用語の定義を平易な言葉で書き、身近な具体例やたとえを1つ添えてよい。講義を一度聞いた学習者なら答えを思い出せる程度にする。",
        "hard" => "難しい：定義をそのまま言わず、その用語の役割・他の概念との関係・使われる場面から考えさせる。ただし、用語の意味を理解していれば答えが1つに決まるようにする。",
        _ => "普通：その用語の定義やはたらきを、講義で使う言葉で簡潔に書く。",
    };
    let unit = course
        .unit_title
        .as_deref()
        .map(|t| format!("単元: {}\n", t))
        .unwrap_or_default();
    let system = format!(
        "あなたは大学の講義「{title}」の教材を作る専門家です。\
この講義の復習用クロスワードパズルのヒント文（カギ）を作ります。\
ヒント文は、学習者がその用語の意味を理解しているかを確かめるためのものです。\n\
科目の内容: {summary}\n\
{unit}\
\n\
ヒント文の作り方:\n\
- この科目（人工知能の分野）でのその用語の意味を手がかりにする。定義、はたらき、何のために使うか、代表的な例などを使う\n\
- 日常的な意味や、この分野以外での意味でヒントを作らない（例: 「探索」を「なくし物を探すこと」としない）\n\
- 講義資料の周辺文章に説明があればそれを優先する。ただし資料の文をそのまま写さない。周辺文章に説明がなければ、この分野で一般的な定義に基づく\n\
- 用語の意味を知っていれば答えが1つに決まるように書く。同じ単元の似た用語と取り違えないよう、区別できる特徴を入れる\n\
- 答えの用語そのもの、その一部（例: 答えが「強化学習」なら「学習」）、読み、英語表記、略称、文字数は書かない\n\
- 人名・年号・製品名や、資料の構成（「第○回」「下の図」など）に頼らない\n\
- 2文以内、それぞれ40文字以内にする\n\
- 返答はヒント文だけにする",
        title = course.course_title,
        summary = course.course_summary,
        unit = unit,
    );
    let context = if context.trim().is_empty() { "（なし）" } else { context };
    let user = format!(
        "難易度: {}\n用語: {}（読み: {}）\n講義資料の周辺文章: {}",
        difficulty_text, word_surface, reading, context
    );
    (system, user)
}

/// 科目コースの単元のパズル用に、その科目の学習内容に沿ったヒント文を作る。
pub async fn generate_course_jp_clue(
    reading: &str,
    word_surface: &str,
    context: &str,
    difficulty: &str,
    course: &CourseClueContext,
) -> Result<String> {
    let (system, user) = course_clue_prompt(reading, word_surface, context, difficulty, course);
    let messages = [
        ChatCompletionRequestSystemMessage::from(system).into(),
        ChatCompletionRequestUserMessage::from(user).into(),
    ];
    generate_clue(messages).await
}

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

/// ヒント文の生成に使うモデル。
/// 以前の o4-mini-2025-04-16 は 2026-10-23 に提供終了（OpenAI の非推奨ページで
/// 後継として案内されているのが gpt-5.6-terra）。モデルはまた入れ替わるので、
/// 環境変数 OPENAI_CLUE_MODEL で差し替えられるようにしておく。
const DEFAULT_CLUE_MODEL: &str = "gpt-5.6-terra";

pub(crate) fn clue_model() -> String {
    std::env::var("OPENAI_CLUE_MODEL")
        .ok()
        .filter(|m| !m.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_CLUE_MODEL.to_string())
}

async fn generate_clue<T: Into<Vec<ChatCompletionRequestMessage>>>(messages: T) -> Result<String> {
    let client = Client::new();

    let request = CreateChatCompletionRequestArgs::default()
        .max_completion_tokens(4096u32)
        .reasoning_effort(ReasoningEffort::Medium)
        .model(clue_model())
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

#[cfg(test)]
mod course_prompt_tests {
    use super::*;

    fn basic_ai() -> CourseClueContext {
        CourseClueContext {
            course_title: "人工知能基礎".into(),
            course_summary: "人工知能の入門講義".into(),
            unit_title: Some("探索の基本".into()),
        }
    }

    #[test]
    fn course_prompt_names_the_course_and_unit_and_the_word() {
        let (system, user) = course_clue_prompt("タンサク", "探索", "状態空間を探索する", "normal", &basic_ai());
        assert!(system.contains("人工知能基礎"));
        assert!(system.contains("単元: 探索の基本"));
        assert!(system.contains("日常的な意味"));
        assert!(user.contains("用語: 探索（読み: タンサク）"));
        assert!(user.contains("状態空間を探索する"));
        assert!(user.contains("普通"));
    }

    #[test]
    fn difficulty_changes_the_instruction_and_missing_context_is_marked() {
        let (_, easy) = course_clue_prompt("タンサク", "探索", "", "easy", &basic_ai());
        let (_, hard) = course_clue_prompt("タンサク", "探索", "", "hard", &basic_ai());
        assert!(easy.contains("易しい"));
        assert!(hard.contains("難しい"));
        assert!(easy.contains("周辺文章: （なし）"));
        let no_unit = CourseClueContext { unit_title: None, ..basic_ai() };
        let (system, _) = course_clue_prompt("タンサク", "探索", "", "normal", &no_unit);
        assert!(!system.contains("単元:"));
    }
}
