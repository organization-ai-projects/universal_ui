use crate::expr::Expr;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UiDoc {
    pub name: String,
    pub body: Node,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Props {
    pub id: Option<String>,
    pub class: Option<String>,
    pub text: Option<String>,
    pub placeholder: Option<String>,
    pub visible_if: Option<Expr>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum Node {
    Div {
        props: Props,
        children: Vec<Node>,
    },
    H {
        level: u8,
        props: Props,
    },
    P {
        props: Props,
    },
    Label {
        props: Props,
    },
    Input {
        props: Props,
        bind: Option<String>,
    },
    Button {
        props: Props,
        on_click: Option<String>,
    },
}
