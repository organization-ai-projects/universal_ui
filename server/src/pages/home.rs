use shared::expr::Expr;
use crate::ui_builder::Ui;

pub fn page_home() -> shared::ui_ast::UiDoc {
    let mut ui = Ui::new();
    ui.div(Some("wrap"), Some("p-4"), None, |ui| {
        ui.h(1, "UI WS-native + fonctions verbeuses");
        ui.p("Aucune écriture JSON/RON; tout est compilé serveur.");
        ui.div(Some("form"), None, None, |ui| {
            ui.label("Ton nom :");
            ui.input_text("name", Some("Tape ton nom"), Some("name"));
        });
        ui.button("Dire bonjour", Some("say_hello"), Some(Expr::IsSet{ key:"name".into() }));
        ui.p("{{state.greeting}}");
    });
    ui.finish("home")
}
