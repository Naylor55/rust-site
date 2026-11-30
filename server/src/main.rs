use std::net::SocketAddr;

use rusthub::{app, config};

#[tokio::main]
async fn main() {
    let cfg = config::load();
    let addr = cfg.addr().parse::<SocketAddr>().unwrap_or_else(|_| {
        eprintln!("配置错误: host / port 组合不是合法地址: {}", cfg.addr());
        std::process::exit(1);
    });
    println!("RustHub API 已启动: http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("端口绑定失败，请确认端口未被占用");
    axum::serve(listener, app()).await.expect("服务运行异常");
}
