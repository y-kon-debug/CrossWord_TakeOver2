use axum::{
    extract::{Query, State},
    response::sse::{Event, Sse},
    http::StatusCode,
};
use futures_util::stream::Stream;
use serde::Deserialize;
use std::convert::Infallible;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

use crate::handlers::crossword::AppState;

#[derive(Deserialize)]
pub struct ProgressQuery {
    session_id: String,
}

/// SSE endpoint for streaming progress updates
pub async fn progress_stream(
    Query(params): Query<ProgressQuery>,
    State(app_state): State<AppState>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, StatusCode> {
    // Try to find the session
    let sessions_read = app_state.progress_sessions.read().await;

    if let Some(sender) = sessions_read.get(&params.session_id) {
        let receiver = sender.subscribe();
        drop(sessions_read);

        // Create stream from broadcast receiver
        let stream = BroadcastStream::new(receiver)
            .map(|result| {
                match result {
                    Ok(update) => {
                        // Serialize the progress update to JSON
                        let json = serde_json::to_string(&update)
                            .unwrap_or_else(|_| "{}".to_string());
                        Ok(Event::default().data(json))
                    }
                    Err(_) => {
                        // Handle broadcast error (receiver lagging)
                        Ok(Event::default().data("{}"))
                    }
                }
            });

        Ok(Sse::new(stream))
    } else {
        // Session not found
        Err(StatusCode::NOT_FOUND)
    }
}

/// Clean up completed sessions
pub async fn cleanup_session(app_state: &AppState, session_id: &str) {
    let mut sessions_write = app_state.progress_sessions.write().await;
    sessions_write.remove(session_id);
}