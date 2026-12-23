use anyhow::Result;
use futures::future::join_all;
use pdf_text_extractor::{extract_from_image, extract_from_pdf_auto, extract_from_text_file, extract_from_url};
use mime_guess::mime;

use crate::models::request::TempFile;

/// Extract text from multiple URLs, PDF files, and images in parallel
pub async fn extract_texts_parallel(
    urls: Vec<String>,
    files: Vec<TempFile>,
) -> Result<Vec<String>> {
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

    // Process files in parallel (PDFs and images)
    if !files.is_empty() {
        // Classify files by type
        let mut pdf_files = Vec::new();
        let mut image_files = Vec::new();
        let mut texts = Vec::new();

        for file in files {
            let path = file.path();
            let mime_type = mime_guess::from_path(path).first_or_octet_stream();

            match mime_type.type_() {
                mime::APPLICATION if mime_type.subtype() == "pdf" => {
                    pdf_files.push(file);
                }
                mime::IMAGE => {
                    image_files.push(file);
                }
                mime::TEXT => {
                    texts.push(file);
                }
                _ => {
                    eprintln!(
                        "Warning: Unsupported file format '{}' for file: {}",
                        mime_type,
                        path.display()
                    );
                    // Continue processing other files
                }
            }
        }

        // Process PDFs in parallel. 文字が取れない PDF（スライドの文字が図形・画像のもの）は
        // extract_from_pdf_auto の中で OCR に切り替える。
        let pdf_futures: Vec<_> = pdf_files.into_iter()
            .map(|file: TempFile| {
                tokio::spawn(async move {
                    let path = file.path().to_path_buf();
                    // file（一時ファイル）はこの中で持ち続け、読み終わるまで消さない
                    let result = extract_from_pdf_auto(&path).await;
                    drop(file);
                    result
                })
            })
            .collect();

        // Process images in parallel using async tasks
        let image_futures: Vec<_> = image_files.into_iter()
            .map(|file: TempFile| async move {
                let path = file.path().to_path_buf();
                extract_from_image(&path).await
            })
            .collect();

        let texts_futures: Vec<_> = texts.into_iter()
            .map(|file| async move { 
                let path = file.path().to_path_buf();
                extract_from_text_file(&path)
            })
            .collect();

        // Wait for both PDF and image processing to complete
        let (pdf_results, image_results, texts_results) = tokio::join!(
            futures::future::join_all(pdf_futures),
            futures::future::join_all(image_futures),
            futures::future::join_all(texts_futures)
        );

        // Process PDF results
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

        // Process image results
        for image_result in image_results {
            match image_result {
                Ok(text) => {
                    if !text.trim().is_empty() {
                        extracted_texts.push(text);
                    }
                }
                Err(e) => {
                    eprintln!("Warning: Failed to extract from image: {}", e);
                    // Continue processing other sources
                }
            }
        }

        for text_result in texts_results {
            match text_result {
                Ok(text) => {
                    if !text.trim().is_empty() {
                        extracted_texts.push(text);
                    }
                }
                Err(e) => {
                    eprintln!("Warning: Failed to extract from image: {}", e);
                    // Continue processing other sources
                }
            }
        }
    }

    if extracted_texts.is_empty() {
        Err(crate::error::no_content_extracted_error())
    } else {
        Ok(extracted_texts)
    }
}