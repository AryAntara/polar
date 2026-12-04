//! Entry point: initialize logging, build the app, and serve the listener.
use polar::{app, bootstrap, config::logger};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _guard = logger::watch();

    let (parts, background) = bootstrap::build().await?;
    let bind_address = format!("{}:{}", parts.state.config.host, parts.state.config.port);
    let listener = tokio::net::TcpListener::bind(&bind_address).await?;
    let app = app::router(parts.state, parts.auth_layer);

    tracing::info!("Server running on {}", bind_address);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    tracing::info!("HTTP server stopped, shutting down background tasks");
    background.shutdown().await;
    tracing::info!("Shutdown complete");

    Ok(())
}

/// Resolve on Ctrl+C or SIGTERM so the server can drain in-flight requests.
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
