//! PDF Text Extractor Library
//!
//! A simple library for extracting text from PDF files and formatting it for Japanese text processing.
//!
//! # Examples
//!
//! ```no_run
//! use std::path::Path;
//! use pdf_text_extractor::extract_from_pdf;
//!
//! let result = extract_from_pdf(Path::new("sample.pdf")).unwrap();
//! println!("{}", result);
//! ```

use anyhow::Result;
use std::path::Path;

pub mod extractor;
pub mod formatter;

// Re-export commonly used functions
pub use extractor::extract_pdf_text;
pub use formatter::format_text;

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
    let extracted_text = extract_pdf_text(pdf_path)?;
    let formatted_text = format_text(&extracted_text);
    Ok(formatted_text)
}