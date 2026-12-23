//! PDF Text Extractor Library
//!
//! A library for extracting text from PDF files, web pages, and images, with formatting optimized for Japanese text processing.
//!
//! # Examples
//!
//! ## Extract from PDF
//!
//! ```no_run
//! use std::path::Path;
//! use pdf_text_extractor::extract_from_pdf;
//!
//! let result = extract_from_pdf(Path::new("sample.pdf")).unwrap();
//! println!("{}", result);
//! ```
//!
//! ## Extract from Web URL (async)
//!
//! ```no_run
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! use pdf_text_extractor::extract_from_url;
//!
//! let result = extract_from_url("https://example.com").await?;
//! println!("{}", result);
//! # Ok(())
//! # }
//! ```
//!
//! ## Extract from Image using Google Cloud Vision API (async)
//!
//! ```no_run
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! use std::path::Path;
//! use pdf_text_extractor::extract_from_image;
//!
//! let result = extract_from_image(Path::new("document.jpg")).await?;
//! println!("{}", result);
//! # Ok(())
//! # }
//! ```
//!
//! ## Extract from Text File
//!
//! ```no_run
//! use std::path::Path;
//! use pdf_text_extractor::extract_from_text_file;
//!
//! let result = extract_from_text_file(Path::new("document.txt")).unwrap();
//! println!("{}", result);
//! ```

use anyhow::Result;
use std::path::Path;

pub mod pdf;
pub mod web;
pub mod formatter;
pub mod image;
pub mod text;

// Re-export commonly used functions
pub use pdf::extract_pdf_text;
pub use formatter::format_text;
pub use web::extract_from_url;
pub use image::extract_image_text;
pub use text::extract_text_content;

/// Extract text from a PDF file.
///
/// This function extracts and formats text from a PDF file, providing ready-to-use text output.
/// The formatting process handles Japanese text processing and common PDF artifacts.
///
/// # Arguments
///
/// * `pdf_path` - Path to the PDF file to extract text from
///
/// # Returns
///
/// * `Result<String>` - Clean, formatted text extracted from the PDF, or an error if extraction fails
///
/// # Examples
///
/// ```no_run
/// use std::path::Path;
/// use pdf_text_extractor::extract_from_pdf;
///
/// let result = extract_from_pdf(Path::new("document.pdf"))?;
/// println!("{}", result);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn extract_from_pdf(pdf_path: &Path) -> Result<String> {
    let extracted_text = pdf::extract_pdf_text(pdf_path)?;
    let formatted_text = format_text(&extracted_text);
    Ok(formatted_text)
}

/// PDF から文字を取り出す。まず pdftotext で取り出し、文字がほとんど取れなかったとき
/// （スライドの文字が図形・画像になっている PDF など）は Google Cloud Vision の OCR で読み直す。
///
/// OCR には環境変数 `GOOGLE_CLOUD_VISION_API_KEY` が必要（1ページごとに課金される）。
/// キーが無い・OCR に失敗したときは、pdftotext で取れた分だけで続ける（それも無ければエラー）。
pub async fn extract_from_pdf_auto(pdf_path: &Path) -> Result<String> {
    let path = pdf_path.to_path_buf();
    let raw = tokio::task::spawn_blocking(move || pdf::pdf_raw_text(&path))
        .await
        .map_err(|e| anyhow::anyhow!("PDF extraction task failed: {}", e))??;

    if !pdf::needs_ocr(&raw) {
        return Ok(format_text(&raw));
    }

    // OCR できなかったとき: pdftotext で少しでも取れていればそれで続け、無ければ理由付きのエラーにする
    let fallback = |reason: &str| {
        if pdf::meaningful_chars(&raw) > 0 {
            Ok(format_text(&raw))
        } else {
            Err(anyhow::anyhow!(
                "PDFから文字を取り出せませんでした（文字が画像や図形になっているPDFです）。{}",
                reason
            ))
        }
    };

    if std::env::var("GOOGLE_CLOUD_VISION_API_KEY").map(|k| k.trim().is_empty()).unwrap_or(true) {
        println!("[PDF診断] 文字がほとんど取れませんでしたが、GOOGLE_CLOUD_VISION_API_KEY が無いため OCR できません");
        return fallback("OCR で読むには GOOGLE_CLOUD_VISION_API_KEY の設定が必要です");
    }

    match image::extract_pdf_text_ocr(pdf_path, pdf::page_count(&raw)).await {
        Ok(text) => Ok(format_text(&text)),
        Err(e) => {
            eprintln!("Warning: PDF の OCR に失敗しました: {}", e);
            let reason = if e.to_string().contains("403") {
                "OCR（Google Cloud Vision）が API キーを拒否しました。キーの API 制限・Vision API の有効化・請求先の設定を確認してください"
            } else {
                "OCR（Google Cloud Vision）での読み取りにも失敗しました"
            };
            fallback(reason)
        }
    }
}

/// Extract text from an image file using Google Cloud Vision API.
///
/// This function extracts and formats text from an image file using Google Cloud Vision API REST endpoint.
/// The formatting process applies the same Japanese text processing as other extraction methods.
/// Requires Google Cloud API key to be configured via environment variable.
///
/// # Arguments
///
/// * `image_path` - Path to the image file to extract text from
///
/// # Returns
///
/// * `Result<String>` - Clean, formatted text extracted from the image, or an error if extraction fails
///
/// # Environment Variables
///
/// This function requires Google Cloud API key to be configured:
/// * `GOOGLE_CLOUD_VISION_API_KEY` - Google Cloud Vision API key
///
/// # Supported Formats
///
/// * JPEG, PNG, GIF, BMP, WebP, TIFF, PDF
///
/// # Examples
///
/// ```no_run
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// use std::path::Path;
/// use pdf_text_extractor::extract_from_image;
///
/// let result = extract_from_image(Path::new("document.jpg")).await?;
/// println!("{}", result);
/// # Ok(())
/// # }
/// ```
pub async fn extract_from_image(image_path: &Path) -> Result<String> {
    let extracted_text = image::extract_image_text(image_path).await?;
    let formatted_text = format_text(&extracted_text);
    Ok(formatted_text)
}

/// Extract text from a text file.
///
/// This function reads and formats text from a text file (with text/* MIME type).
/// The formatting process applies the same Japanese text processing as other extraction methods.
///
/// # Arguments
///
/// * `text_path` - Path to the text file to extract text from
///
/// # Returns
///
/// * `Result<String>` - Clean, formatted text extracted from the file, or an error if extraction fails
///
/// # Supported Formats
///
/// * Any file with text/* MIME type (plain text, markdown, etc.)
///
/// # Examples
///
/// ```no_run
/// use std::path::Path;
/// use pdf_text_extractor::extract_from_text_file;
///
/// let result = extract_from_text_file(Path::new("document.txt"))?;
/// println!("{}", result);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn extract_from_text_file(text_path: &Path) -> Result<String> {
    let extracted_text = text::extract_text_content(text_path)?;
    let formatted_text = format_text(&extracted_text);
    Ok(formatted_text)
}