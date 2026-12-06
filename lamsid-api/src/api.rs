use std::sync::Arc;

use aide::{
    axum::ApiRouter,
    openapi::{Info, OpenApi},
};
use axum::{
    Extension, Json, Router,
    extract::{MatchedPath, Request, State},
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::get,
};
use sqlx::PgPool;
use tower_http::trace::TraceLayer;
use tracing::Span;

/// Shared state handed to every handler.
#[derive(Clone)]
pub struct AppState {
    pool: PgPool,
}

impl AppState {
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Builds the HTTP application: the `OpenAPI` document at `/openapi.json`, the
/// Scalar reference at `/docs` and the `/healthz` probe.
pub fn app(state: AppState) -> Router {
    aide::generate::on_error(|error| tracing::warn!(%error, "OpenAPI generation error"));
    aide::generate::extract_schemas(true);

    let mut api = OpenApi {
        info: Info {
            title: "Lamsid API".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            description: Some(
                "Courses to learn Arabic and Islam. Clients must ignore unknown fields.".to_owned(),
            ),
            ..Info::default()
        },
        ..OpenApi::default()
    };

    ApiRouter::new()
        .finish_api(&mut api)
        .route("/openapi.json", get(openapi))
        .route("/docs", get(docs))
        .route("/healthz", get(healthz))
        .with_state(state)
        .layer(Extension(Arc::new(api)))
        .layer(TraceLayer::new_for_http().make_span_with(request_span))
}

/// Names a request by its route, never by its URI, whose query may carry
/// values that do not belong in the logs.
fn request_span(request: &Request) -> Span {
    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map(MatchedPath::as_str);
    tracing::debug_span!(
        "request",
        method = %request.method(),
        route,
        version = ?request.version(),
    )
}

async fn openapi(Extension(api): Extension<Arc<OpenApi>>) -> impl IntoResponse {
    Json(api)
}

async fn docs() -> Html<&'static str> {
    Html(include_str!("api/docs.html"))
}

async fn healthz(State(state): State<AppState>) -> (StatusCode, &'static str) {
    match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => (StatusCode::OK, "ok"),
        Err(error) => {
            tracing::warn!(%error, "database unreachable");
            (StatusCode::SERVICE_UNAVAILABLE, "database unreachable")
        }
    }
}
