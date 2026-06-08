#![allow(dead_code)]

use anyhow::anyhow;
use axum::{http::StatusCode, response::Json};
use serde_json::{json, Value};

// Custom error types for better error classification
pub fn no_input_error() -> anyhow::Error {
    anyhow!("No input provided")
}

pub fn no_content_extracted_error() -> anyhow::Error {
    anyhow!("No content could be extracted from provided sources")
}

pub fn file_too_large_error(filename: &str) -> anyhow::Error {
    anyhow!("File too large: {}", filename)
}

pub fn too_many_files_error() -> anyhow::Error {
    anyhow!("Too many files provided")
}

pub fn too_many_urls_error() -> anyhow::Error {
    anyhow!("Too many URLs provided")
}

pub fn word_analyzer_unavailable_error() -> anyhow::Error {
    anyhow!("word_analyzer service unavailable")
}

pub fn multipart_parsing_error(msg: &str) -> anyhow::Error {
    anyhow!("Multipart parsing error: {}", msg)
}

pub fn vision_api_error(msg: &str) -> anyhow::Error {
    anyhow!("Google Cloud Vision API error: {}", msg)
}

pub fn unsupported_image_format_error(format: &str) -> anyhow::Error {
    anyhow!("Unsupported image format: {}", format)
}

/// Convert a generic error to appropriate HTTP status code and JSON response
pub fn error_to_response(error: anyhow::Error) -> (StatusCode, Json<Value>) {
    let error_message = error.to_string();

    let (status, message) = match error_message.as_str() {
        msg if msg.contains("No input provided") => (StatusCode::BAD_REQUEST, msg),
        msg if msg.contains("No content could be extracted") => (StatusCode::BAD_REQUEST, msg),
        msg if msg.contains("File too large") => (StatusCode::PAYLOAD_TOO_LARGE, msg),
        msg if msg.contains("Too many files") => (StatusCode::PAYLOAD_TOO_LARGE, msg),
        msg if msg.contains("Too many URLs") => (StatusCode::PAYLOAD_TOO_LARGE, msg),
        msg if msg.contains("Multipart parsing error") => (StatusCode::UNPROCESSABLE_ENTITY, msg),
        msg if msg.contains("word_analyzer service unavailable") => (StatusCode::SERVICE_UNAVAILABLE, msg),
        msg if msg.contains("Google Cloud Vision API error") => (StatusCode::SERVICE_UNAVAILABLE, msg),
        msg if msg.contains("Unsupported image format") => (StatusCode::BAD_REQUEST, msg),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"),
    };

    //追加: ログ出力
    eprintln!("RAW ERROR DEBUG: {:?}", error);
    eprintln!("RAW ERROR MESSAGE: {}", error_message);
    eprintln!("HTTP STATUS: {}", status);
    eprintln!("CLIENT MESSAGE: {}", message);


    (status, Json(json!({"error": message})))
}