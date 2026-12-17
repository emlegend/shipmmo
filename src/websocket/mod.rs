//! WebSocket multiplayer networking module (Phase 7).

pub mod messages;
pub mod visibility;

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Query, State,
    },
    http::{header::AUTHORIZATION, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use futures::{SinkExt, StreamExt};
use serde::Deserialize;
use sqlx::PgPool;
use tokio::sync::broadcast;
use tracing::{info, warn};
use uuid::Uuid;

use crate::{
    auth::{middleware::extract_bearer_token, service::validate_session},
    persistence,
    world::{RuntimeShipState, WorldState},
};

use messages::{ClientMessage, ServerMessage};
use visibility::{nearby_ships, DEFAULT_VISIBILITY_RADIUS};

/// Shared state for WebSocket connections.
#[derive(Clone)]
pub struct WsState {
    /// Database pool for session validation and disconnect persistence.
    pub pool: PgPool,
    /// Shared in-memory world state.
    pub world: WorldState,
    /// Broadcast channel emitting world snapshots each simulation tick.
    pub broadcast_tx: broadcast::Sender<Vec<RuntimeShipState>>,
}

/// Optional query parameters for `/ws`.
#[derive(Debug, Deserialize)]
pub struct WsQuery {
    /// Session token passed as `?token=<token>` when headers are unavailable.
    pub token: Option<String>,
}

/// Extracts a session token from `Authorization: Bearer <token>` or `?token=<token>`.
pub fn extract_ws_token(headers: &HeaderMap, query: &WsQuery) -> Option<String> {
    if let Some(auth_val) = headers.get(AUTHORIZATION).and_then(|v| v.to_str().ok()) {
        if let Some(token) = extract_bearer_token(auth_val) {
            return Some(token.to_string());
        }
    }
    query
        .token
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(ToString::to_string)
}

/// `GET /ws` WebSocket upgrade endpoint (P067, P068).
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<WsState>,
    headers: HeaderMap,
    Query(query): Query<WsQuery>,
) -> Response {
    let Some(token) = extract_ws_token(&headers, &query) else {
        return (StatusCode::UNAUTHORIZED, "unauthorized").into_response();
    };

    let Ok(user) = validate_session(&state.pool, &token).await else {
        return (StatusCode::UNAUTHORIZED, "unauthorized").into_response();
    };

    let ship = match persistence::restore_ship_for_user(&state.pool, user.user_id).await {
        Ok(Some(ship)) => ship,
        Ok(None) => return (StatusCode::NOT_FOUND, "no ship found for player").into_response(),
        Err(err) => {
            warn!("failed to restore ship on ws connect: {err}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "internal server error").into_response();
        }
    };

    ws.on_upgrade(move |socket| handle_socket(socket, state, ship))
}

/// Handles an authenticated WebSocket connection lifecycle (P071–P075).
async fn handle_socket(socket: WebSocket, state: WsState, ship: RuntimeShipState) {
    let ship_id: Uuid = ship.ship_id;
    let initial_pos = ship.position;
    let initial_rot = ship.rotation;

    state.world.add_ship(ship);
    info!("ship {ship_id} joined the world");

    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.broadcast_tx.subscribe();

    let welcome = ServerMessage::Welcome {
        ship_id,
        position: initial_pos,
        rotation: initial_rot,
    };
    if let Ok(json) = serde_json::to_string(&welcome) {
        if sender.send(Message::Text(json)).await.is_err() {
            cleanup_disconnect(&state, ship_id).await;
            return;
        }
    }

    loop {
        tokio::select! {
            incoming = receiver.next() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        match serde_json::from_str::<ClientMessage>(&text) {
                            Ok(ClientMessage::Ping) => {
                                if let Ok(json) = serde_json::to_string(&ServerMessage::Pong) {
                                    if sender.send(Message::Text(json)).await.is_err() {
                                        break;
                                    }
                                }
                            }
                            Ok(msg) => {
                                if let Some(input) = msg.to_movement_input() {
                                    state.world.set_input(ship_id, input);
                                }
                            }
                            Err(_) => {
                                let err_msg = ServerMessage::Error {
                                    message: "invalid message format".into(),
                                };
                                if let Ok(json) = serde_json::to_string(&err_msg) {
                                    let _ = sender.send(Message::Text(json)).await;
                                }
                            }
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(_)) => break,
                    _ => {}
                }
            }
            tick = rx.recv() => {
                match tick {
                    Ok(all_ships) => {
                        if let Some(self_ship) = state.world.get_ship(ship_id) {
                            let visible = nearby_ships(
                                self_ship.position,
                                &all_ships,
                                DEFAULT_VISIBILITY_RADIUS,
                            );
                            let msg = ServerMessage::WorldState { ships: visible };
                            if let Ok(json) = serde_json::to_string(&msg) {
                                if sender.send(Message::Text(json)).await.is_err() {
                                    break;
                                }
                            }
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        }
    }

    cleanup_disconnect(&state, ship_id).await;
}

/// Persists ship state and removes the ship from `WorldState` on disconnect (P072, P083).
async fn cleanup_disconnect(state: &WsState, ship_id: Uuid) {
    if let Some(ship) = state.world.remove_ship(ship_id) {
        if let Err(err) = persistence::save_ship_state(&state.pool, &ship).await {
            warn!("failed to persist ship {ship_id} on disconnect: {err}");
        }
        info!("ship {ship_id} left the world");
    }
}

/// Builds the `/ws` router.
pub fn router(state: WsState) -> Router {
    Router::new()
        .route("/ws", get(ws_handler))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn extract_ws_token_prefers_bearer_header_then_query() {
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, HeaderValue::from_static("Bearer hdr-tok"));
        let query = WsQuery {
            token: Some("qry-tok".into()),
        };
        assert_eq!(
            extract_ws_token(&headers, &query),
            Some("hdr-tok".to_string())
        );

        let empty_headers = HeaderMap::new();
        assert_eq!(
            extract_ws_token(&empty_headers, &query),
            Some("qry-tok".to_string())
        );
        assert_eq!(
            extract_ws_token(&empty_headers, &WsQuery { token: None }),
            None
        );
    }
}
