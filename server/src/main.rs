use std::path::Path;
use std::error::Error;

use pdf_text_extractor::{extract_from_pdf, extract_from_url};
use crossword_generator::beamsearch;

use crate::model::analyzer::{TextRequest, Tokens};

mod model;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + 'static>> {
    let pdf_extracted_text = match extract_from_pdf(Path::new("../pdf-text-extractor/sample/sample01.pdf")) {
        Ok(text) => {
            text
        }
        Err(e) => {
            panic!("{}", e);
        }
    };
    let web_extracted_text = extract_from_url("https://yourein.github.io/2025-12-31-9ef7b0/").await.expect("should not be error");
    let extracted_text = pdf_extracted_text + &web_extracted_text;
    let request = TextRequest {
        text: extracted_text,
    };

    let response = reqwest::Client::new()
        .post("http://localhost:3000/tokenize")
        .json(&request)
        .send()
        .await?;


    let tokens: Tokens = if response.status().is_success() {
        response.json().await?
    } else {
        Tokens { tokens: vec![] }
    };

    let (reading, surface) = tokens.to_vec_pair();

    let result = beamsearch(reading, surface, 10, 15);
    let json = result.to_json().await?;

    println!{"{}", json};
    
    Ok(())
}
