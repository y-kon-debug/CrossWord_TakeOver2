use anyhow::{anyhow, Result};
use std::sync::Arc;
use tempfile::Builder;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

use crate::models::request::{R2FileReference, TempFile};

/// Service for downloading files from R2 to temporary local storage
pub struct R2Downloader {
    client: Arc<reqwest::Client>,
}

impl R2Downloader {
    /// Create a new R2 downloader instance
    pub fn new(client: Arc<reqwest::Client>) -> Self {
        Self { client }
    }

    /// Download a single file from R2 and save to temporary storage
    pub async fn download_r2_file(&self, r2_ref: &R2FileReference) -> Result<TempFile> {
        println!("Downloading file from R2: {} ({})", r2_ref.original_filename, r2_ref.file_id);

        // Create temporary file with original filename as suffix
        let temp_file = Builder::new()
            .suffix(&r2_ref.original_filename)
            .tempfile()
            .map_err(|e| anyhow!("Failed to create temporary file: {}", e))?;

        // Download file from R2 using presigned URL
        let response = self.client
            .get(&r2_ref.download_url)
            .send()
            .await
            .map_err(|e| anyhow!("Failed to download file from R2: {}", e))?;

        // Check response status
        if !response.status().is_success() {
            return Err(anyhow!(
                "R2 download failed with status {}: {}",
                response.status(),
                response.text().await.unwrap_or_default()
            ));
        }

        // Stream file content to temporary file
        let mut file = File::create(temp_file.path()).await
            .map_err(|e| anyhow!("Failed to create temporary file: {}", e))?;

        let mut bytes_written = 0u64;
        let mut stream = response.bytes_stream();

        use futures_util::StreamExt;
        while let Some(chunk_result) = stream.next().await {
            let chunk = chunk_result
                .map_err(|e| anyhow!("Failed to read chunk from R2 response: {}", e))?;

            file.write_all(&chunk).await
                .map_err(|e| anyhow!("Failed to write chunk to temporary file: {}", e))?;

            bytes_written += chunk.len() as u64;
        }

        // Flush and sync file
        file.flush().await
            .map_err(|e| anyhow!("Failed to flush temporary file: {}", e))?;

        file.sync_all().await
            .map_err(|e| anyhow!("Failed to sync temporary file: {}", e))?;

        // Close the file handle
        drop(file);

        println!(
            "Successfully downloaded {} ({} bytes) from R2",
            r2_ref.original_filename, bytes_written
        );

        // Create TempFile struct
        let temp_file_obj = TempFile::new(
            temp_file,
            Some(r2_ref.original_filename.clone()),
            bytes_written,
        );

        Ok(temp_file_obj)
    }

    /// Download multiple files from R2 in parallel
    pub async fn download_all_r2_files(
        &self,
        r2_refs: Vec<R2FileReference>,
    ) -> Result<Vec<TempFile>> {
        if r2_refs.is_empty() {
            return Ok(Vec::new());
        }

        println!("Downloading {} files from R2 in parallel", r2_refs.len());

        // Download files in parallel
        let download_futures: Vec<_> = r2_refs
            .iter()
            .map(|r2_ref| self.download_r2_file(r2_ref))
            .collect();

        // Wait for all downloads to complete
        let results = futures::future::join_all(download_futures).await;

        // Separate successful downloads from errors
        let mut temp_files = Vec::new();
        let mut errors = Vec::new();

        for (index, result) in results.into_iter().enumerate() {
            match result {
                Ok(temp_file) => temp_files.push(temp_file),
                Err(error) => {
                    let filename = &r2_refs[index].original_filename;
                    let error_msg = format!("Failed to download {}: {}", filename, error);
                    errors.push(error_msg);
                }
            }
        }

        // If we have some successful downloads, continue processing
        // Log errors but don't fail the entire operation
        if !errors.is_empty() {
            for error in &errors {
                eprintln!("R2 Download Error: {}", error);
            }

            // If all downloads failed, return error
            if temp_files.is_empty() {
                return Err(anyhow!(
                    "All R2 file downloads failed. Errors: {}",
                    errors.join("; ")
                ));
            } else {
                println!(
                    "Partial success: Downloaded {}/{} files from R2. {} files failed.",
                    temp_files.len(),
                    r2_refs.len(),
                    errors.len()
                );
            }
        } else {
            println!("Successfully downloaded all {} files from R2", temp_files.len());
        }

        Ok(temp_files)
    }
}

/// Utility function to create a default R2Downloader instance
pub fn create_r2_downloader(client: Arc<reqwest::Client>) -> R2Downloader {
    R2Downloader::new(client)
}

#[cfg(test)]
mod tests {
    use crate::models::request::R2FileReference;

    fn create_mock_r2_file_reference() -> R2FileReference {
        R2FileReference {
            file_id: "test-id".to_string(),
            download_url: "https://example.com/test-file".to_string(),
            original_filename: "test.pdf".to_string(),
            size: 1024,
            content_type: "application/pdf".to_string(),
        }
    }

    #[test]
    fn test_create_mock_r2_file_reference() {
        let r2_ref = create_mock_r2_file_reference();
        assert_eq!(r2_ref.file_id, "test-id");
        assert_eq!(r2_ref.original_filename, "test.pdf");
        assert_eq!(r2_ref.size, 1024);
        assert_eq!(r2_ref.content_type, "application/pdf");
    }
}