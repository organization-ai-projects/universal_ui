use axum::{extract::ws::{WebSocket, Message}, response::IntoResponse, extract::WebSocketUpgrade};
use shared::rpc::Envelope;

pub async fn ws(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle)
}
async fn handle(mut sock: WebSocket) {
    while let Some(Ok(Message::Text(txt))) = sock.recv().await {
        let env: Envelope = match serde_json::from_str(&txt) { Ok(v) => v, Err(_) => continue };
        let out = crate::actions::handle_call(env).await;
        let _ = sock.send(Message::Text(serde_json::to_string(&out).unwrap())).await;
    }
}
