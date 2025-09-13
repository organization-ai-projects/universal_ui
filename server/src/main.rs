mod ws; mod actions; mod ui_builder; mod pages { pub mod home; }

use axum::{routing::get, Router};
#[tokio::main] async fn main() {
    let app = Router::new().route("/rpc", get(ws::ws));
    axum::Server::bind(&"0.0.0.0:8080".parse().unwrap())
        .serve(app.into_make_service()).await.unwrap();
}
