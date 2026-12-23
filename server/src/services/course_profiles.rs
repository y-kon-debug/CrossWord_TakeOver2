//! 科目コースごとのヒント文用の情報。
//!
//! 単元のパズル（lecture_id が「コースID:単元」の形で送られてくる）だけに使う。
//! 自由生成（lecture_id なし）や、ここに無い科目は汎用のヒント文のまま。
//! 内容はサーバ側に置く（画面から送られた文をプロンプトに入れないため）。

use crossword_generator::CourseClueContext;

/// lecture_id（例: "basicai2026:search-basics"）の科目に合わせたヒント文の情報。知らない科目なら None。
pub fn clue_context_for(lecture_id: Option<&str>, unit_title: Option<&str>) -> Option<CourseClueContext> {
    let course_id = lecture_id?.split(':').next()?;
    let (course_title, course_summary) = match course_id {
        "basicai2026" => (
            "人工知能基礎",
            "大学の学部生向けの人工知能の入門講義。\
生成AIと言語モデルの話題から始め、人工知能の定義と歴史、合理的エージェント、\
状態空間の探索（深さ優先・幅優先、A*アルゴリズムなどのヒューリスティック探索）、\
ゲーム理論とゲーム木の探索（ミニマックス法・アルファベータ法・モンテカルロ木探索）、\
動的計画法、ベイズ推論、記号論理と定理証明・質問応答までを扱う。\
受講者は講義を聞き、講義資料で復習する学生。",
        ),
        _ => return None,
    };
    Some(CourseClueContext {
        course_title: course_title.to_string(),
        course_summary: course_summary.to_string(),
        unit_title: unit_title.map(str::to_string).filter(|t| !t.trim().is_empty()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_course_units_get_the_course_context() {
        let ctx = clue_context_for(Some("basicai2026:search-basics"), Some("探索の基本")).unwrap();
        assert_eq!(ctx.course_title, "人工知能基礎");
        assert_eq!(ctx.unit_title.as_deref(), Some("探索の基本"));
    }

    #[test]
    fn free_generation_and_unknown_courses_use_the_general_clues() {
        assert!(clue_context_for(None, Some("何かのページ")).is_none());
        assert!(clue_context_for(Some("othercourse:unit"), None).is_none());
        assert!(clue_context_for(Some("lec-generated-123"), None).is_none());
    }
}
