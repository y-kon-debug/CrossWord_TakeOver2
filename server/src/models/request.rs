#![allow(dead_code)]

use anyhow::Result;
use tempfile::NamedTempFile;
use std::path::Path;
use serde::{Deserialize, Serialize};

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

// ================================
// R2 Upload Request Models
// ================================

/// Request for generating upload URLs for R2
#[derive(Debug, Deserialize)]
pub struct GenerateUploadUrlsRequest {
    pub files: Vec<FileUploadInfo>,
}

/// Information about a file to be uploaded
#[derive(Debug, Deserialize, Clone)]
pub struct FileUploadInfo {
    pub filename: String,
    pub content_type: String,
    pub size: u64,
}

/// Response containing upload URLs for R2
#[derive(Debug, Serialize)]
pub struct GenerateUploadUrlsResponse {
    pub session_id: String,
    pub upload_urls: Vec<UploadUrlResponse>,
}

/// Upload URL information for a single file
#[derive(Debug, Serialize, Clone)]
pub struct UploadUrlResponse {
    pub file_id: String,
    pub upload_url: String,
    pub download_url: String,
}

// ================================
// R2 Crossword Generation Models
// ================================

/// Request for generating crossword with R2 files
#[derive(Debug, Deserialize)]
pub struct R2CrosswordRequest {
    pub urls: Vec<String>,
    pub r2_files: Vec<R2FileReference>,
    pub lang: String,
    // 追加: 難易度
    pub difficulty: Option<String>,
    /// 出題語リスト（コースの単元から生成するとき）。
    /// あればこの語から盤面を作り、無ければ資料の語の出現頻度（TF-IDF）で語を選ぶ。
    #[serde(default)]
    pub terms: Vec<TermEntry>,
    /// 生成を頼んだ参加者のID。出題方式（適応／固定）を決め、生成の記録に残すのに使う。
    #[serde(default)]
    pub participant_id: Option<String>,
    /// 画面がこのパズルに付けるID（生成の記録と解答の記録を突き合わせるため）。
    #[serde(default)]
    pub puzzle_id: Option<String>,
    /// コースの単元のID（例: "basicai2026:logic"）。
    #[serde(default)]
    pub lecture_id: Option<String>,
    /// 画面が出したおすすめの難易度（適応のときだけ）。記録用。
    #[serde(default)]
    pub recommended_difficulty: Option<String>,
}

/// 出題語リストの1語。
#[derive(Debug, Deserialize, Clone, Default)]
pub struct TermEntry {
    /// 資料本文に出てくる表記（ヒントの文脈を探すのに使う）
    pub term: String,
    /// 盤面に入る答え（カタカナ）
    pub reading: String,
    /// "basic"（単元の中心となる語）か "advanced"（発展・周辺の語）
    #[serde(default)]
    pub level: String,
    /// この学習者のこの語の到達度の判定（"known" / "boundary" / "unknown"）。まだ出題されていなければ無し。
    #[serde(default)]
    pub zone: Option<String>,
    /// この学習者のこの語の到達度（0〜1）。
    #[serde(default)]
    pub mastery: Option<f64>,
    /// この学習者がこの語に解答した回数。
    #[serde(default)]
    pub attempts: u32,
}

/// Reference to a file stored in R2
#[derive(Debug, Deserialize, Clone)]
pub struct R2FileReference {
    pub file_id: String,
    pub download_url: String,
    pub original_filename: String,
    pub size: u64,
    pub content_type: String,
}

/// Parsed R2 request (after downloading files to temp storage)
#[derive(Debug)]
pub struct R2ParsedRequest {
    pub urls: Vec<String>,
    pub r2_files: Vec<TempFile>,
}

impl R2ParsedRequest {
    pub fn new() -> Self {
        Self {
            urls: Vec::new(),
            r2_files: Vec::new(),
        }
    }

    /// Validate that the request has at least one input source
    pub fn is_empty(&self) -> bool {
        self.urls.is_empty() && self.r2_files.is_empty()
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
        if self.r2_files.len() > MAX_FILES {
            return Err(crate::error::too_many_files_error());
        }
        Ok(())
    }
}
