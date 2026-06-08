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