use axum::body::Body;
use axum::http::{Request, StatusCode};
use day_27::{AppServer, ArticleDto, CreateArticleDto};
use http_body_util::BodyExt;
use tower::ServiceExt;

#[test]
fn smoke_integration_file_ready() {
    assert_eq!(env!("CARGO_PKG_NAME"), "day-27");
}

#[tokio::test]
#[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 27"]
async fn e2e_create_and_list_articles() {
    let server = AppServer::new_in_memory().unwrap();
    let app = server.router();

    let payload = serde_json::to_vec(&CreateArticleDto {
        title: String::from("Rust Optimization Guide"),
    })
    .unwrap();

    let res = app
        .clone()
        .oneshot(
            Request::post("/articles")
                .header("content-type", "application/json")
                .body(Body::from(payload))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);

    let list = app
        .oneshot(Request::get("/articles").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(list.status(), StatusCode::OK);
    let bytes = list.into_body().collect().await.unwrap().to_bytes();
    let items: Vec<ArticleDto> = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].slug, "rust-optimization-guide");
}
