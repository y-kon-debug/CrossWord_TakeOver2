use anyhow::{anyhow, Result};
use url::Url;

use crate::models::request::{MAX_URLS, MAX_FILE_SIZE, MAX_FILES, TempFile};
use crate::error::{file_too_large_error, too_many_files_error, too_many_urls_error, no_input_error};

/// Validate URLs for proper format and count
pub fn validate_urls(urls: &[String]) -> Result<()> {
    // Check count limit
    if urls.len() > MAX_URLS {
        return Err(too_many_urls_error());
    }

    // Validate each URL format
    for url_str in urls {
        match Url::parse(url_str) {
            Ok(url) => {
                // Ensure it's http or https
                if url.scheme() != "http" && url.scheme() != "https" {
                    return Err(anyhow!("Invalid URL scheme (only http/https allowed): {}", url_str));
                }
            }
            Err(e) => {
                return Err(anyhow!("Invalid URL format '{}': {}", url_str, e));
            }
        }
    }

    Ok(())
}

/// Validate file size against the maximum limit
pub fn validate_file_size(size: u64, filename: &str) -> Result<()> {
    if size > MAX_FILE_SIZE {
        return Err(file_too_large_error(filename));
    }
    Ok(())
}

/// Validate file count against the maximum limit
pub fn validate_file_count(count: usize) -> Result<()> {
    if count > MAX_FILES {
        return Err(too_many_files_error());
    }
    Ok(())
}

/// Ensure at least one input source is provided (URLs or files)
pub fn ensure_at_least_one_input(
    urls: &[String],
    files: &[TempFile],
) -> Result<()> {
    if urls.is_empty() && files.is_empty() {
        return Err(no_input_error());
    }
    Ok(())
}

/// Validate the complete parsed request
pub fn validate_request(
    urls: &[String],
    files: &[TempFile],
) -> Result<()> {
    // Validate at least one input
    ensure_at_least_one_input(urls, files)?;

    // Validate URLs
    validate_urls(urls)?;

    // Validate file count
    validate_file_count(files.len())?;

    // Validate individual file sizes
    for file in files {
        let filename = file.original_filename
            .as_ref()
            .map(|s: &String| s.as_str())
            .unwrap_or("unknown");
        validate_file_size(file.size, filename)?;
    }

    Ok(())
}