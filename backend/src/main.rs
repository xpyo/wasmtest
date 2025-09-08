use axum::{
    extract::Json,
    routing::{get, post},
    Router,
};
use serde::Deserialize;
use std::net::SocketAddr;
use wasmedge_sdk::{Vm, config::ConfigBuilder};
use libsql::Database;

mod routes;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    // Connect to libSQL
    let db = Database::connect("http://db:8080").unwrap();

    // Build app state
    let app = Router::new()
        .route("/", get(|| async { "Backend running 🚀" }))
        .route("/exec", post(routes::exec))
        .with_state(db);

    let addr = SocketAddr::from(([0, 0, 0, 0], 4000));
    tracing::info!("Listening on {}", addr);
    axum::serve(tokio::net::TcpListener::bind(addr).await.unwrap(), app)
        .await
        .unwrap();
}
