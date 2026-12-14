use axum::Router;
use serde::Serialize;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

/// Parsed server runtime configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub log_level: String,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: String::from("127.0.0.1"),
            port: 3000,
            log_level: String::from("info"),
        }
    }
}

impl ServerConfig {
    /// Parses configuration from explicit key-value pairs (safe for Edition 2024 tests).
    pub fn from_pairs(_pairs: &[(&str, &str)]) -> Result<Self, String> {
        todo!("Day 25: implement ServerConfig::from_pairs")
    }
}

/// Structured response payload for `GET /health`.
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: String,
}

/// Initializes global `tracing` subscriber idempotently.
pub fn init_tracing(_default_filter: &str) {
    let _ = tracing_subscriber::EnvFilter::new("info");
    todo!("Day 25: implement init_tracing")
}

/// Builds an instrumented Axum router with `TraceLayer` and `CorsLayer`.
pub fn build_instrumented_router(_service_name: &str) -> Router {
    let _ = (TraceLayer::new_for_http(), CorsLayer::permissive());
    let _ = tracing::Level::INFO;
    todo!("Day 25: implement build_instrumented_router")
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    #[test]
    fn smoke_day_25_ready() {
        assert_eq!(ServerConfig::default().port, 3000);
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 25"]
    fn test_server_config_from_pairs() {
        let cfg = ServerConfig::from_pairs(&[
            ("HOST", "0.0.0.0"),
            ("PORT", "8080"),
            ("LOG_LEVEL", "debug"),
        ])
        .unwrap();
        assert_eq!(cfg.host, "0.0.0.0");
        assert_eq!(cfg.port, 8080);
        assert_eq!(cfg.log_level, "debug");

        assert!(ServerConfig::from_pairs(&[("PORT", "invalid")]).is_err());
    }

    #[tokio::test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 25"]
    async fn test_instrumented_health_and_cors() {
        init_tracing("info");
        let app = build_instrumented_router("rustpulse");
        let res = app
            .oneshot(
                Request::get("/health")
                    .header("origin", "http://localhost:5173")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert!(res.headers().contains_key("access-control-allow-origin"));
    }
}
