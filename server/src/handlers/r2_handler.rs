use anyhow::{anyhow, Result};
use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use uuid::Uuid;

use crate::{
    error::error_to_response,
    handlers::crossword::AppState,
    models::request::{
        GenerateUploadUrlsRequest, GenerateUploadUrlsResponse,
        UploadUrlResponse, validate_upload_request, FileUploadInfo
    },
    services::r2_client::{R2Client, FileUploadRequest},
};

/// Handler for generating presigned upload URLs for R2
/// POST /generate-upload-urls
#[axum::debug_handler]
pub async fn generate_upload_urls_handler(
    State(app_state): State<AppState>,
    Json(request): Json<GenerateUploadUrlsRequest>,
) -> Result<Json<GenerateUploadUrlsResponse>, (StatusCode, String)> {
    match process_upload_urls_request(request).await {
        Ok(response) => Ok(Json(response)),
        Err(error) => {
            let e = error_to_response(error);
            Err((e.0, e.1.to_string()))
        }
    }
}

/// Process the upload URLs request
async fn process_upload_urls_request(
    request: GenerateUploadUrlsRequest,
) -> Result<GenerateUploadUrlsResponse> {
    // Validate the request
    validate_upload_request(&request)?;

    // Initialize R2 client
    let r2_client = R2Client::new().await
        .map_err(|e| anyhow!("Failed to initialize R2 client: {}", e))?;

    // Convert FileUploadInfo to FileUploadRequest
    let file_requests: Vec<FileUploadRequest> = request.files
        .into_iter()
        .map(|file_info| FileUploadRequest {
            filename: file_info.filename,
            content_type: file_info.content_type,
            size: file_info.size,
        })
        .collect();

    // Generate upload URLs
    let upload_infos = r2_client.generate_upload_urls(file_requests).await
        .map_err(|e| anyhow!("Failed to generate upload URLs: {}", e))?;

    // Convert to response format
    let upload_urls: Vec<UploadUrlResponse> = upload_infos
        .into_iter()
        .map(|info| UploadUrlResponse {
            file_id: info.file_id,
            upload_url: info.upload_url,
            download_url: info.download_url,
        })
        .collect();

    // Generate session ID for tracking
    let session_id = Uuid::new_v4().to_string();

    let response = GenerateUploadUrlsResponse {
        session_id,
        upload_urls,
    };

    Ok(response)
}

/// Health check handler for R2 connectivity
/// GET /r2/health
#[axum::debug_handler]
pub async fn r2_health_check_handler(
    State(_app_state): State<AppState>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    match check_r2_health().await {
        Ok(()) => Ok(Json(serde_json::json!({
            "status": "healthy",
            "r2_connection": "ok"
        }))),
        Err(error) => {
            let e = error_to_response(error);
            Err((e.0, e.1.to_string()))
        }
    }
}

/// Check R2 connectivity
async fn check_r2_health() -> Result<()> {
    let r2_client = R2Client::new().await
        .map_err(|e| anyhow!("Failed to initialize R2 client: {}", e))?;

    r2_client.health_check().await
        .map_err(|e| anyhow!("R2 health check failed: {}", e))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::request::FileUploadInfo;

    #[tokio::test]
    async fn test_validate_upload_request() {
        // Test valid request
        let valid_request = GenerateUploadUrlsRequest {
            files: vec![
                FileUploadInfo {
                    filename: "test.pdf".to_string(),
                    content_type: "application/pdf".to_string(),
                    size: 1024,
                },
            ],
        };
        assert!(validate_upload_request(&valid_request).is_ok());

        // Test empty request
        let empty_request = GenerateUploadUrlsRequest {
            files: vec![],
        };
        assert!(validate_upload_request(&empty_request).is_err());

        // Test unsupported content type
        let unsupported_request = GenerateUploadUrlsRequest {
            files: vec![
                FileUploadInfo {
                    filename: "test.txt".to_string(),
                    content_type: "text/plain".to_string(),
                    size: 1024,
                },
            ],
        };
        assert!(validate_upload_request(&unsupported_request).is_err());

        // Test file too large
        let large_file_request = GenerateUploadUrlsRequest {
            files: vec![
                FileUploadInfo {
                    filename: "large.pdf".to_string(),
                    content_type: "application/pdf".to_string(),
                    size: 5 * 1024 * 1024 * 1024, // 5GB
                },
            ],
        };
        assert!(validate_upload_request(&large_file_request).is_err());
    }
}