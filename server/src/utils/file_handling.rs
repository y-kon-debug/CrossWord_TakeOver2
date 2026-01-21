use anyhow::Result;
use axum::extract::multipart::Field;
use tempfile::{Builder, NamedTempFile};
use std::io::Write;

use crate::models::request::TempFile;
use crate::error::multipart_parsing_error;

/// Save a multipart field to a temporary file
pub async fn save_temp_file(
    mut field: Field<'_>,
) -> Result<TempFile> {
    // Get original filename if available
    let original_filename = match field.file_name().map(|name| name.to_string()) {
        Some(x) => x,
        None => "".to_string()
    };

    // Create temporary file
    let mut temp_file = Builder::new()
        .suffix(&original_filename)
        .tempfile()?;

    // Write field data to temporary file
    let mut size = 0u64;

    while let Some(chunk) = field.chunk().await.map_err(|e| {
        multipart_parsing_error(&format!("Failed to read chunk: {}", e))
    })? {
        temp_file.write_all(&chunk).map_err(|e| {
            multipart_parsing_error(&format!("Failed to write to temp file: {}", e))
        })?;

        size += chunk.len() as u64;
    }

    // Ensure data is written to disk
    temp_file.flush().map_err(|e| {
        multipart_parsing_error(&format!("Failed to flush temp file: {}", e))
    })?;

    Ok(TempFile::new(temp_file, Some(original_filename), size))
}

/// Clean up temporary files (called automatically when TempFile is dropped)
/// This is a manual cleanup function if needed
#[allow(dead_code)]
pub fn cleanup_temp_files(files: Vec<TempFile>) {
    for file in files {
        // TempFile implements Drop, so files are automatically cleaned up
        // This function exists for explicit cleanup if needed
        drop(file);
    }
}