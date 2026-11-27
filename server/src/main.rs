mod data;
mod routes;

use std::sync::Arc;

use axum::{routing::get, Router};
use tower_http::{
    cors::{Any, CorsLayer},
    services::ServeDir,
};

#[tokio::main]
async fn main() {
    let state = Arc::new(routes::AppState::new());

    // 前端静态目录（Svelte 构建产物 web/dist）
    let web = format!("{}/../web/dist", env!("CARGO_MANIFEST_DIR"));
    println!("静态目录: {}", web);

    // CORS：接口均为公开只读数据，允许任意来源、任意方法跨域访问
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/api/resources", get(routes::resources_list))
        .route("/api/news", get(routes::news_list))
        .route("/api/news/{id}", get(routes::news_detail))
        .route("/api/blog", get(routes::blog_list))
        .route("/api/blog/{id}", get(routes::blog_detail))
        .route("/api/events", get(routes::events_list))
        .route("/api/events/{id}", get(routes::events_detail))
        .with_state(state)
        // 非 API 路径全部回退到静态文件服务（前端）
        .fallback_service(ServeDir::new(&web))
        .layer(cors);

    let port = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000);
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    println!("RustHub 服务已启动: http://localhost:{port}");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("端口绑定失败，请确认端口未被占用");
    axum::serve(listener, app).await.expect("服务运行异常");
}
