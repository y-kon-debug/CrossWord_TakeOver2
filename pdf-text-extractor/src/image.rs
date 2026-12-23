use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::env;
use std::path::Path;
use std::time::Duration;
use tokio::fs;

// Request structures for Google Cloud Vision API
#[derive(Serialize)]
struct VisionRequest {
    requests: Vec<AnnotateImageRequest>,
}

#[derive(Serialize)]
struct AnnotateImageRequest {
    image: ImageSource,
    features: Vec<Feature>,
}

#[derive(Serialize)]
struct ImageSource {
    content: String, // base64-encoded image data
}

#[derive(Serialize)]
struct Feature {
    #[serde(rename = "type")]
    feature_type: String, // "TEXT_DETECTION"
}

// Response structures for Google Cloud Vision API
#[derive(Deserialize)]
struct VisionResponse {
    responses: Vec<AnnotateImageResponse>,
}

#[derive(Deserialize)]
struct AnnotateImageResponse {
    #[serde(rename = "textAnnotations")]
    text_annotations: Option<Vec<TextAnnotation>>,
    error: Option<VisionError>,
}

#[derive(Deserialize)]
struct TextAnnotation {
    description: Option<String>,
}

#[derive(Deserialize)]
struct VisionError {
    code: Option<i32>,
    message: Option<String>,
}

/// Extract text from an image file using Google Cloud Vision API REST endpoint
pub async fn extract_image_text(image_path: &Path) -> Result<String> {
    // Step 1: Validate image file
    validate_image_file(image_path)?;

    // Step 2: Read and encode image file
    let image_data = read_and_encode_image(image_path)
        .await
        .with_context(|| format!("Failed to read image file: {}", image_path.display()))?;

    // Step 3: Create HTTP client
    let client = create_vision_client()
        .await
        .with_context(|| "Failed to create HTTP client")?;

    // Step 4: Perform OCR request
    let extracted_text = perform_ocr_request(&client, image_data)
        .await
        .with_context(|| "Failed to perform OCR request to Google Cloud Vision API")?;

    Ok(extracted_text)
}

/// Create an HTTP client for Vision API requests
async fn create_vision_client() -> Result<reqwest::Client> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .with_context(|| "Failed to create HTTP client")?;
    Ok(client)
}

/// Get API key from environment variable
fn get_api_key() -> Result<String> {
    env::var("GOOGLE_CLOUD_VISION_API_KEY")
        .with_context(|| "GOOGLE_CLOUD_VISION_API_KEY environment variable not set")
}

/// Read image file and encode as base64
async fn read_and_encode_image(image_path: &Path) -> Result<String> {
    let image_bytes = fs::read(image_path)
        .await
        .with_context(|| format!("Failed to read image file: {}", image_path.display()))?;

    if image_bytes.is_empty() {
        return Err(anyhow!("Image file is empty: {}", image_path.display()));
    }

    use base64::{engine::general_purpose::STANDARD, Engine as _};
    Ok(STANDARD.encode(image_bytes))
}

/// Perform OCR request to Google Cloud Vision API REST endpoint
async fn perform_ocr_request(
    client: &reqwest::Client,
    image_data: String,
) -> Result<String> {
    let api_key = get_api_key()?;
    let url = format!("https://vision.googleapis.com/v1/images:annotate?key={}", api_key);

    let request = VisionRequest {
        requests: vec![AnnotateImageRequest {
            image: ImageSource {
                content: image_data,
            },
            features: vec![Feature {
                feature_type: "TEXT_DETECTION".to_string(),
            }],
        }],
    };

    let response = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .with_context(|| "Vision API request failed")?;

    // Check HTTP status
    if !response.status().is_success() {
        let status = response.status();
        let error_text = response
            .text()
            .await
            .unwrap_or_else(|_| "Failed to read error response".to_string());

            // 追加: エラーログ出力
            eprintln!("VISION STATUS: {}", status);
            eprintln!("VISION ERROR BODY: {}", error_text);

            
        return Err(anyhow!(
            "Vision API returned status: {} - {}",
            status,
            error_text
        ));
    }

    let vision_response: VisionResponse = response
        .json()
        .await
        .with_context(|| "Failed to parse Vision API response")?;

    extract_text_from_response(vision_response)
}

/// Extract text from Vision API response
fn extract_text_from_response(response: VisionResponse) -> Result<String> {
    if let Some(first_response) = response.responses.first() {
        // Check for API errors first
        if let Some(error) = &first_response.error {
            return Err(anyhow!(
                "Vision API returned error: {} (code: {})",
                error.message.as_deref().unwrap_or("Unknown error"),
                error.code.unwrap_or(0)
            ));
        }

        // Extract text annotations
        if let Some(text_annotations) = &first_response.text_annotations {
            if let Some(first_annotation) = text_annotations.first() {
                if let Some(description) = &first_annotation.description {
                    let extracted_text = description.trim().to_string();
                    return Ok(extracted_text);
                }
            }
        }
    }

    // No text found in image
    Ok(String::new())
}

// ---- PDF の OCR（文字情報を取り出せない PDF 用） ----
//
// スライドを PDF に書き出したときなどに、文字が図形（アウトライン）や画像になっていたり、
// フォントに文字の対応表が無かったりすると、pdftotext では「•」などしか取れない。
// そのときは Google Cloud Vision の files:annotate で、ページを画像として読み取る。
// 1回の要求で読めるのは5ページまでなので、5ページずつ分けて送る。

/// 1回の要求で読めるページ数（Vision API の上限）
const OCR_PAGES_PER_REQUEST: usize = 5;
/// OCR するページ数の上限（Vision は1ページごとに課金されるため）
pub const MAX_OCR_PAGES: usize = 60;

#[derive(Serialize)]
struct FileRequest {
    requests: Vec<AnnotateFileRequest>,
}

#[derive(Serialize)]
struct AnnotateFileRequest {
    #[serde(rename = "inputConfig")]
    input_config: InputConfig,
    features: Vec<Feature>,
    pages: Vec<usize>,
}

#[derive(Serialize)]
struct InputConfig {
    content: String,
    #[serde(rename = "mimeType")]
    mime_type: String,
}

#[derive(Deserialize)]
struct FileResponse {
    responses: Vec<AnnotateFileResponse>,
}

#[derive(Deserialize)]
struct AnnotateFileResponse {
    #[serde(default)]
    responses: Vec<PageResponse>,
    #[serde(rename = "totalPages")]
    total_pages: Option<usize>,
    error: Option<VisionError>,
}

#[derive(Deserialize)]
struct PageResponse {
    #[serde(rename = "fullTextAnnotation")]
    full_text_annotation: Option<FullTextAnnotation>,
    error: Option<VisionError>,
}

#[derive(Deserialize)]
struct FullTextAnnotation {
    text: Option<String>,
}

/// ページ番号（1始まり）を5ページずつの組に分ける。上限 MAX_OCR_PAGES まで。
pub(crate) fn ocr_page_batches(total_pages: usize) -> Vec<Vec<usize>> {
    let pages: Vec<usize> = (1..=total_pages.clamp(1, MAX_OCR_PAGES)).collect();
    pages.chunks(OCR_PAGES_PER_REQUEST).map(|c| c.to_vec()).collect()
}

/// PDF を Google Cloud Vision で OCR し、ページ順につないだ文字列を返す。
/// `page_count` は pdftotext などで分かったページ数（分からなければ 1 以上の概数でよい）。
pub async fn extract_pdf_text_ocr(pdf_path: &Path, page_count: usize) -> Result<String> {
    let api_key = get_api_key()?;
    let bytes = fs::read(pdf_path)
        .await
        .with_context(|| format!("Failed to read PDF file: {}", pdf_path.display()))?;
    if bytes.is_empty() {
        return Err(anyhow!("PDF file is empty: {}", pdf_path.display()));
    }
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let content = STANDARD.encode(&bytes);

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .build()
        .with_context(|| "Failed to create HTTP client")?;
    let url = format!("https://vision.googleapis.com/v1/files:annotate?key={}", api_key);

    let batches = ocr_page_batches(page_count);
    println!(
        "[PDF診断] 文字情報が取れないため OCR で読み取ります（{}ページ、{}回に分けて送信）",
        batches.iter().map(|b| b.len()).sum::<usize>(),
        batches.len()
    );

    // 組ごとに並行して送り、受け取りはページ順に行う
    let handles: Vec<_> = batches
        .into_iter()
        .map(|pages| {
            let client = client.clone();
            let url = url.clone();
            let body = FileRequest {
                requests: vec![AnnotateFileRequest {
                    input_config: InputConfig { content: content.clone(), mime_type: "application/pdf".to_string() },
                    features: vec![Feature { feature_type: "DOCUMENT_TEXT_DETECTION".to_string() }],
                    pages,
                }],
            };
            tokio::spawn(async move {
                let response = client.post(&url).json(&body).send().await.with_context(|| "Vision API request failed")?;
                let status = response.status();
                if !status.is_success() {
                    let text = response.text().await.unwrap_or_default();
                    return Err(anyhow!("Vision API returned status: {} - {}", status, text));
                }
                let parsed: FileResponse =
                    response.json().await.with_context(|| "Failed to parse Vision API response")?;
                Ok::<_, anyhow::Error>(parsed)
            })
        })
        .collect();

    let mut texts = Vec::new();
    let mut errors = Vec::new();
    for handle in handles {
        let result = handle.await.map_err(|e| anyhow!("OCR task failed: {}", e)).and_then(|r| r);
        match result {
            Ok(parsed) => {
                for file in parsed.responses {
                    if let Some(e) = file.error {
                        errors.push(e.message.unwrap_or_default());
                        continue;
                    }
                    if let Some(total) = file.total_pages {
                        if total > MAX_OCR_PAGES {
                            println!("[PDF診断] {}ページのうち先頭{}ページだけを OCR しました", total, MAX_OCR_PAGES);
                        }
                    }
                    for page in file.responses {
                        if let Some(e) = page.error {
                            errors.push(e.message.unwrap_or_default());
                        } else if let Some(text) = page.full_text_annotation.and_then(|a| a.text) {
                            texts.push(text);
                        }
                    }
                }
            }
            Err(e) => errors.push(e.to_string()),
        }
    }

    let joined = texts.join("\n");
    println!(
        "[PDF診断] OCR 抽出文字数={} 失敗={}件{}",
        joined.trim().chars().count(),
        errors.len(),
        errors.first().map(|e| format!("（例: {}）", e)).unwrap_or_default()
    );
    if joined.trim().is_empty() {
        return Err(anyhow!(
            "PDF を OCR しても文字を読み取れませんでした{}",
            errors.first().map(|e| format!(": {}", e)).unwrap_or_default()
        ));
    }
    Ok(joined)
}

/// Validate image file exists and has supported format
fn validate_image_file(image_path: &Path) -> Result<()> {
    // Check if file exists
    if !image_path.exists() {
        return Err(anyhow!(
            "Image file does not exist: {}",
            image_path.display()
        ));
    }

    // Check if it's a file (not directory)
    if !image_path.is_file() {
        return Err(anyhow!(
            "Path is not a file: {}",
            image_path.display()
        ));
    }

    // Check MIME type
    let mime_type = mime_guess::from_path(image_path).first_or_octet_stream();
    if !is_supported_image_format(&mime_type.to_string()) {
        return Err(anyhow!(
            "Unsupported image format '{}' for file: {}",
            mime_type,
            image_path.display()
        ));
    }

    Ok(())
}

/// Check if the MIME type is supported by Google Cloud Vision API
fn is_supported_image_format(mime_type: &str) -> bool {
    matches!(
        mime_type,
        "image/jpeg"
            | "image/jpg"
            | "image/png"
            | "image/gif"
            | "image/bmp"
            | "image/webp"
            | "image/tiff"
            | "image/x-icon"
            | "application/pdf"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_is_supported_image_format() {
        assert!(is_supported_image_format("image/jpeg"));
        assert!(is_supported_image_format("image/png"));
        assert!(is_supported_image_format("image/gif"));
        assert!(is_supported_image_format("image/bmp"));
        assert!(is_supported_image_format("image/webp"));
        assert!(is_supported_image_format("image/tiff"));
        assert!(is_supported_image_format("application/pdf"));

        assert!(!is_supported_image_format("text/plain"));
        assert!(!is_supported_image_format("application/json"));
    }

    #[test]
    fn test_validate_image_file_non_existent() {
        let non_existent_path = PathBuf::from("/path/does/not/exist.jpg");
        let result = validate_image_file(&non_existent_path);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("does not exist"));
    }

    #[tokio::test]
    async fn test_read_and_encode_image_non_existent() {
        let non_existent_path = PathBuf::from("/path/does/not/exist.jpg");
        let result = read_and_encode_image(&non_existent_path).await;
        assert!(result.is_err());
    }

    #[test]
    fn test_get_api_key_not_set() {
        // テスト用に環境変数を一時的にunset
        std::env::remove_var("GOOGLE_CLOUD_VISION_API_KEY");
        let result = get_api_key();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("environment variable not set"));
    }
}
#[cfg(test)]
mod ocr_tests {
    use super::*;

    #[test]
    fn pages_are_sent_five_at_a_time_up_to_the_limit() {
        assert_eq!(ocr_page_batches(1), vec![vec![1]]);
        assert_eq!(ocr_page_batches(7), vec![vec![1, 2, 3, 4, 5], vec![6, 7]]);
        let many = ocr_page_batches(200);
        assert_eq!(many.iter().map(|b| b.len()).sum::<usize>(), MAX_OCR_PAGES);
        assert!(many.iter().all(|b| b.len() <= 5));
        assert_eq!(ocr_page_batches(0), vec![vec![1]]);
    }
}
