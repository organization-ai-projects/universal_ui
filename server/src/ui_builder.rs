use shared::ui_ast::{Node, Props, UiDoc};
use shared::expr::Expr;

pub struct Ui { stack: Vec<Vec<Node>> }
impl Ui {
    pub fn new() -> Self { Self { stack: vec![vec![]] } }
    fn push(&mut self, n: Node) { self.stack.last_mut().unwrap().push(n) }
    fn with_children(&mut self, props: Props, f: impl FnOnce(&mut Ui)) -> (Props, Vec<Node>) {
        self.stack.push(vec![]);
        f(self);
        let children = self.stack.pop().unwrap();
        (props, children)
    }

    pub fn div(&mut self, id: impl Into<Option<&str>>, class: impl Into<Option<&str>>,
               visible: Option<Expr>, f: impl FnOnce(&mut Ui)) {
        let props = Props{ id:id.into().map(str::to_string), class:class.into().map(str::to_string),
                           text:None, placeholder:None, visible_if:visible };
        let (props, children) = self.with_children(props, f);
        self.push(Node::Div { props, children });
    }
    pub fn h(&mut self, level:u8, text:&str) { self.push(Node::H{ level, props:Props{
        id:None, class:None, text:Some(text.into()), placeholder:None, visible_if:None }});
    }
    pub fn p(&mut self, text:&str) { self.push(Node::P{ props:Props{
        id:None, class:None, text:Some(text.into()), placeholder:None, visible_if:None }});
    }
    pub fn label(&mut self, text:&str){ self.push(Node::Label{ props:Props{
        id:None, class:None, text:Some(text.into()), placeholder:None, visible_if:None }});
    }
    pub fn input_text(&mut self, id:&str, placeholder:Option<&str>, bind:Option<&str>) {
        self.push(Node::Input{ props:Props{
            id:Some(id.into()), class:None, text:None, placeholder:placeholder.map(str::to_string),
            visible_if:None }, bind: bind.map(str::to_string) });
    }
    pub fn button(&mut self, label:&str, action:Option<&str>, visible:Option<Expr>) {
        self.push(Node::Button{ props:Props{
            id:None, class:None, text:Some(label.into()), placeholder:None, visible_if:visible },
            on_click: action.map(|a| format!("action:{a}")) });
    }
    pub fn finish(self, name:&str) -> UiDoc {
        UiDoc{ name:name.into(), body: Node::Div{
            props:Props{ id:Some("root".into()), class:None, text:None, placeholder:None, visible_if:None },
            children: self.stack.into_iter().next().unwrap()
        }}
    }
}
