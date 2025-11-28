use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct TextRequest {
    pub text: String,
}