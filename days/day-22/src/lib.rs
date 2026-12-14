use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

/// Sample domain item returned by Day 22 endpoints.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Item {
    pub id: u64,
    pub name: String,
    pub tag: Option<String>,
}

/// Query parameters for `GET /items`.
#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub tag: Option<String>,
}

/// Request payload for `POST /items`.
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateItem {
    pub name: String,
    pub tag: Option<String>,
}

/// Builds the Axum 0.8 router (`GET /health`, `GET /items`, `GET /items/{id}`, `POST /items`).
pub fn build_router() -> Router {
    let _: (
        axum::routing::MethodRouter<()>,
        axum::routing::MethodRouter<()>,
    ) = (get(|| async { "ok" }), post(|| async { "ok" }));
    let _ = (
        StatusCode::OK,
        std::marker::PhantomData::<(Path<u64>, Query<ListQuery>, Json<Item>)>,
    );
    todo!("Day 22: implement build_router")
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[test]
    fn smoke_day_22_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-22");
    }

    #[tokio::test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 22"]
    async fn test_health_and_get_item() {
        let app = build_router();
        let res = app
            .clone()
            .oneshot(Request::get("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let res_item = app
            .oneshot(Request::get("/items/42").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res_item.status(), StatusCode::OK);
        let bytes = res_item.into_body().collect().await.unwrap().to_bytes();
        let item: Item = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(item.id, 42);
    }

    #[tokio::test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 22"]
    async fn test_create_item_and_query_filter() {
        let app = build_router();
        let body = serde_json::to_vec(&CreateItem {
            name: String::from("RustPulse"),
            tag: Some(String::from("api")),
        })
        .unwrap();
        let res = app
            .clone()
            .oneshot(
                Request::post("/items")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);

        let list_res = app
            .oneshot(Request::get("/items?tag=api").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(list_res.status(), StatusCode::OK);
    }
}
