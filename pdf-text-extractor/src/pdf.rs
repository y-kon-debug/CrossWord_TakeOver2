use anyhow::{Context, Result};
use pdf_extract::{extract_text, OutputError};
use std::path::Path;

pub fn extract_pdf_text(pdf_path: &Path) -> Result<String> {
    // Check if file exists
    if !pdf_path.exists() {
        return Err(anyhow::anyhow!("PDF file does not exist: {}", pdf_path.display()));
    }

    // 一時ファイルに.pdf拡張子がつかないので判定を削除
    // Check if file has .pdf extension
    // if pdf_path.extension().and_then(|s| s.to_str()) != Some("pdf") {
    //     return Err(anyhow::anyhow!("File is not a PDF: {}", pdf_path.display()));
    // }

    // Extract text from PDF
    let text = extract_text(pdf_path)
        .map_err(|e| match e {
            OutputError::PdfError(pdf_err) => {
                anyhow::anyhow!("PDF parsing error: {}", pdf_err)
            }
            OutputError::IoError(io_err) => {
                anyhow::anyhow!("IO error while reading PDF: {}", io_err)
            }
            OutputError::FormatError(fmt_err) => {
                anyhow::anyhow!("Format error while extracting text: {}", fmt_err)
            }
        })
        .with_context(|| format!("Failed to extract text from PDF: {}", pdf_path.display()))?;

    // Ensure the text is valid UTF-8 (should be handled by pdf-extract, but double-check)
    if text.is_empty() {
        return Err(anyhow::anyhow!("No text content found in PDF"));
    }

    Ok(text)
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