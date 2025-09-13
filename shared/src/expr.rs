use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Expr {
    True,
    False,
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Eq { key: String, value: Value },
    Ne { key: String, value: Value },
    IsSet { key: String },
}

pub fn eval(expr: &Expr, state: &serde_json::Map<String, Value>) -> bool {
    use Expr::*;
    match expr {
        True => true,
        False => false,
        Not(a) => !eval(a, state),
        And(a, b) => eval(a, state) && eval(b, state),
        Or(a, b) => eval(a, state) || eval(b, state),
        Eq { key, value } => state.get(key).map(|v| v == value).unwrap_or(false),
        Ne { key, value } => state.get(key).map(|v| v != value).unwrap_or(true),
        IsSet { key } => match state.get(key) {
            Some(Value::String(s)) => !s.is_empty(),
            Some(Value::Bool(b)) => *b,
            Some(Value::Null) | None => false,
            _ => true,
        },
    }
}
