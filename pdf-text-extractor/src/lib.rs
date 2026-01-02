//! PDF Text Extractor Library
//!
//! A simple library for extracting text from PDF files and web pages, with formatting optimized for Japanese text processing.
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

use anyhow::Result;
use std::path::Path;

pub mod pdf;
pub mod web;
pub mod formatter;

// Re-export commonly used functions
pub use pdf::extract_pdf_text;
pub use formatter::format_text;
pub use web::extract_from_url;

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