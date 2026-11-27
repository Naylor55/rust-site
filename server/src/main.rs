mod config;
mod data;
mod routes;

use std::sync::Arc;

use axum::{routing::get, Router};
use tower_http::cors::{Any, CorsLayer};

#[tokio::main]
async fn main() {
    let state = Arc::new(routes::AppState::new());

    // CORS：前后端分离部署，接口为公开只读数据，允许任意来源、任意方法跨域访问
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // 纯 API 服务，不托管任何前端静态文件
    let app = Router::new()
        .route("/api/resources", get(routes::resources_list))
        .route("/api/news", get(routes::news_list))
        .route("/api/news/{id}", get(routes::news_detail))
        .route("/api/blog", get(routes::blog_list))
        .route("/api/blog/{id}", get(routes::blog_detail))
        .route("/api/events", get(routes::events_list))
        .route("/api/events/{id}", get(routes::events_detail))
        .with_state(state)
        .layer(cors);

    let cfg = config::load();
    let addr = cfg
        .addr()
        .parse::<std::net::SocketAddr>()
        .unwrap_or_else(|_| {
            eprintln!("配置错误: host / port 组合不是合法地址: {}", cfg.addr());
            std::process::exit(1);
        });
    println!("RustHub API 已启动: http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("端口绑定失败，请确认端口未被占用");
    axum::serve(listener, app).await.expect("服务运行异常");
}
