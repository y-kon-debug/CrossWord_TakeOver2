use regex::Regex;

pub fn format_text(text: &str) -> String {
    let mut formatted = text.to_string();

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
}