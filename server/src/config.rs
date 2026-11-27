use std::{env, fs, path::PathBuf};

use serde::Deserialize;

/// 后端运行配置，来源于 config.toml。
/// 字段均可省略，省略时使用默认值。
#[derive(Deserialize)]
pub struct Config {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
}

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_port() -> u16 {
    3000
}

impl Default for Config {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
        }
    }
}

impl Config {
    /// 监听地址，形如 `0.0.0.0:3000`
    pub fn addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

/// 加载配置。
///
/// 配置文件查找顺序：`--config <路径>` → `RUSTHUB_CONFIG` → 可执行文件同目录 →
/// 当前工作目录 → 内置默认值。
///
/// `HOST` / `PORT` 环境变量优先级最高，便于容器等场景覆盖文件配置。
pub fn load() -> Config {
    let mut cfg = match locate() {
        Some(path) => {
            let text = fs::read_to_string(&path)
                .unwrap_or_else(|e| fail(&format!("读取 {} 失败: {e}", path.display())));
            let cfg = toml::from_str(&text)
                .unwrap_or_else(|e| fail(&format!("解析 {} 失败:\n{e}", path.display())));
            println!("配置文件: {}", path.display());
            cfg
        }
        None => {
            println!("未找到 config.toml，使用内置默认配置");
            Config::default()
        }
    };

    if let Ok(v) = env::var("HOST") {
        cfg.host = v;
    }
    if let Ok(v) = env::var("PORT") {
        match v.parse() {
            Ok(port) => cfg.port = port,
            Err(_) => fail(&format!("环境变量 PORT 不是合法端口号: {v}")),
        }
    }

    cfg
}

/// 定位配置文件；全部未命中时返回 None。
fn locate() -> Option<PathBuf> {
    let args: Vec<String> = env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--config") {
        let path = args
            .get(i + 1)
            .unwrap_or_else(|| fail("--config 后缺少文件路径"));
        return Some(PathBuf::from(path));
    }

    if let Ok(path) = env::var("RUSTHUB_CONFIG") {
        return Some(PathBuf::from(path));
    }

    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let path = dir.join("config.toml");
            if path.is_file() {
                return Some(path);
            }
        }
    }

    let path = PathBuf::from("config.toml");
    path.is_file().then_some(path)
}

fn fail(msg: &str) -> ! {
    eprintln!("配置错误: {msg}");
    std::process::exit(1);
}
