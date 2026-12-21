pub mod admin;
pub mod auth;
pub mod public;

use axum::{
    extract::DefaultBodyLimit,
    http::{header::CACHE_CONTROL, HeaderValue, StatusCode},
    routing::{get, post, put},
    Json, Router,
};
use serde_json::json;
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    services::{ServeDir, ServeFile},
    set_header::SetResponseHeaderLayer,
    trace::TraceLayer,
};

use crate::AppState;

async fn api_not_found() -> (StatusCode, Json<serde_json::Value>) {
    (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" })))
}

pub fn build_router(state: AppState) -> Router {
    let max_body = state.config.max_upload_bytes.saturating_mul(5);
    let images_dir = state.config.images_dir();
    let static_dir = state.config.static_dir.clone();

    let api_router = Router::new()
        .route("/health", get(public::health))
        .route("/stats", get(public::stats))
        .route("/problems", get(public::list_problems))
        .route("/problems/{id}", get(public::get_problem))
        .route("/auth/login", post(auth::login))
        .route("/auth/me", get(auth::me))
        .route(
            "/admin/images",
            post(admin::upload_images).layer(DefaultBodyLimit::max(max_body)),
        )
        .route("/admin/problems", post(admin::create_problem))
        .route(
            "/admin/problems/{id}",
            put(admin::update_problem).delete(admin::delete_problem),
        )
        .fallback(api_not_found);

    let images_service = ServeDir::new(images_dir);
    let images_router = Router::new()
        .nest_service("/images", images_service)
        .layer(SetResponseHeaderLayer::overriding(
            CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=31536000, immutable"),
        ));

    let mut router = Router::new()
        .nest("/api", api_router)
        .merge(images_router);

    let index_file = static_dir.join("index.html");
    if static_dir.is_dir() && index_file.is_file() {
        let spa_service = ServeDir::new(&static_dir).fallback(ServeFile::new(index_file));
        router = router.fallback_service(spa_service);
    }

    if let Some(origin) = state.config.cors_origin.as_deref() {
        let cors = if origin == "*" {
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any)
        } else if let Ok(val) = origin.parse::<HeaderValue>() {
            CorsLayer::new()
                .allow_origin(val)
                .allow_methods(Any)
                .allow_headers(Any)
        } else {
            CorsLayer::new()
        };
        router = router.layer(cors);
    }

    router
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
