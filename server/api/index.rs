// Vercel Functions 入口：/api/* 的请求经 vercel.json 的 rewrite 转到此函数，
// axum Router 按原始路径匹配，因此路由定义与本地常驻版本完全一致。
use rusthub::app;
use tower::ServiceBuilder;
use vercel_runtime::{axum::VercelLayer, run, Error};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let service = ServiceBuilder::new().layer(VercelLayer::new()).service(app());
    run(service).await
}
