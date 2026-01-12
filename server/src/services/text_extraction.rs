use anyhow::Result;
use futures::future::join_all;
use pdf_text_extractor::{extract_from_pdf, extract_from_url};

use crate::models::request::TempFile;

/// Extract text from multiple URLs and PDF files in parallel
pub async fn extract_texts_parallel(
    urls: Vec<String>,
    files: Vec<TempFile>,
) -> Result<String> {
    // TODO: Implement parallel text extraction
    // This is a placeholder that will be fully implemented shortly

    let mut extracted_texts = Vec::new();

    // Process URLs in parallel
    if !urls.is_empty() {
        let url_futures: Vec<_> = urls.iter()
            .map(|url| extract_from_url(url))
            .collect();

        let url_results = join_all(url_futures).await;

        for result in url_results {
            match result {
                Ok(text) => {
                    if !text.trim().is_empty() {
                        extracted_texts.push(text);
                    }
                }
                Err(e) => {
                    eprintln!("Warning: Failed to extract from URL: {}", e);
                    // Continue processing other sources
                }
            }
        }
    }

    // Process PDFs in parallel using blocking tasks
    if !files.is_empty() {
        let pdf_futures: Vec<_> = files.into_iter()
            .map(|file: TempFile| {
                tokio::task::spawn_blocking(move || {
                    let path = file.path().to_path_buf();
                    extract_from_pdf(&path)
                })
            })
            .collect();

        let pdf_results = futures::future::join_all(pdf_futures).await;

        for task_result in pdf_results {
            match task_result {
                Ok(pdf_result) => {
                    match pdf_result {
                        Ok(text) => {
                            if !text.trim().is_empty() {
                                extracted_texts.push(text);
                            }
                        }
                        Err(e) => {
                            eprintln!("Warning: Failed to extract from PDF: {}", e);
                            // Continue processing other sources
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Warning: PDF extraction task failed: {}", e);
                    // Continue processing other sources
                }
            }
        }
    }

    // Validate that we extracted some content
    if extracted_texts.is_empty() {
        return Err(crate::error::no_content_extracted_error());
    }

    // Combine all extracted texts
    let combined_text = extracted_texts.join("\n\n");

    Ok(combined_text)
}