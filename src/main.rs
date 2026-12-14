// A minimal Axum web app for SPARC Cloud: /healthz for the platform, / for a page.
use axum::{Router, response::Html, routing::get};

const PAGE: &str = "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>Rust + Axum on SPARC Cloud</title></head>\
<body><h1>Hello from Rust and Axum</h1><p>Edit src/main.rs, commit, and push to deploy.</p></body></html>";

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/healthz", get(|| async { "ok\n" }))
        .route("/", get(|| async { Html(PAGE) }));

    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .expect("bind the port");
    axum::serve(listener, app).await.expect("serve");
}
