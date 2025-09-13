use wasm_bindgen::prelude::*;
use web_sys::WebSocket;
use shared::rpc::Envelope;

pub struct Ws { ws: WebSocket, next_id: std::cell::Cell<u64> }

impl Ws {
    pub fn connect(url:&str) -> Result<Self, JsValue> {
        let ws = WebSocket::new(url)?; Ok(Self{ ws, next_id: std::cell::Cell::new(1) })
    }
    pub fn send(&self, mut env: Envelope) -> Result<(), JsValue> {
        if env.id.is_none() { let n = self.next_id.get(); self.next_id.set(n+1); env.id = Some(n); }
        self.ws.send_with_str(&serde_json::to_string(&env).unwrap())
    }
    pub fn on_message(&self, f: js_sys::Function) { self.ws.set_onmessage(Some(f.as_ref().unchecked_ref())); }
}
