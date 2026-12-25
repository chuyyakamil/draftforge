use std::net::SocketAddr;
use std::path::PathBuf;

use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;

use draftforge_server::api::{AppState, build_router};
use draftforge_server::grid::build_grid_client_from_env;

fn locate_web_dist() -> Option<PathBuf> {
    if let Ok(env_dir) = std::env::var("DRAFTFORGE_WEB_DIR") {
        let p = PathBuf::from(env_dir);
        if p.join("index.html").is_file() {
            return Some(p);
        }
    }
    let mut candidates = vec![PathBuf::from("web/dist"), PathBuf::from("../web/dist")];
    if let Ok(exe) = std::env::current_exe() {
        for ancestor in exe.ancestors().skip(1).take(5) {
            candidates.push(ancestor.join("web/dist"));
        }
    }
    candidates
        .into_iter()
        .find(|p| p.join("index.html").is_file())
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let grid = build_grid_client_from_env();
    let mode = grid.mode();
    let endpoint = grid.endpoint().to_string();
    let web_dist = locate_web_dist();

    let host: std::net::IpAddr = std::env::var("HOST")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(std::net::IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED));
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8790);

    let router = build_router(AppState { grid }, web_dist.clone());
    let addr = SocketAddr::new(host, port);
    let listener = TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");

    info!(
        "DraftForge server listening on http://{addr} | mode={mode:?} | grid={endpoint} | web_dist={:?}",
        web_dist
    );

    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("server exited unexpectedly");
}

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
