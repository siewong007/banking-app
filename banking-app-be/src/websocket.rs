// WebSocket implementation with connection state management and topic-based messaging

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State, Query,
    },
    response::IntoResponse,
    http::StatusCode,
    Json,
};
use futures::{sink::SinkExt, stream::StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::{error, info, warn};

extern crate chrono;

use crate::jwt::{validate_jwt, Claims};

// WebSocket message types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsMessage {
    // Client -> Server
    Ping,
    Subscribe { topics: Vec<String> },
    Unsubscribe { topics: Vec<String> },

    // Server -> Client
    Pong,
    Connected { message: String },
    Error { message: String },
    #[serde(rename = "notification")]
    Notification { message: String, level: String, topic: Option<String>, user_id: Option<String> },
    #[serde(rename = "transaction_update")]
    TransactionUpdate { description: String, amount: String, topic: Option<String>, user_id: Option<String> },
    #[serde(rename = "account_update")]
    AccountUpdate { account_type: String, topic: Option<String>, user_id: Option<String> },
    #[serde(rename = "stats_update")]
    StatsUpdate { data: serde_json::Value, topic: Option<String> },
    #[serde(rename = "stock_update")]
    StockUpdate {
        symbol: String,
        price: f64,
        change: f64,
        change_percent: f64,
        volume: i64,
        timestamp: i64,
        topic: Option<String>
    },
}

// Shared WebSocket state
#[derive(Clone)]
pub struct WsState {
    pub tx: broadcast::Sender<WsMessage>,
}

impl WsState {
    pub fn new() -> Self {
        let (tx, _rx) = broadcast::channel(100);
        Self { tx }
    }

    pub fn broadcast(&self, message: WsMessage) {
        // Silently ignore if no receivers - this is normal when no clients are connected
        let _ = self.tx.send(message);
    }

    pub fn broadcast_to_topic(&self, message: WsMessage, target_topic: Option<String>) {
        if let Some(ref topic) = target_topic {
            // Topic-based broadcasting logic
            match &message {
                WsMessage::Notification { topic: msg_topic, .. } => {
                    if msg_topic.as_ref() == Some(topic) {
                        let _ = self.tx.send(message);
                    }
                },
                WsMessage::TransactionUpdate { topic: msg_topic, .. } => {
                    if msg_topic.as_ref() == Some(topic) {
                        let _ = self.tx.send(message);
                    }
                },
                _ => {
                    // Default broadcast behavior
                    let _ = self.tx.send(message);
                }
            }
        } else {
            // No target topic specified, broadcast to all
            let _ = self.tx.send(message);
        }
    }
}

#[derive(Debug, Clone)]
struct WsConnectionState {
    subscriptions: std::collections::HashSet<String>,
}

impl WsConnectionState {
    fn new() -> Self {
        Self {
            subscriptions: std::collections::HashSet::new(),
        }
    }

    fn subscribe(&mut self, topics: Vec<String>) -> Vec<String> {
        let mut added = Vec::new();
        for topic in topics {
            if self.subscriptions.insert(topic.clone()) {
                added.push(topic);
            }
        }
        added
    }

    fn unsubscribe(&mut self, topics: Vec<String>) -> Vec<String> {
        let mut removed = Vec::new();
        for topic in topics {
            if self.subscriptions.remove(&topic) {
                removed.push(topic);
            }
        }
        removed
    }

    fn is_subscribed(&self, topic: &str) -> bool {
        self.subscriptions.is_empty() || self.subscriptions.contains(topic)
    }
}

// Query parameters for WebSocket connection
#[derive(Debug, Deserialize)]
pub struct WsQuery {
    token: Option<String>,
}

// WebSocket handler - upgrades HTTP connection to WebSocket
pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<WsState>>,
    Query(params): Query<WsQuery>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    info!("New WebSocket connection request");

    // Validate JWT token if provided
    let user_claims = if let Some(token) = params.token {
        match validate_jwt(&token) {
            Ok(claims) => {
                info!("WebSocket authenticated for user: {}", claims.email);
                Some(claims)
            }
            Err(e) => {
                warn!("WebSocket authentication failed: {:?}", e);
                return Err((
                    StatusCode::UNAUTHORIZED,
                    Json(serde_json::json!({
                        "success": false,
                        "message": "Invalid or expired token"
                    })),
                ));
            }
        }
    } else {
        warn!("WebSocket connection without authentication token");
        None
    };

    Ok(ws.on_upgrade(move |socket| handle_socket(socket, state, user_claims)))
}

// Handle individual WebSocket connection with proper state sharing
async fn handle_socket(socket: WebSocket, state: Arc<WsState>, user_claims: Option<Claims>) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.tx.subscribe();

    // Initialize connection state for subscription management
    let conn_state_arc = Arc::new(tokio::sync::Mutex::new(WsConnectionState::new()));

    // Send welcome message with authentication status
    let welcome_msg = if let Some(ref claims) = user_claims {
        format!("Connected to Banking System as {}", claims.email)
    } else {
        "Connected to Banking System (unauthenticated - limited access)".to_string()
    };

    let welcome = WsMessage::Connected {
        message: welcome_msg,
    };

    if let Ok(msg) = serde_json::to_string(&welcome) {
        if sender.send(Message::Text(msg.into())).await.is_err() {
            error!("Failed to send welcome message");
            return;
        }
    }

    info!("WebSocket connection established");

    let state_read = state.clone();
    let conn_state_read = conn_state_arc.clone();

    // Spawn task to send broadcast messages to client
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            let conn_state_lock = conn_state_read.lock().await;

            // Check if client is subscribed to this message's topic and user-specific filtering
            let should_send = match &msg {
                WsMessage::Notification { topic, user_id, .. } => {
                    let topic_match = conn_state_lock.is_subscribed(topic.as_deref().unwrap_or("notifications"));
                    let user_match = user_id.is_none() || user_claims.as_ref().map(|c| c.sub.to_string()) == *user_id;
                    topic_match && user_match
                },
                WsMessage::TransactionUpdate { topic, user_id, .. } => {
                    let topic_match = conn_state_lock.is_subscribed(topic.as_deref().unwrap_or("transactions"));
                    let user_match = user_id.is_none() || user_claims.as_ref().map(|c| c.sub.to_string()) == *user_id;
                    topic_match && user_match
                },
                WsMessage::AccountUpdate { topic, user_id, .. } => {
                    let topic_match = conn_state_lock.is_subscribed(topic.as_deref().unwrap_or("accounts"));
                    let user_match = user_id.is_none() || user_claims.as_ref().map(|c| c.sub.to_string()) == *user_id;
                    topic_match && user_match
                },
                WsMessage::StatsUpdate { topic, .. } =>
                    conn_state_lock.is_subscribed(topic.as_deref().unwrap_or("stats")),
                WsMessage::StockUpdate { topic, .. } => {
                    let topic_str = topic.as_deref().unwrap_or("general");
                    conn_state_lock.is_subscribed(topic_str) || conn_state_lock.is_subscribed("stocks")
                },
                // Always send connection, pong, and error messages
                WsMessage::Connected { .. } | WsMessage::Pong | WsMessage::Error { .. } => true,
                // Client messages not sent to clients
                WsMessage::Ping | WsMessage::Subscribe { .. } | WsMessage::Unsubscribe { .. } => false,
            };

            drop(conn_state_lock); // Release lock

            if should_send {
                match serde_json::to_string(&msg) {
                    Ok(json) => {
                        if sender.send(Message::Text(json.into())).await.is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        error!("Failed to serialize message: {}", e);
                    }
                }
            }
        }
    });

    // Spawn task to receive messages from client
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if let Message::Text(text) = msg {
                match serde_json::from_str::<WsMessage>(&text) {
                    Ok(WsMessage::Ping) => {
                        let pong = WsMessage::Pong;
                        let _ = state_read.tx.send(pong);
                    }
                    Ok(WsMessage::Subscribe { topics }) => {
                        let mut conn_state_lock = conn_state_arc.lock().await;
                        let added_topics = conn_state_lock.subscribe(topics.clone());
                        info!("Client subscribed to new topics: {:?}", added_topics);

                        let confirm_msg = WsMessage::Notification {
                            message: format!("Subscribed to topics: {}", added_topics.join(", ")),
                            level: "info".to_string(),
                            topic: Some("system".to_string()),
                            user_id: None,
                        };
                        let _ = state_read.tx.send(confirm_msg);
                    }
                    Ok(WsMessage::Unsubscribe { topics }) => {
                        let mut conn_state_lock = conn_state_arc.lock().await;
                        let removed_topics = conn_state_lock.unsubscribe(topics.clone());
                        info!("Client unsubscribed from topics: {:?}", removed_topics);

                        let confirm_msg = WsMessage::Notification {
                            message: format!("Unsubscribed from topics: {}", removed_topics.join(", ")),
                            level: "info".to_string(),
                            topic: Some("system".to_string()),
                            user_id: None,
                        };
                        let _ = state_read.tx.send(confirm_msg);
                    }
                    Ok(msg) => {
                        warn!("Received unexpected message type: {:?}", msg);
                    }
                    Err(e) => {
                        error!("Failed to parse message: {}", e);
                        let error_msg = WsMessage::Error {
                            message: format!("Invalid message format: {}", e),
                        };
                        let _ = state_read.tx.send(error_msg);
                    }
                }
            } else if let Message::Close(_) = msg {
                info!("Client sent close message");
                break;
            }
        }
    });

    // Wait for either task to finish
    tokio::select! {
        _ = (&mut send_task) => {
            recv_task.abort();
            info!("WebSocket send task ended");
        }
        _ = (&mut recv_task) => {
            send_task.abort();
            info!("WebSocket receive task ended");
        }
    }

    info!("WebSocket connection closed");
}

// Helper functions for broadcasting messages
pub fn broadcast_notification(state: &WsState, message: String, level: String) {
    state.broadcast(WsMessage::Notification {
        message,
        level,
        topic: Some("notifications".to_string()),
        user_id: None, // Broadcast to all users
    });
}

pub fn broadcast_notification_to_user(state: &WsState, message: String, level: String, user_id: i64) {
    state.broadcast(WsMessage::Notification {
        message,
        level,
        topic: Some("notifications".to_string()),
        user_id: Some(user_id.to_string()), // User-specific
    });
}

pub fn broadcast_transaction_update(state: &WsState, description: String, amount: String) {
    state.broadcast(WsMessage::TransactionUpdate {
        description,
        amount,
        topic: Some("transactions".to_string()),
        user_id: None, // Broadcast to all users
    });
}

pub fn broadcast_transaction_update_to_user(state: &WsState, description: String, amount: String, user_id: i64) {
    state.broadcast(WsMessage::TransactionUpdate {
        description,
        amount,
        topic: Some("transactions".to_string()),
        user_id: Some(user_id.to_string()), // User-specific
    });
}

pub fn broadcast_account_update(state: &WsState, account_type: String, topic: Option<String>) {
    let topic = topic.or(Some("accounts".to_string()));
    state.broadcast(WsMessage::AccountUpdate {
        account_type,
        topic,
        user_id: None, // Broadcast to all users
    });
}

pub fn broadcast_account_update_to_user(state: &WsState, account_type: String, topic: Option<String>, user_id: i64) {
    let topic = topic.or(Some("accounts".to_string()));
    state.broadcast(WsMessage::AccountUpdate {
        account_type,
        topic,
        user_id: Some(user_id.to_string()), // User-specific
    });
}

pub fn broadcast_stats_update(state: &WsState, data: serde_json::Value, topic: Option<String>) {
    let topic = topic.or(Some("stats".to_string()));
    state.broadcast(WsMessage::StatsUpdate { data, topic });
}

pub fn broadcast_stock_update(
    state: &WsState,
    symbol: String,
    price: f64,
    change: f64,
    change_percent: f64,
    volume: i64,
) {
    let timestamp = chrono::Utc::now().timestamp();
    state.broadcast(WsMessage::StockUpdate {
        symbol: symbol.clone(),
        price,
        change,
        change_percent,
        volume,
        timestamp,
        topic: Some(format!("stocks:{}", symbol.to_lowercase())),
    });
}
