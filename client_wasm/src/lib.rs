mod transport_ws; mod render; pub mod ui_runtime;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    render::mount("#app");
    ui_runtime::start("ws://127.0.0.1:8080/rpc")
}
