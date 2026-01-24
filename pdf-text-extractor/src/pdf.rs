use anyhow::{anyhow, Result};
use std::path::Path;
use std::process::Command;

pub fn extract_pdf_text(pdf_path: &Path) -> Result<String> {
    // Check if file exists
    if !pdf_path.exists() {
        return Err(anyhow::anyhow!("PDF file does not exist: {}", pdf_path.display()));
    }

    let text = pdf_to_text(pdf_path)?;

    // Ensure the text is valid UTF-8 (should be handled by pdf-extract, but double-check)
    if text.is_empty() {
        return Err(anyhow::anyhow!("No text content found in PDF"));
    }

    Ok(text)
}

fn pdf_to_text(path: &Path) -> Result<String> {
    return match Command::new("pdftotext").arg(path).arg("-").output() {
        Ok(stdoutput) => {
            Ok(String::from_utf8_lossy(&stdoutput.stdout).to_string())
        },
        Err(e) => {
            Err(anyhow!{"Failed to extract text from pdf: {}", e})
        }
    }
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