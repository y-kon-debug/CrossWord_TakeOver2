use anyhow::Result;
use std::env;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use vibrato::Dictionary;

pub fn load_dictionary() -> Result<Dictionary> {
    let dict_path = env::var("DICT_PATH")
        .unwrap_or_else(|_| "./dictionaries/unidic-mecab".to_string());

    if !Path::new(&dict_path).exists() {
        return Err(anyhow::anyhow!(
            "Dictionary not found at: {}. Set DICT_PATH environment variable.",
            dict_path
        ));
    }

    let file = File::open(&dict_path)
        .map_err(|e| anyhow::anyhow!("Failed to open dictionary file: {}", e))?;

    // Check if the file is zstd compressed by file extension
    let dictionary = if dict_path.ends_with(".zst") {
        // Load zstd compressed dictionary
        let decoder = zstd::Decoder::new(file)
            .map_err(|e| anyhow::anyhow!("Failed to create zstd decoder: {}", e))?;
        Dictionary::read(decoder)
            .map_err(|e| anyhow::anyhow!("Failed to load compressed dictionary: {}", e))?
    } else {
        // Load uncompressed dictionary
        let reader = BufReader::new(file);
        Dictionary::read(reader)
            .map_err(|e| anyhow::anyhow!("Failed to load dictionary: {}", e))?
    };

    Ok(dictionary)
}