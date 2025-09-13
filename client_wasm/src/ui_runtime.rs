use shared::rpc::{Envelope, MsgType};
use wasm_bindgen::prelude::*;
use serde_json::json;
thread_local!{ static URL: std::cell::RefCell<String> = std::cell::RefCell::new(String::new()); }

pub fn start(url:&str) -> Result<(), JsValue> {
    URL.with(|u| *u.borrow_mut() = url.into());
    let ws = crate::transport_ws::Ws::connect(url)?;
    let onmsg = wasm_bindgen::closure::Closure::wrap(Box::new(move |e:web_sys::MessageEvent| {
        if let Some(txt) = e.data().as_string() {
            if let Ok(env) = serde_json::from_str::<Envelope>(&txt) {
                match env.kind {
                    MsgType::Result => {
                        if let Ok(doc) = serde_json::from_value(env.result.clone()) {
                            crate::render::rerender(&doc);
                        } else if let Some(patch) = env.result.get("state_patch").and_then(|v| v.as_object()) {
                            crate::render::apply_state_patch(patch);
                        }
                    }
                    MsgType::Evt => { }
                    _ => {}
                }
            }
        }
    }) as Box<dyn FnMut(_)>);
    ws.on_message(onmsg.as_ref().clone());
    onmsg.forget();

    let _ = ws.send(Envelope{ v:1, id:None, kind:MsgType::Call, method:Some("load_page".into()),
        params: json!({ "name":"home" }), result:serde_json::Value::Null, error:None });
    Ok(())
}

pub fn call_action(name:&str) {
    let ws = crate::transport_ws::Ws::connect(&URL.with(|u| u.borrow().clone())).unwrap();
    let _ = ws.send(Envelope{ v:1, id:None, kind:MsgType::Call, method:Some(name.into()),
        params: serde_json::Value::Object(serde_json::Map::new()),
        result:serde_json::Value::Null, error:None });
}
