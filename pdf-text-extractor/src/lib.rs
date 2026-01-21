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