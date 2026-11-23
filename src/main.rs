use axum::{Router, http::StatusCode, routing::get, serve};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/health", get(|| async { StatusCode::OK }));
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    serve(listener, app).await?;
    Ok(())
}
