//! Text file extraction module
//!
//! This module provides functionality to extract text content from text files.
//! Since the MIME type is guaranteed to be text/*, this module handles plain text file reading.

use anyhow::{Context, Result};
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Extract text content from a text file.
///
/// This function reads the entire content of a text file and returns it as a String.
/// It handles different text encodings by attempting UTF-8 decoding first, and falls back
/// to lossy UTF-8 conversion if needed.
///
/// # Arguments
///
/// * `text_path` - Path to the text file to read from
///
/// # Returns
///
/// * `Result<String>` - The complete text content of the file, or an error if reading fails
///
/// # Errors
///
/// This function will return an error if:
/// - The file cannot be opened (doesn't exist, permission denied, etc.)
/// - An I/O error occurs while reading the file
///
/// # Examples
///
/// ```no_run
/// use std::path::Path;
/// use pdf_text_extractor::text::extract_text_content;
///
/// let content = extract_text_content(Path::new("document.txt"))?;
/// println!("Content: {}", content);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn extract_text_content(text_path: &Path) -> Result<String> {
    // Open the file
    let mut file = File::open(text_path)
        .with_context(|| format!("Failed to open text file: {}", text_path.display()))?;

    // Read all content as bytes first
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)
        .with_context(|| format!("Failed to read from text file: {}", text_path.display()))?;

    // Try to convert to UTF-8 string
    // First attempt strict UTF-8 conversion
    match String::from_utf8(buffer) {
        Ok(text) => Ok(text),
        Err(utf8_error) => {
            // Fall back to lossy conversion for files with encoding issues
            let text = String::from_utf8_lossy(&utf8_error.into_bytes()).into_owned();
            Ok(text)
        }
    }
}
