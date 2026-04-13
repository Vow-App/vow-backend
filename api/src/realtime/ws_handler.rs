//! Authenticated WebSocket: subscribe to a match room, receive `new_message` JSON pushed from the hub.

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::JwtValidator;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct WsAuthQuery {
    pub token: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ClientFrame {
    Subscribe { match_id: Uuid },
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ServerFrame {
    Subscribed { match_id: Uuid },
    Error { code: String, message: String },
}

fn bearer_from_headers(headers: &HeaderMap) -> Option<String> {
    let auth = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())?;
    let token = auth
        .strip_prefix("Bearer ")
        .or_else(|| auth.strip_prefix("bearer "))?
        .trim();
    if token.is_empty() {
        return None;
    }
    Some(token.to_string())
}

fn resolve_token(q: &WsAuthQuery, headers: &HeaderMap) -> Option<String> {
    if let Some(ref t) = q.token {
        let t = t.trim();
        if !t.is_empty() {
            return Some(t.to_string());
        }
    }
    bearer_from_headers(headers)
}

fn authenticate(validator: &JwtValidator, q: &WsAuthQuery, headers: &HeaderMap) -> Option<Uuid> {
    let token = resolve_token(q, headers)?;
    validator.user_id_from_token(&token)
}

pub async fn ws_upgrade(
    ws: WebSocketUpgrade,
    Query(q): Query<WsAuthQuery>,
    State(state): State<AppState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let Some(validator) = state.jwt.as_ref() else {
        return (
            axum::http::StatusCode::UNAUTHORIZED,
            "JWT is not configured (set JWT_JWKS_URL for WebSocket auth)",
        )
            .into_response();
    };
    let Some(user_id) = authenticate(validator, &q, &headers) else {
        return (
            axum::http::StatusCode::UNAUTHORIZED,
            "missing or invalid token (use ?token=… or Authorization: Bearer)",
        )
            .into_response();
    };
    ws.on_upgrade(move |socket| handle_socket(socket, state, user_id))
}

async fn send_json(socket: &mut WebSocket, frame: &ServerFrame) -> bool {
    let Ok(text) = serde_json::to_string(frame) else {
        return false;
    };
    socket.send(Message::Text(text.into())).await.is_ok()
}

async fn handle_socket(mut socket: WebSocket, state: AppState, user_id: Uuid) {
    let first = loop {
        match socket.recv().await {
            Some(Ok(Message::Text(t))) => break t,
            Some(Ok(Message::Ping(p))) => {
                let _ = socket.send(Message::Pong(p)).await;
            }
            Some(Ok(Message::Close(_))) | None => return,
            Some(Ok(Message::Pong(_))) | Some(Ok(Message::Binary(_))) => continue,
            Some(Err(_)) => return,
        }
    };

    let frame: ClientFrame = match serde_json::from_str(&first) {
        Ok(f) => f,
        Err(e) => {
            let _ = send_json(
                &mut socket,
                &ServerFrame::Error {
                    code: "invalid_frame".into(),
                    message: format!("expected subscribe JSON: {e}"),
                },
            )
            .await;
            return;
        }
    };

    let ClientFrame::Subscribe { match_id } = frame;

    let allowed = match state.services.match_.get_match(match_id).await {
        Ok(Some(m)) => m.user_one_id == user_id || m.user_two_id == user_id,
        _ => false,
    };

    if !allowed {
        let _ = send_json(
            &mut socket,
            &ServerFrame::Error {
                code: "forbidden".into(),
                message: "not a participant of this match".into(),
            },
        )
        .await;
        return;
    }

    let mut rx = state.ws_hub.subscribe(match_id).await;
    if !send_json(&mut socket, &ServerFrame::Subscribed { match_id }).await {
        return;
    }

    loop {
        tokio::select! {
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Ping(p))) => {
                        let _ = socket.send(Message::Pong(p)).await;
                    }
                    Some(Ok(Message::Close(_))) | None => return,
                    Some(Ok(Message::Pong(_))) => {}
                    Some(Ok(Message::Text(_))) | Some(Ok(Message::Binary(_))) => {
                        let _ = send_json(
                            &mut socket,
                            &ServerFrame::Error {
                                code: "unsupported".into(),
                                message: "only subscribe is handled on this connection".into(),
                            },
                        ).await;
                    }
                    Some(Err(_)) => return,
                }
            }
            pushed = rx.recv() => {
                match pushed {
                    Ok(text) => {
                        if socket.send(Message::Text(text.into())).await.is_err() {
                            return;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => return,
                }
            }
        }
    }
}
