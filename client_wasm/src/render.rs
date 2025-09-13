use shared::{ui_ast::{Node, Props, UiDoc}, expr, rpc::{Envelope, MsgType}};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlInputElement};
use std::cell::RefCell;

thread_local!{
    static STATE: RefCell<serde_json::Map<String, serde_json::Value>> = RefCell::new(serde_json::Map::new());
    static ROOT: RefCell<Option<Element>> = RefCell::new(None);
}

fn visible(props:&Props) -> bool {
    STATE.with(|s| match &props.visible_if { Some(e)=>expr::eval(e, &s.borrow()), None=>true })
}

pub fn mount(root_selector:&str) {
    let doc = web_sys::window().unwrap().document().unwrap();
    let el = doc.query_selector(root_selector).unwrap().expect("root");
    ROOT.with(|r| *r.borrow_mut() = Some(el));
}

pub fn rerender(doc: &UiDoc) {
    let document = web_sys::window().unwrap().document().unwrap();
    ROOT.with(|r| {
        let root = r.borrow().as_ref().unwrap().clone();
        while let Some(c) = root.first_child(){ root.remove_child(&c).ok(); }
        render_node(&document, &root, &doc.body);
    });
}

fn render_node(doc:&web_sys::Document, parent:&Element, node:&Node) {
    match node {
        Node::Div{props,children} => if visible(props) {
            let el = doc.create_element("div").unwrap();
            if let Some(id)=&props.id { el.set_id(id); }
            if let Some(c)=&props.class { el.set_attribute("class", c).ok(); }
            parent.append_child(&el).ok();
            for ch in children { render_node(doc, &el, ch); }
        },
        Node::H{level,props} => if visible(props) {
            let tag = match level {1=>"h1",2=>"h2",3=>"h3",4=>"h4",5=>"h5",_=>"h6"};
            let el = doc.create_element(tag).unwrap();
            if let Some(t)=&props.text { el.set_text_content(Some(t)); }
            parent.append_child(&el).ok();
        },
        Node::P{props} | Node::Label{props} => if visible(props) {
            let tag = if matches!(node, Node::Label{..}) { "label" } else { "p" };
            let el = doc.create_element(tag).unwrap();
            if let Some(t)=&props.text { el.set_text_content(Some(&subst(t))); }
            parent.append_child(&el).ok();
        },
        Node::Input{props, bind} => if visible(props) {
            let el = doc.create_element("input").unwrap();
            if let Some(id)=&props.id { el.set_id(id); }
            if let Some(ph)=&props.placeholder { el.set_attribute("placeholder", ph).ok(); }
            if let Some(k)=bind {
                let key = k.clone();
                let input: HtmlInputElement = el.clone().dyn_into().unwrap();
                let closure = wasm_bindgen::closure::Closure::wrap(Box::new(move |_e:web_sys::Event| {
                    STATE.with(|s| { s.borrow_mut().insert(key.clone(), serde_json::Value::String(input.value())); });
                }) as Box<dyn FnMut(_)>);
                el.add_event_listener_with_callback("input", closure.as_ref().unchecked_ref()).unwrap();
                closure.forget();
            }
            parent.append_child(&el).ok();
        },
        Node::Button{props, on_click} => if visible(props) {
            let el = doc.create_element("button").unwrap();
            if let Some(t)=&props.text { el.set_text_content(Some(t)); }
            if let Some(act)=on_click {
                let name = act.strip_prefix("action:").unwrap_or("").to_string();
                let closure = wasm_bindgen::closure::Closure::wrap(Box::new(move |_e:web_sys::Event| {
                    crate::ui_runtime::call_action(&name);
                }) as Box<dyn FnMut(_)>);
                el.add_event_listener_with_callback("click", closure.as_ref().unchecked_ref()).unwrap();
                closure.forget();
            }
            parent.append_child(&el).ok();
        },
    }
}

fn subst(t:&str)->String{
    if let Some(k) = t.strip_prefix("{{state.").and_then(|s| s.strip_suffix("}}")) {
        STATE.with(|s| s.borrow().get(k).and_then(|v| v.as_str()).unwrap_or("").to_string())
    } else { t.to_string() }
}

pub fn apply_state_patch(patch:&serde_json::Map<String, serde_json::Value>) {
    STATE.with(|s| s.borrow_mut().extend(patch.clone()));
}
