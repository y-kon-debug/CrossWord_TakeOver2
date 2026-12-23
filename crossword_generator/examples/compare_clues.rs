//! 汎用のヒント文と、人工知能基礎向けのヒント文を、同じ語で作って比べる（確認用）。
//!
//! 実行（OPENAI_API_KEY を設定したターミナルで、crossword_generator フォルダから）:
//!   cargo run --release --example compare_clues
//! 結果は画面に出し、docs/clue-comparison.md にも書き出す。OpenAI API を語数×2回呼ぶ。

use std::fmt::Write as _;

use crossword_generator::{generate_course_jp_clue, generate_jp_clue, CourseClueContext};

const PROJECT: &str = "BasicAI2026";
/// サーバと同じく、語の前後この文字数を「周辺文章」にする（server/src/services/crossword_generation.rs）
const CONTEXT_RADIUS: usize = 75;
const DIFFICULTY: &str = "normal";

/// （単元名, 語, 読み）
const SAMPLES: &[(&str, &str, &str)] = &[
    ("イントロダクション：昨今の生成AIの話題から", "大規模言語モデル", "ダイキボゲンゴモデル"),
    ("イントロダクション：昨今の生成AIの話題から", "Hallucination", "ハルシネーション"),
    ("探索の基本", "状態空間", "ジョウタイクウカン"),
    ("探索の基本", "幅優先探索", "ハバユウセンタンサク"),
    ("探索の基本", "オープンリスト", "オープンリスト"),
];

/// サーバ（server/src/services/course_profiles.rs）と同じ科目の説明
const SUMMARY: &str = "大学の学部生向けの人工知能の入門講義。\
生成AIと言語モデルの話題から始め、人工知能の定義と歴史、合理的エージェント、\
状態空間の探索（深さ優先・幅優先、A*アルゴリズムなどのヒューリスティック探索）、\
ゲーム理論とゲーム木の探索（ミニマックス法・アルファベータ法・モンテカルロ木探索）、\
動的計画法、ベイズ推論、記号論理と定理証明・質問応答までを扱う。\
受講者は講義を聞き、講義資料で復習する学生。";

async fn page_text(title: &str) -> anyhow::Result<String> {
    let url = format!("https://scrapbox.io/api/pages/{}/{}/text", PROJECT, urlencode(title));
    Ok(reqwest::get(url).await?.error_for_status()?.text().await?)
}

fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{:02X}", b),
        })
        .collect()
}

/// 本文で最初に語が出てくる位置の前後を取り出す（見つからなければ空）
fn context_around(text: &str, term: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let needle: Vec<char> = term.chars().collect();
    let pos = (0..chars.len().saturating_sub(needle.len()))
        .find(|&i| chars[i..i + needle.len()] == needle[..]);
    match pos {
        Some(i) => {
            let start = i.saturating_sub(CONTEXT_RADIUS);
            let end = (i + needle.len() + CONTEXT_RADIUS).min(chars.len());
            chars[start..end].iter().collect::<String>().replace('\n', " ")
        }
        None => String::new(),
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if std::env::var("OPENAI_API_KEY").map(|k| k.trim().is_empty()).unwrap_or(true) {
        anyhow::bail!("OPENAI_API_KEY が設定されていません。サーバを起動するときと同じように設定してから実行してください");
    }
    let mut out = String::from("# ヒント文の比較（汎用 vs 人工知能基礎向け）\n\n");
    writeln!(out, "難易度: ふつう（{}）。同じ語・同じ周辺文章で、作り方だけを変えた。\n", DIFFICULTY)?;

    for (unit, term, reading) in SAMPLES {
        let text = page_text(unit).await.unwrap_or_default();
        let context = context_around(&text, term);
        let course = CourseClueContext {
            course_title: "人工知能基礎".into(),
            course_summary: SUMMARY.into(),
            unit_title: Some(unit.to_string()),
        };
        let (general, specific) = tokio::join!(
            generate_jp_clue(reading, term, &context, DIFFICULTY),
            generate_course_jp_clue(reading, term, &context, DIFFICULTY, &course),
        );
        let show = |r: anyhow::Result<String>| r.unwrap_or_else(|e| format!("（失敗: {}）", e));
        let (general, specific) = (show(general), show(specific));

        println!("■ {}（{}）", term, unit);
        println!("  汎用        : {}", general);
        println!("  人工知能基礎: {}\n", specific);

        writeln!(out, "## {}（読み: {}）\n", term, reading)?;
        writeln!(out, "- 単元: {}", unit)?;
        writeln!(out, "- 汎用: {}", general)?;
        writeln!(out, "- 人工知能基礎向け: {}", specific)?;
        writeln!(
            out,
            "- 周辺文章: {}\n",
            if context.is_empty() { "（資料に見つからず）".to_string() } else { context }
        )?;
    }

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/clue-comparison.md");
    std::fs::write(&path, out)?;
    println!("書き出し: {}", path.display());
    Ok(())
}
