use serde::{Serialize, Deserialize};
use serde_json::Value;

#[derive(Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all="lowercase")]
pub enum MsgType { Call, Result, Error, Evt }

#[derive(Serialize, Deserialize)]
pub struct Envelope {
    pub v: u8,
    pub id: Option<u64>,
    #[serde(rename="t")]
    pub kind: MsgType,
    #[serde(rename="m")]
    pub method: Option<String>,
    #[serde(rename="p", default)]
    pub params: Value,
    #[serde(rename="r", default)]
    pub result: Value,
    #[serde(rename="e")]
    pub error: Option<ErrorObj>,
}
#[derive(Serialize, Deserialize)]
pub struct ErrorObj { pub code: String, pub msg: String, #[serde(default)] pub data: Value }
