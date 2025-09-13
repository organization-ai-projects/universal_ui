use axum::{Json, extract::ws::Message};
use serde_json::{json, Value};
use shared::rpc::{Envelope, MsgType, ErrorObj};

pub async fn handle_call(mut env: Envelope) -> Envelope {
    let id = env.id;
    let m  = env.method.clone().unwrap_or_default();
    let params = env.params.clone();
    match m.as_str() {
        "load_page" => {
            let page = crate::pages::home::page_home();
            Envelope{ v:1, id, kind:MsgType::Result, method:None,
                      params:serde_json::Value::Null, result:serde_json::to_value(page).unwrap(), error:None }
        }
        "say_hello" => {
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("anonyme");
            Envelope{ v:1, id, kind:MsgType::Result, method:None, params:Value::Null,
                      result: json!({ "state_patch": { "greeting": format!("Salut, {} !", name) } }),
                      error: None }
        }
        _ => Envelope{ v:1, id, kind:MsgType::Error, method:None, params:Value::Null, result:Value::Null,
                       error:Some(ErrorObj{ code:"NO_METHOD".into(), msg:m, data:Value::Null }) }
    }
}
