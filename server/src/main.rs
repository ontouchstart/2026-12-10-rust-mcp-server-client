use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use tokio_util::sync::CancellationToken;
use std::sync::Arc;

mod mcp_tools;

use rmcp::{
    transport::streamable_http_server::{
        StreamableHttpService, StreamableHttpServerConfig, session::local::LocalSessionManager,
    },
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let ct = CancellationToken::new();

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any)
        .allow_credentials(false)
        .max_age(std::time::Duration::from_secs(3600));

    let config = StreamableHttpServerConfig::default()
        .with_cancellation_token(ct.child_token())
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_allowed_hosts(["localhost", "127.0.0.1", "server"]);
    
    let mcp_service = StreamableHttpService::new(
        || Ok(Arc::new(mcp_tools::MarketingTools)),
        LocalSessionManager::default().into(),
        config,
    );

    let app = axum::Router::new()
        .route_service("/mcp", mcp_service)
        .layer(cors);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            tokio::signal::ctrl_c().await.unwrap();
            ct.cancel();
        })
        .await?;

    Ok(())
}
