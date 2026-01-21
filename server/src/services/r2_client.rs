use anyhow::{anyhow, Result};
use aws_config::{BehaviorVersion, Region};
use aws_credential_types::Credentials;
use aws_sdk_s3::{
    config::{Builder as ConfigBuilder},
    presigning::{PresigningConfig, PresigningConfigBuilder},
    types::{ObjectCannedAcl},
    Client as S3Client,
};
use std::{env, time::Duration};
use uuid::Uuid;

#[derive(Clone)]
pub struct R2Client {
    client: S3Client,
    bucket_name: String,
}

#[derive(Debug, Clone)]
pub struct UploadUrlInfo {
    pub file_id: String,
    pub upload_url: String,
    pub download_url: String,
}

#[derive(Debug, Clone)]
pub struct FileUploadRequest {
    pub filename: String,
    pub content_type: String,
    pub size: u64,
}

impl R2Client {
    /// Initialize a new R2 client with Cloudflare R2 configuration
    pub async fn new() -> Result<Self> {
        let account_id = env::var("R2_ACCOUNT_ID")
            .map_err(|_| anyhow!("R2_ACCOUNT_ID environment variable is required"))?;
        let bucket_name = env::var("R2_BUCKET_NAME")
            .map_err(|_| anyhow!("R2_BUCKET_NAME environment variable is required"))?;
        let access_key_id = env::var("R2_ACCESS_KEY_ID")
            .map_err(|_| anyhow!("R2_ACCESS_KEY_ID environment variable is required"))?;
        let secret_access_key = env::var("R2_SECRET_ACCESS_KEY")
            .map_err(|_| anyhow!("R2_SECRET_ACCESS_KEY environment variable is required"))?;

        // Cloudflare R2 endpoint format
        let endpoint_url = format!("https://{}.r2.cloudflarestorage.com", account_id);

        // Create credentials
        let credentials = Credentials::new(
            access_key_id,
            secret_access_key,
            None,
            None,
            "r2-client"
        );

        // Configure S3 client for R2
        let config = ConfigBuilder::new()
            .endpoint_url(&endpoint_url)
            .credentials_provider(credentials)
            .region(Region::new("auto")) // R2 uses "auto" region
            .behavior_version(BehaviorVersion::latest())
            .build();

        let client = S3Client::from_conf(config);

        Ok(Self {
            client,
            bucket_name,
        })
    }

    /// Generate presigned upload URLs for multiple files
    pub async fn generate_upload_urls(
        &self,
        file_requests: Vec<FileUploadRequest>,
    ) -> Result<Vec<UploadUrlInfo>> {
        let mut upload_infos = Vec::new();

        for file_request in file_requests {
            let upload_info = self.generate_single_upload_url(file_request).await?;
            upload_infos.push(upload_info);
        }

        Ok(upload_infos)
    }

    /// Generate a presigned upload URL for a single file
    async fn generate_single_upload_url(
        &self,
        file_request: FileUploadRequest,
    ) -> Result<UploadUrlInfo> {
        let file_id = Uuid::new_v4().to_string();
        let object_key = self.generate_object_key(&file_id, &file_request.filename);

        // Configure presigning for uploads (15 minutes expiry)
        let upload_presigning_config = PresigningConfigBuilder::default()
            .expires_in(Duration::from_secs(15 * 60)) // 15 minutes
            .build()?;

        // Configure presigning for downloads (1 hour expiry for backend processing)
        let download_presigning_config = PresigningConfigBuilder::default()
            .expires_in(Duration::from_secs(60 * 60)) // 1 hour
            .build()?;

        // Generate presigned PUT URL for upload
        let put_object_request = self.client
            .put_object()
            .bucket(&self.bucket_name)
            .key(&object_key)
            .content_type(&file_request.content_type);
            // .content_length(file_request.size as i64)
            // .acl(ObjectCannedAcl::PublicRead); // Allow public access

        let upload_url = put_object_request
            .presigned(upload_presigning_config)
            .await?
            .uri()
            .to_string();

        // Generate presigned GET URL for download (used by backend)
        let get_object_request = self.client
            .get_object()
            .bucket(&self.bucket_name)
            .key(&object_key);

        let download_url = get_object_request
            .presigned(download_presigning_config)
            .await?
            .uri()
            .to_string();

        Ok(UploadUrlInfo {
            file_id,
            upload_url,
            download_url,
        })
    }

    /// Generate object key with timestamp and UUID for uniqueness
    fn generate_object_key(&self, file_id: &str, original_filename: &str) -> String {
        let timestamp = chrono::Utc::now().format("%Y%m%d");
        let sanitized_filename = self.sanitize_filename(original_filename);
        format!("uploads/{}/{}-{}", timestamp, file_id, sanitized_filename)
    }

    /// Sanitize filename for safe storage
    fn sanitize_filename(&self, filename: &str) -> String {
        filename
            .chars()
            .map(|c| {
                match c {
                    'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '.' => c,
                    _ => '_'
                }
            })
            .collect::<String>()
            .trim_matches('.')
            .to_string()
    }

    /// Delete a file from R2 (used for cleanup)
    pub async fn delete_file(&self, file_id: &str) -> Result<()> {
        // Note: In practice, R2 lifecycle rules handle deletion automatically after 1 day
        // This method is provided for manual cleanup if needed
        let object_key = format!("uploads/{}", file_id);

        self.client
            .delete_object()
            .bucket(&self.bucket_name)
            .key(&object_key)
            .send()
            .await
            .map_err(|e| anyhow!("Failed to delete file from R2: {}", e))?;

        Ok(())
    }

    /// Check if the R2 connection is working
    pub async fn health_check(&self) -> Result<()> {
        self.client
            .head_bucket()
            .bucket(&self.bucket_name)
            .send()
            .await
            .map_err(|e| anyhow!("R2 health check failed: {}", e))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_filename() {
        let client = R2Client {
            client: todo!(),
            bucket_name: "test".to_string(),
        };

        assert_eq!(client.sanitize_filename("test.pdf"), "test.pdf");
        assert_eq!(client.sanitize_filename("test file.pdf"), "test_file.pdf");
        assert_eq!(client.sanitize_filename("test@file#.pdf"), "test_file_.pdf");
        assert_eq!(client.sanitize_filename("日本語.pdf"), "______.pdf");
    }

    #[test]
    fn test_generate_object_key() {
        let client = R2Client {
            client: todo!(),
            bucket_name: "test".to_string(),
        };

        let file_id = "12345";
        let filename = "test.pdf";
        let key = client.generate_object_key(file_id, filename);

        assert!(key.starts_with("uploads/"));
        assert!(key.contains("12345-test.pdf"));
    }
}