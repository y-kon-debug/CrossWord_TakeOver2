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
    fn test_non_pdf_file() {
        let result = extract_pdf_text(&PathBuf::from("test.txt"));
        assert!(result.is_err());
    }
}