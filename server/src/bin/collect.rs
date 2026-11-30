// 每日数据采集：Rust 官方博客 RSS + This Week in Rust + CSDN 专栏 + GitHub 热门项目
// 用法：cargo run --bin collect
// 由 .github/workflows/collect.yml 每日调用，结果提交为 server/data/*.json
use std::{
    fs,
    io::Read,
    path::PathBuf,
    time::Duration,
};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

const NEWS_FEEDS: &[(&str, &str, &str)] = &[
    ("https://blog.rust-lang.org/feed.xml", "release", "版本发布"),
    ("https://this-week-in-rust.org/rss.xml", "eco", "生态"),
    ("https://blog.rust-lang.org/inside-rust/feed.xml", "community", "社区"),
];

const CSDN_RSS: &str = "https://blog.csdn.net/naylor_5/rss/list";
const GITHUB_SEARCH: &str =
    "https://api.github.com/search/repositories?q=language:rust+stars:%3E200&sort=stars&order=desc&per_page=12";

#[derive(Serialize, Deserialize)]
struct News {
    id: i32,
    date: String,
    day: String,
    year: String,
    cat: String,
    cat_label: String,
    title: String,
    summary: String,
    source_url: String,
    content: String,
}

#[derive(Serialize)]
struct BlogPost {
    id: i32,
    date: String,
    title: String,
    excerpt: String,
    tag: String,
    author: String,
    read_time: String,
    source_url: String,
    content: String,
}

#[derive(Serialize, Deserialize)]
struct Resource {
    id: i32,
    name: String,
    url: String,
    desc: String,
    cat: String,
    tag: String,
    tag_color: String,
}

// 历史快照：每天一条，永久保留
#[derive(Serialize, Deserialize)]
struct HistoryDay {
    date: String,
    news: Vec<News>,
    trending: Vec<Resource>,
}

#[derive(Serialize, Deserialize)]
struct History {
    days: Vec<HistoryDay>,
}

#[derive(Deserialize)]
struct GhSearch {
    items: Vec<GhRepo>,
}

#[derive(Deserialize)]
struct GhRepo {
    full_name: String,
    html_url: String,
    description: Option<String>,
    stargazers_count: u64,
}

fn main() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data");
    fs::create_dir_all(&dir).expect("创建 data 目录失败");

    let news = collect_news(&dir);
    collect_blog(&dir);
    let trending = collect_trending(&dir);
    update_history(&dir, news, trending);
}

// ---------- 历史：追加当天完整快照 ----------

fn update_history(dir: &PathBuf, news: Option<Vec<News>>, trending: Option<Vec<Resource>>) {
    // 两个来源都失败时跳过，避免写入空快照
    if news.is_none() && trending.is_none() {
        eprintln!("新闻与热门均未采集到，跳过历史快照");
        return;
    }

    let today = Utc::now().format("%Y-%m-%d").to_string();
    let path = dir.join("history.json");

    // 读取已有历史；文件不存在或损坏时从空开始（日常文件仍保留当日数据）
    let mut history: History = fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(History { days: Vec::new() });

    // 同一天重跑时覆盖当天条目，不产生重复日期
    history.days.retain(|d| d.date != today);
    history.days.insert(
        0,
        HistoryDay {
            date: today.clone(),
            news: news.unwrap_or_default(),
            trending: trending.unwrap_or_default(),
        },
    );

    let text = serde_json::to_string_pretty(&history).expect("序列化历史失败");
    fs::write(&path, format!("{text}\n")).expect("写入 history.json 失败");
    println!("更新 data/history.json（累计 {} 天）", history.days.len());
}

// ---------- 新闻：官方 RSS ----------

fn collect_news(dir: &PathBuf) -> Option<Vec<News>> {
    let mut items: Vec<News> = Vec::new();
    for (url, cat, label) in NEWS_FEEDS {
        match fetch(url) {
            Ok(bytes) => match feed_rs::parser::parse(&bytes[..]) {
                Ok(feed) => {
                    for entry in feed.entries.iter().take(10) {
                        let title = text_of(entry.title.as_ref());
                        // TWiR 等源的 summary 是整期全文，截断防止快照膨胀
                        let summary = entry
                            .summary
                            .as_ref()
                            .map(|s| strip_tags(&s.content).chars().take(400).collect::<String>())
                            .unwrap_or_default();
                        let link = entry
                            .links
                            .first()
                            .map(|l| l.href.clone())
                            .unwrap_or_else(|| url.to_string());
                        let published = entry.published.or(entry.updated);
                        let (date, day, year) = date_parts(published);
                        items.push(News {
                            id: 0,
                            date,
                            day,
                            year,
                            cat: cat.to_string(),
                            cat_label: label.to_string(),
                            title: title.clone(),
                            summary: summary.clone(),
                            source_url: link,
                            content: format!("<p>{}</p>", esc(&summary)),
                        });
                    }
                }
                Err(e) => eprintln!("解析 RSS 失败 {url}: {e}"),
            },
            Err(e) => eprintln!("拉取失败 {url}: {e}"),
        }
    }

    if items.is_empty() {
        eprintln!("新闻抓取为空，保留原有数据");
        return None;
    }

    items.sort_by(|a, b| b.date.cmp(&a.date));
    items.dedup_by(|a, b| a.title == b.title);
    for (i, item) in items.iter_mut().enumerate() {
        item.id = i as i32 + 1;
    }
    write(dir, "news.json", &items);
    Some(items)
}

// ---------- 博客：CSDN 专栏 RSS ----------

fn collect_blog(dir: &PathBuf) {
    let bytes = match fetch(CSDN_RSS) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("拉取 CSDN 专栏失败: {e}，保留原有数据");
            return;
        }
    };
    let feed = match feed_rs::parser::parse(&bytes[..]) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("解析 CSDN 专栏失败: {e}，保留原有数据");
            return;
        }
    };

    let mut items: Vec<BlogPost> = feed
        .entries
        .iter()
        .map(|entry| {
            let title = text_of(entry.title.as_ref());
            let excerpt = entry
                .summary
                .as_ref()
                .map(|s| strip_tags(&s.content))
                .unwrap_or_default();
            let link = entry
                .links
                .first()
                .map(|l| l.href.clone())
                .unwrap_or_default();
            let (date, _, _) = date_parts(entry.published.or(entry.updated));
            let minutes = (excerpt.chars().count() / 400).clamp(3, 30);
            BlogPost {
                id: 0,
                date,
                title,
                excerpt: excerpt.chars().take(120).collect(),
                tag: "Rust 专栏".to_string(),
                author: "Ramble_Naylor".to_string(),
                read_time: format!("{minutes} 分钟"),
                source_url: link,
                content: format!("<p>{}</p>", esc(&excerpt)),
            }
        })
        .collect();

    if items.is_empty() {
        eprintln!("博客抓取为空，保留原有数据");
        return;
    }

    items.sort_by(|a, b| b.date.cmp(&a.date));
    for (i, item) in items.iter_mut().enumerate() {
        item.id = i as i32 + 1;
    }
    write(dir, "blog.json", &items);
}

// ---------- 资源：GitHub 热门 Rust 项目 ----------

fn collect_trending(dir: &PathBuf) -> Option<Vec<Resource>> {
    let bytes = match fetch(GITHUB_SEARCH) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("拉取 GitHub 热门失败: {e}，保留原有数据");
            return None;
        }
    };
    let search: GhSearch = match serde_json::from_slice(&bytes) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("解析 GitHub 响应失败: {e}，保留原有数据");
            return None;
        }
    };

    let items: Vec<Resource> = search
        .items
        .into_iter()
        .enumerate()
        .map(|(i, repo)| Resource {
            id: i as i32 + 1,
            name: repo.full_name,
            url: repo.html_url,
            desc: repo
                .description
                .unwrap_or_else(|| "Rust 语言热门开源项目".to_string()),
            cat: "trending".to_string(),
            tag: format!("★ {}", fmt_stars(repo.stargazers_count)),
            tag_color: "purple".to_string(),
        })
        .collect();

    if items.is_empty() {
        eprintln!("GitHub 热门为空，保留原有数据");
        return None;
    }
    write(dir, "trending.json", &items);
    Some(items)
}

// ---------- 工具 ----------

fn fetch(url: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(30))
        .user_agent("rusthub-collector/0.1")
        .build();
    let resp = agent.get(url).call()?;
    let mut buf = Vec::new();
    resp.into_reader()
        .take(5 * 1024 * 1024)
        .read_to_end(&mut buf)?;
    Ok(buf)
}

fn write<T: Serialize>(dir: &PathBuf, name: &str, items: &[T]) {
    let text = serde_json::to_string_pretty(items).expect("序列化失败");
    fs::write(dir.join(name), format!("{text}\n")).expect("写入失败");
    println!("写入 data/{name}（{} 条）", items.len());
}

fn text_of(t: Option<&feed_rs::model::Text>) -> String {
    t.map(|t| t.content.trim().to_string()).unwrap_or_default()
}

fn date_parts(dt: Option<DateTime<Utc>>) -> (String, String, String) {
    let dt = dt.unwrap_or_else(Utc::now);
    (
        dt.format("%Y-%m-%d").to_string(),
        dt.format("%m-%d").to_string(),
        dt.format("%Y").to_string(),
    )
}

fn fmt_stars(n: u64) -> String {
    if n >= 1000 {
        format!("{:.1}k", n as f64 / 1000.0)
    } else {
        n.to_string()
    }
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut inside = false;
    for c in s.chars() {
        match c {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
