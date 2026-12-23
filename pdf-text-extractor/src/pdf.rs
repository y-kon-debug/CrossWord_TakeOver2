use anyhow::{anyhow, Result};
use std::path::Path;
use std::process::Command;

pub fn extract_pdf_text(pdf_path: &Path) -> Result<String> {
    // Check if file exists
    if !pdf_path.exists() {
        return Err(anyhow::anyhow!("PDF file does not exist: {}", pdf_path.display()));
    }

    let text = pdf_to_text(pdf_path)?;

    // 空白・改ページ記号(\f)だけの場合も「中身なし」として扱う。
    // （文字情報を持たない画像ベースのPDFなどでは pdftotext がこうした出力を返すため、
    //  従来の is_empty() だと素通りしてしまい、原因不明の生成失敗につながっていた）
    if text.trim().is_empty() {
        return Err(anyhow::anyhow!(
            "PDFから抽出できるテキストがありませんでした（画像ベースのPDF、または日本語フォント非対応の可能性）"
        ));
    }

    Ok(text)
}

/// pdftotext の出力のページ数（ページの区切りの改ページ記号 \f を数える）。
pub fn page_count(text: &str) -> usize {
    text.matches('\u{c}').count().max(1)
}

/// 意味のある文字（漢字・かな・英数字）の数。「•」や空白、記号は数えない。
pub fn meaningful_chars(text: &str) -> usize {
    text.chars().filter(|c| c.is_alphanumeric()).count()
}

/// 取り出した文字が少なすぎて、OCR で読み直したほうがよいか。
/// 1ページあたり平均20文字に満たない（または全体で50文字未満）なら、
/// 文字が図形・画像になっている PDF とみなす。
pub fn needs_ocr(text: &str) -> bool {
    let need = (page_count(text) * 20).max(50);
    meaningful_chars(text) < need
}

/// pdftotext で取り出した生の文字列（中身が空でもエラーにしない）。OCR 要否の判定用。
pub fn pdf_raw_text(pdf_path: &Path) -> Result<String> {
    if !pdf_path.exists() {
        return Err(anyhow::anyhow!("PDF file does not exist: {}", pdf_path.display()));
    }
    pdf_to_text(pdf_path)
}

fn pdf_to_text(path: &Path) -> Result<String> {
    // 使用する pdftotext のパスは環境変数 PDFTOTEXT_PATH で上書きできる。
    // Git同梱の xpdf 版(日本語非対応)ではなく poppler 版を使いたい場合などに、
    // poppler の pdftotext(.exe) の絶対パスを指定する。未設定なら PATH 上の "pdftotext"。
    let pdftotext = std::env::var("PDFTOTEXT_PATH").unwrap_or_else(|_| "pdftotext".to_string());

    let output = Command::new(&pdftotext)
        .arg("-enc")
        .arg("UTF-8")
        .arg(path)
        .arg("-")
        .output()
        .map_err(|e| anyhow!(
            "pdftotextの起動に失敗しました（インストール状況とPATH、PDFTOTEXT_PATHを確認してください）: {}", e
        ))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    // 診断ログ: pdftotextの終了コード・抽出文字数・stderr・冒頭サンプルを出す
    let sample: String = stdout.trim().chars().take(120).collect();
    println!(
        "[PDF診断] pdftotext status={:?} 抽出文字数={} stderr={:?}",
        output.status.code(),
        stdout.trim().chars().count(),
        stderr.trim()
    );
    println!("[PDF診断] 抽出テキスト冒頭: {:?}", sample);

    if !output.status.success() {
        return Err(anyhow!("pdftotextがエラー終了しました: {}", stderr.trim()));
    }

    Ok(stdout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_nonexistent_file() {
        let result = extract_pdf_text(&PathBuf::from("nonexistent.pdf"));
        assert!(result.is_err());
    }

    #[test]
    fn detects_pdf_without_real_text() {
        // 実際に起きた例: スライド PDF から「•」と改ページだけが取れた
        let bullets = "•\r\n•\r\n•\r\n\u{c}•\r\n•\r\n\u{c}•\r\n\u{c}";
        assert_eq!(page_count(bullets), 3);
        assert_eq!(meaningful_chars(bullets), 0);
        assert!(needs_ocr(bullets));
        // 普通に文字が取れた PDF は OCR しない
        let normal = "人工知能とは、知的な振る舞いをする機械を作る研究分野である。探索や推論、学習を扱う。\u{c}".repeat(2);
        assert!(!needs_ocr(&normal));
        // 空白だけでも OCR 対象
        assert!(needs_ocr("  \r\n\u{c}"));
    }

    #[test]
    fn test_non_pdf_file() {
        let result = extract_pdf_text(&PathBuf::from("test.txt"));
        assert!(result.is_err());
    }
}