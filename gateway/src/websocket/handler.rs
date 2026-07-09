use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::Response,
};
use chrono::Utc;
use futures::{sink::SinkExt, stream::StreamExt};
use serde_json::json;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

use crate::{
    auth::Claims,
    db::{models::CreateMessage, queries},
    models::AppError,
    websocket::messages::*,
    AppState,
};

/// WebSocket handler - upgrades HTTP connection to WebSocket
pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    claims: Claims,
) -> Result<Response, AppError> {
    info!("WebSocket connection request from user: {}", claims.sub);

    Ok(ws.on_upgrade(move |socket| handle_socket(socket, state, claims)))
}

/// Handle WebSocket connection lifecycle
async fn handle_socket(socket: WebSocket, state: AppState, claims: Claims) {
    let (mut sender, mut receiver) = socket.split();
    let user_id = claims.sub.clone();

    info!("WebSocket connected: user={}", user_id);

    // Process incoming messages
    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                debug!("Received message: {}", text);

                // Parse client message
                match serde_json::from_str::<ClientMessage>(&text) {
                    Ok(ClientMessage::Ping) => {
                        // Respond to ping with pong
                        let pong = ServerMessage::Pong {
                            timestamp: Utc::now().to_rfc3339(),
                        };
                        if let Ok(json) = serde_json::to_string(&pong) {
                            let _ = sender.send(Message::Text(json)).await;
                        }
                    }

                    Ok(ClientMessage::Query {
                        conversation_id,
                        message,
                        context,
                    }) => {
                        // Handle query - stream response from agent
                        if let Err(e) = handle_query(
                            &mut sender,
                            &state,
                            &user_id,
                            conversation_id,
                            message,
                            context,
                        )
                        .await
                        {
                            error!("Error handling query: {}", e);
                            let error_msg = ServerMessage::Error {
                                error_code: "INTERNAL_ERROR".to_string(),
                                message: "Failed to process query".to_string(),
                                retry_after: None,
                            };
                            if let Ok(json) = serde_json::to_string(&error_msg) {
                                let _ = sender.send(Message::Text(json)).await;
                            }
                        }
                    }

                    Err(e) => {
                        warn!("Failed to parse message: {}", e);
                        let error_msg = ServerMessage::Error {
                            error_code: "INVALID_MESSAGE".to_string(),
                            message: format!("Invalid message format: {}", e),
                            retry_after: None,
                        };
                        if let Ok(json) = serde_json::to_string(&error_msg) {
                            let _ = sender.send(Message::Text(json)).await;
                        }
                    }
                }
            }

            Ok(Message::Close(_)) => {
                info!("WebSocket closing: user={}", user_id);
                break;
            }

            Err(e) => {
                error!("WebSocket error: {}", e);
                break;
            }

            _ => {}
        }
    }

    info!("WebSocket disconnected: user={}", user_id);
}

/// Handle query message - store in DB and stream response from agent
async fn handle_query(
    sender: &mut futures::stream::SplitSink<WebSocket, Message>,
    state: &AppState,
    user_id: &str,
    conversation_id: Uuid,
    message_content: String,
    _context: Option<QueryContext>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let _ = user_id; // Suppress unused variable warning
    let message_id = Uuid::new_v4();

    // 1. Store user message in database
    let user_message = CreateMessage {
        conversation_id,
        role: "user".to_string(),
        content: message_content.clone(),
        metadata: None,
    };

    queries::create_message(&state.db_pool, user_message).await?;

    // 2. Send response_start
    let start_msg = ServerMessage::ResponseStart {
        message_id,
        conversation_id,
    };
    let json = serde_json::to_string(&start_msg)?;
    sender.send(Message::Text(json)).await?;

    // 3. Call Python agent using AgentClient
    let ask_request = crate::models::AskRequest {
        query: message_content.clone(),
        use_hybrid_search: true,
        top_k: _context.as_ref().and_then(|c| c.max_results),
        temperature: None,
    };

    let agent_response = state
        .agent_client
        .ask(&ask_request)
        .await
        .map_err(|e| format!("Agent request failed: {}", e))?;

    // 4. Stream content (simulated - split response into chunks)
    let answer = &agent_response.answer;

    // Stream in chunks for demonstration
    for chunk in answer.chars().collect::<Vec<_>>().chunks(50) {
        let delta: String = chunk.iter().collect();
        let delta_msg = ServerMessage::ContentDelta {
            message_id,
            delta,
            metadata: None,
        };
        let json = serde_json::to_string(&delta_msg)?;
        sender.send(Message::Text(json)).await?;

        // Small delay to simulate streaming
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
    }

    // 5. Send response_end with metadata
    let sources: Vec<Source> = agent_response
        .sources
        .iter()
        .map(|s| Source {
            document_id: s
                .metadata
                .as_ref()
                .and_then(|m| m.get("document_id"))
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string(),
            chunk_id: s
                .metadata
                .as_ref()
                .and_then(|m| m.get("chunk_id"))
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string(),
            relevance_score: s.score.unwrap_or(0.0),
            snippet: s.content.clone(),
        })
        .collect();

    let end_msg = ServerMessage::ResponseEnd {
        message_id,
        metadata: ResponseMetadata {
            sources: sources.clone(),
            total_tokens: Some(1500),
            retrieval_time_ms: Some(120),
            generation_time_ms: Some(1200),
        },
    };
    let json = serde_json::to_string(&end_msg)?;
    sender.send(Message::Text(json)).await?;

    // 6. Store assistant message in database
    let assistant_message = CreateMessage {
        conversation_id,
        role: "assistant".to_string(),
        content: answer.to_string(),
        metadata: Some(json!({
            "sources": sources.clone(),
            "retrieval_time_ms": 120,
            "generation_time_ms": 1200,
        })),
    };

    queries::create_message(&state.db_pool, assistant_message).await?;

    Ok(())
}
