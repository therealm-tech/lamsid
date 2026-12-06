use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use lamsid_api::{AppState, app};
use sqlx::PgPool;
use tower::ServiceExt;

async fn get(router: Router, uri: &str) -> (StatusCode, Option<String>, Vec<u8>) {
    let response = router
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .map(|value| value.to_str().unwrap().to_owned());
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, content_type, body.to_vec())
}

#[sqlx::test]
async fn reports_healthy_with_a_reachable_database(pool: PgPool) {
    let (status, _, body) = get(app(AppState::new(pool)), "/healthz").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, b"ok");
}

#[sqlx::test]
async fn reports_unhealthy_once_the_database_is_gone(pool: PgPool) {
    let router = app(AppState::new(pool.clone()));
    pool.close().await;
    let (status, _, _) = get(router, "/healthz").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
}

#[sqlx::test]
async fn serves_the_openapi_document(pool: PgPool) {
    let (status, content_type, body) = get(app(AppState::new(pool)), "/openapi.json").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(content_type.as_deref(), Some("application/json"));
    let document: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(document["info"]["title"], "Lamsid API");
    assert_eq!(document["info"]["version"], env!("CARGO_PKG_VERSION"));
}

#[sqlx::test]
async fn keeps_the_health_probe_out_of_the_openapi_document(pool: PgPool) {
    let (_, _, body) = get(app(AppState::new(pool)), "/openapi.json").await;
    let document: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(document["paths"].get("/healthz").is_none());
}

#[sqlx::test]
async fn renders_the_reference_with_scalar(pool: PgPool) {
    let (status, content_type, body) = get(app(AppState::new(pool)), "/docs").await;
    assert_eq!(status, StatusCode::OK);
    assert!(content_type.unwrap().starts_with("text/html"));
    let page = String::from_utf8(body).unwrap();
    assert!(page.contains("@scalar/api-reference@"));
    assert!(page.contains(r#"data-url="openapi.json""#));
}
