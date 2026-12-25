pub mod config;
pub mod data;
pub mod routes;

use std::sync::Arc;

use axum::{routing::get, Router};
use tower_http::cors::{Any, CorsLayer};

/// 构建完整的 axum 应用。
/// 本地常驻二进制（main.rs）与 Vercel 函数（api/index.rs）共用这一套路由。
pub fn app() -> Router {
    let state = Arc::new(routes::AppState::new());

    Router::new()
        .route("/api/resources", get(routes::resources_list))
        .route("/api/news", get(routes::news_list))
        .route("/api/news/{id}", get(routes::news_detail))
        .route("/api/blog", get(routes::blog_list))
        .route("/api/blog/{id}", get(routes::blog_detail))
        .route("/api/events", get(routes::events_list))
        .route("/api/events/{id}", get(routes::events_detail))
        .route("/api/recruitment", get(routes::recruitment_list))
        .route("/api/recruitment/{id}", get(routes::recruitment_detail))
        .route("/api/history", get(routes::history_index))
        .route("/api/history/{date}", get(routes::history_detail))
        .with_state(state)
        .layer(cors())
}

/// CORS：公开只读数据，允许任意来源跨域访问
fn cors() -> CorsLayer {
    CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any)
}
