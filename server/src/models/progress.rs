use crossword_generator::CrosswordPuzzle;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::broadcast;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressUpdate {
    pub session_id: String,
    pub stage: String,
    pub message: String,
    pub timestamp: u64,
    pub crossword: Option<CrosswordPuzzle>,
}


#[derive(Debug, Clone)]
pub struct ProgressTracker {
    pub session_id: String,
    sender: broadcast::Sender<ProgressUpdate>,
}

impl ProgressTracker {
    pub fn new() -> (Self, broadcast::Receiver<ProgressUpdate>) {
        let session_id = Uuid::new_v4().to_string();
        let (sender, receiver) = broadcast::channel(100);

        (Self {
            session_id: session_id.clone(),
            sender,
        }, receiver)
    }

    pub fn update(&self, stage: &str, message: &str) {
        let update = ProgressUpdate {
            session_id: self.session_id.clone(),
            stage: stage.to_string(),
            message: message.to_string(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
            crossword: None,
        };

        // Send the update, ignore if there are no receivers
        let _ = self.sender.send(update);
    }

    pub fn error_occurred(&self, error_message: &str) {
        let update = ProgressUpdate {
            session_id: self.session_id.clone(),
            stage: "error".to_string(),
            message: format!("Error: {}", error_message),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
            crossword: None,
        };

        let _ = self.sender.send(update);
    }

    pub fn complete_with_result(&self, crossword: CrosswordPuzzle) {
        let update = ProgressUpdate {
            session_id: self.session_id.clone(),
            stage: "completed".to_string(),
            message: "Crossword generated successfully!".to_string(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
            crossword: Some(crossword),
        };

        let _ = self.sender.send(update);
    }

    pub fn get_sender(&self) -> broadcast::Sender<ProgressUpdate> {
        self.sender.clone()
    }
}

// Type alias for managing sessions
pub type ProgressSessions = std::sync::Arc<tokio::sync::RwLock<HashMap<String, broadcast::Sender<ProgressUpdate>>>>;