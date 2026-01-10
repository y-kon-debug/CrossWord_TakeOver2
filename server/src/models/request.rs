use anyhow::Result;
use tempfile::NamedTempFile;
use std::path::Path;

/// Configuration constants for request validation
pub const MAX_FILE_SIZE: u64 = 4 * 1024 * 1024 * 1024; // 4GB
pub const MAX_FILES: usize = 20;
pub const MAX_URLS: usize = 20;

/// Represents a temporary file uploaded via multipart
#[derive(Debug)]
pub struct TempFile {
    pub temp_file: NamedTempFile,
    pub original_filename: Option<String>,
    pub size: u64,
}

impl TempFile {
    pub fn new(temp_file: NamedTempFile, original_filename: Option<String>, size: u64) -> Self {
        Self {
            temp_file,
            original_filename,
            size,
        }
    }

    pub fn path(&self) -> &Path {
        self.temp_file.path()
    }
}

/// Parsed multipart request data
#[derive(Debug)]
pub struct ParsedRequest {
    pub urls: Vec<String>,
    pub files: Vec<TempFile>,
}

#[allow(dead_code)]
impl ParsedRequest {
    pub fn new() -> Self {
        Self {
            urls: Vec::new(),
            files: Vec::new(),
        }
    }

    /// Validate that the request has at least one input source
    pub fn is_empty(&self) -> bool {
        self.urls.is_empty() && self.files.is_empty()
    }

    /// Validate URL count
    pub fn validate_url_count(&self) -> Result<()> {
        if self.urls.len() > MAX_URLS {
            return Err(crate::error::too_many_urls_error());
        }
        Ok(())
    }

    /// Validate file count
    pub fn validate_file_count(&self) -> Result<()> {
        if self.files.len() > MAX_FILES {
            return Err(crate::error::too_many_files_error());
        }
        Ok(())
    }
}