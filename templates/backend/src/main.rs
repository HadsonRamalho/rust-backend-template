pub mod application;
pub mod domain;
pub mod infrastructure;
#[cfg(test)]
pub mod tests;

use crate::infrastructure::web::routes::init_routes;

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() {
    tracing_subscriber::fmt::init();
    let app = init_routes().await;
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3099").await.unwrap();
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    .unwrap();
}
