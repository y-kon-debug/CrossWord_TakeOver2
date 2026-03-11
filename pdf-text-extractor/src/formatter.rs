use regex::Regex;
use html_escape::decode_html_entities;

pub fn format_text(text: &str) -> String {
    let mut formatted = text.to_string();

    // Sanitize HTML tags, CSS, and entities first
    formatted = sanitize_html(&formatted);

    // Remove excessive whitespace while preserving paragraph structure
    formatted = remove_excessive_whitespace(&formatted);

    // Normalize line breaks
    formatted = normalize_line_breaks(&formatted);

    // Remove unwanted line breaks in Japanese text
    formatted = fix_japanese_line_breaks(&formatted);

    // Clean up Japanese text specific issues
    formatted = clean_japanese_text(&formatted);

    // Ensure UTF-8 encoding and remove invalid characters
    formatted = ensure_utf8(&formatted);

    formatted = remove_linebreaks(&formatted);

    formatted
}

fn remove_linebreaks(text: &str) -> String {
    text.replace("\n", "")
}

/// Sanitize HTML content by removing tags, CSS, and decoding entities
fn sanitize_html(text: &str) -> String {
    let mut result = text.to_string();

    // Decode HTML entities (&amp; -> &, &lt; -> <, etc.)
    result = decode_html_entities(&result).to_string();

    // Remove any remaining HTML tags (in case they weren't caught by scraper)
    let html_tag_regex = Regex::new(r"<[^>]*>").unwrap();
    result = html_tag_regex.replace_all(&result, "").to_string();

    // Remove CSS-like patterns that might have been extracted as text
    let css_patterns = [
        r"display\s*:\s*[^;]+;?",
        r"color\s*:\s*[^;]+;?",
        r"font-size\s*:\s*[^;]+;?",
        r"font-family\s*:\s*[^;]+;?",
        r"margin\s*:\s*[^;]+;?",
        r"padding\s*:\s*[^;]+;?",
        r"background\s*:\s*[^;]+;?",
        r"width\s*:\s*[^;]+;?",
        r"height\s*:\s*[^;]+;?",
        r"position\s*:\s*[^;]+;?",
        r"float\s*:\s*[^;]+;?",
        r"text-align\s*:\s*[^;]+;?",
    ];

    for pattern in &css_patterns {
        let regex = Regex::new(pattern).unwrap();
        result = regex.replace_all(&result, "").to_string();
    }

    // Remove JavaScript-like patterns
    let js_patterns = [
        r"function\s+\w+\s*\([^)]*\)\s*\{[^}]*\}",
        r"var\s+\w+\s*=\s*[^;]+;",
        r"let\s+\w+\s*=\s*[^;]+;",
        r"const\s+\w+\s*=\s*[^;]+;",
        r"console\.log\([^)]*\);?",
        r"document\.getElementById\([^)]*\);?",
        r"addEventListener\([^)]*\);?",
        r"alert\([^)]*\);?",
        r"confirm\([^)]*\);?",
        r"prompt\([^)]*\);?",
        r"\.\w+\([^)]*\);?", // General method calls that might be JS
    ];

    for pattern in &js_patterns {
        let regex = Regex::new(pattern).unwrap();
        result = regex.replace_all(&result, "").to_string();
    }

    // Remove common web artifacts
    result = result.replace("&nbsp;", " "); // Non-breaking space
    result = result.replace("&copy;", "©"); // Copyright symbol
    result = result.replace("&trade;", "™"); // Trademark
    result = result.replace("&reg;", "®"); // Registered trademark

    // Remove CSS selectors and rules that might leak through
    let css_selector_regex = Regex::new(r"\.[a-zA-Z][\w-]*\s*\{[^}]*\}").unwrap();
    result = css_selector_regex.replace_all(&result, "").to_string();

    let id_selector_regex = Regex::new(r"#[a-zA-Z][\w-]*\s*\{[^}]*\}").unwrap();
    result = id_selector_regex.replace_all(&result, "").to_string();

    // Remove inline style attributes content (style="...")
    let style_attr_regex = Regex::new(r#"style\s*=\s*["'][^"']*["']"#).unwrap();
    result = style_attr_regex.replace_all(&result, "").to_string();

    // Remove HTML comments that might remain
    let comment_regex = Regex::new(r"<!--.*?-->").unwrap();
    result = comment_regex.replace_all(&result, "").to_string();

    // Remove orphaned CSS/JS artifacts like "px", "em", "rem" when standing alone
    let unit_regex = Regex::new(r"\b\d+(?:px|em|rem|%|pt|pc|in|cm|mm|ex|ch|vh|vw|vmin|vmax)\b").unwrap();
    result = unit_regex.replace_all(&result, "").to_string();

    result
}

fn remove_excessive_whitespace(text: &str) -> String {
    // Replace multiple spaces with single space, but preserve intentional spacing
    let space_regex = Regex::new(r"[ \t]+").unwrap();
    space_regex.replace_all(text, " ").to_string()
}

fn normalize_line_breaks(text: &str) -> String {
    let mut result = text.to_string();

    // Convert Windows/Mac line endings to Unix
    result = result.replace("\r\n", "\n").replace("\r", "\n");

    // Remove excessive blank lines (more than 2 consecutive newlines)
    let newline_regex = Regex::new(r"\n{3,}").unwrap();
    result = newline_regex.replace_all(&result, "\n\n").to_string();

    result
}

fn fix_japanese_line_breaks(text: &str) -> String {
    let mut result = text.to_string();

    // 日本語文字+改行+日本語文字 のパターンを見つけて改行を削除
    let line_break_regex = Regex::new(r"([\u{3040}-\u{309F}\u{30A0}-\u{30FF}\u{4E00}-\u{9FAF}\u{3400}-\u{4DBF}])\n([\u{3040}-\u{309F}\u{30A0}-\u{30FF}\u{4E00}-\u{9FAF}\u{3400}-\u{4DBF}])").unwrap();
    result = line_break_regex.replace_all(&result, "$1$2").to_string();

    // 英数字+改行+英数字 で単語が分割されている場合も結合
    let word_break_regex = Regex::new(r"([a-zA-Z0-9])\n([a-zA-Z0-9])").unwrap();
    result = word_break_regex.replace_all(&result, "$1$2").to_string();

    // ただし、句読点の後の改行は段落の区切りとして保持
    // 。、！？の後の改行は保持する
    let sentence_end_regex = Regex::new(r"([。、！？])\n").unwrap();
    result = sentence_end_regex.replace_all(&result, "$1\n").to_string();

    result
}

fn clean_japanese_text(text: &str) -> String {
    let mut result = text.to_string();

    result = result.replace('\u{200B}', ""); // Zero-width space
    result = result.replace('\u{FEFF}', ""); // Byte order mark
    result = result.replace('\u{00A0}', " "); // Non-breaking space -> regular space

    // Clean up common PDF artifacts
    result = result.replace("�", ""); // Replacement character (invalid UTF-8)

    result
}

fn ensure_utf8(text: &str) -> String {
    // The text should already be valid UTF-8 coming from Rust strings,
    // but this function can be extended to handle specific encoding issues
    // if they arise with Japanese text

    // For now, just trim whitespace at the beginning and end
    text.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remove_excessive_whitespace() {
        let input = "これは    テスト   です。";
        let expected = "これは テスト です。";
        assert_eq!(remove_excessive_whitespace(input), expected);
    }

    #[test]
    fn test_normalize_line_breaks() {
        let input = "行1\r\n行2\r行3\n\n\n\n行4";
        let expected = "行1\n行2\n行3\n\n行4";
        assert_eq!(normalize_line_breaks(input), expected);
    }

    #[test]
    fn test_clean_japanese_text() {
        let input = "日本語\u{200B}テスト\u{FEFF}文字列";
        let expected = "日本語テスト文字列";
        assert_eq!(clean_japanese_text(input), expected);
    }

    #[test]
    fn test_fix_japanese_line_breaks() {
        let input = "これは\nテスト\nです。\n次の文です。";
        let expected = "これはテストです。\n次の文です。";
        assert_eq!(fix_japanese_line_breaks(input), expected);
    }

    #[test]
    fn test_fix_word_breaks() {
        let input = "hello\nworld test\ncase";
        let expected = "helloworld testcase";
        assert_eq!(fix_japanese_line_breaks(input), expected);
    }

    #[test]
    fn shakespeare_01() {
        let input = "To be, \nor not to be,      that is the\n question.";
        let expected = "To be, or not to be, that is the question.";
        assert_eq!(format_text(input), expected);
    }

    #[test]
    fn test_sanitize_html_entities() {
        let input = "これは&amp;テスト&lt;です&gt;&quot;引用符&quot;";
        let result = sanitize_html(input);
        assert!(result.contains("これは&テスト"));
        assert!(result.contains("\"引用符\""));
    }

    #[test]
    fn test_sanitize_html_tags() {
        let input = "これは<div>テスト</div>です<br><span>内容</span>";
        let expected = "これはテストです内容";
        assert_eq!(sanitize_html(input), expected);
    }

    #[test]
    fn test_sanitize_css_patterns() {
        let input = "テキスト color: red; display: block; font-size: 14px; その他のテキスト";
        let result = sanitize_html(input);
        // CSS patterns should be removed, result should contain main text
        assert!(result.contains("テキスト"));
        assert!(result.contains("その他のテキスト"));
        assert!(!result.contains("color: red"));
        assert!(!result.contains("display: block"));
        assert!(!result.contains("font-size: 14px"));
    }

    #[test]
    fn test_sanitize_javascript_patterns() {
        let input = "テキスト function test() { console.log('hello'); } その他";
        let expected = "テキスト  その他";
        assert_eq!(sanitize_html(input), expected);
    }

    #[test]
    fn test_sanitize_complete_html() {
        let input = r#"
            <div style="color: red;">
                サンプル&amp;テキスト<br>
                <script>console.log('test');</script>
                &lt;重要な内容&gt;
                font-size: 16px;
            </div>
        "#;
        let result = sanitize_html(input);
        // Should contain main text content
        assert!(result.contains("サンプル&テキスト"));
        // Should not contain HTML tags, scripts, or CSS
        assert!(!result.contains("<div"));
        assert!(!result.contains("console.log"));
        assert!(!result.contains("font-size"));
    }

    #[test]
    fn test_format_text_with_html() {
        let input = r#"
            <p>これは&amp;テスト<br>です。</p>
            <style>body { color: blue; }</style>
            <script>alert('hello');</script>
            次の段落&lt;です&gt;。
        "#;
        let result = format_text(input);
        // Should contain main text content without HTML/CSS/JS
        assert!(result.contains("これは&テストです"));
        assert!(result.contains("次の段落"));
        // Should not contain HTML tags, CSS, or JS
        assert!(!result.contains("<p>"));
        assert!(!result.contains("<style>"));
        assert!(!result.contains("<script>"));
        assert!(!result.contains("color: blue"));
        assert!(!result.contains("alert"));
    }
}