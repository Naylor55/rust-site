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

#[derive(Serialize, Deserialize)]
struct Recruitment {
    id: i32,
    title: String,
    company: String,
    location: String,
    mode: String,
    salary: String,
    tags: Vec<String>,
    summary: String,
    source_url: String,
    content: String,
    posted: String,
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
    collect_rustcc(&dir);
    collect_zhaopin(&dir);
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

// ---------- 招聘：Rust语言中文社区招聘栏目 ----------

const RUSTCC_URL: &str =
    "https://rustcc.cn/section?id=fed6b7de-0a74-48eb-8988-1978858c9b35";

const CITIES: &[&str] = &["北京", "上海", "深圳", "杭州", "广州", "成都", "南京", "武汉", "西安", "远程", "base"];

fn extract_city(title: &str) -> (String, &'static str) {
    // 返回 (城市显示名, mode)
    for c in CITIES {
        if title.contains(*c) {
            let mode = if *c == "远程" { "remote" } else { "onsite" };
            return (c.to_string(), mode);
        }
    }
    ("未注明".to_string(), "onsite")
}

fn decode_entities(s: &str) -> String {
    s.replace("&#x2F;", "/")
        .replace("&#x27;", "'")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
}

fn extract_company(title: &str) -> String {
    let t = decode_entities(title);
    // "XXX招聘" / "XXX 招 ..." 形式提取公司名
    for pat in ["招聘", " 招 "] {
        if let Some(idx) = t.find(pat) {
            let prefix = &t[..idx];
            // 取最后一个分隔词前的公司名片段
            let name = prefix
                .split(|c: char| c == '，' || c == ',' || c == '（' || c == '(')
                .filter(|s| !s.is_empty() && s.len() > 1 && s.len() < 30)
                .last()
                .unwrap_or("");
            let name = name.trim().trim_end_matches('（').trim();
            if !name.is_empty() && !name.contains('】') {
                return name.to_string();
            }
        }
    }
    "社区招聘".to_string()
}

fn clean_title(title: &str) -> String {
    let t = decode_entities(title.trim());
    // 去掉【xxx】前缀
    if let Some(rest) = t.strip_prefix('【') {
        if let Some(end) = rest.find('】') {
            let bracket = '】'.len_utf8();
            return rest[end + bracket..].trim().to_string();
        }
    }
    t
}

struct RustccPost {
    title: String,
    company: String,
    location: String,
    mode: String,
    tags: Vec<String>,
    source_url: String,
}

// 从文章页提取 detail-body 正文 HTML（截断在 extlink-part 之前，排除 iframe 等嵌入）
fn extract_article_body(html: &str) -> String {
    let start_tag = "<div class=\"detail-body \"";
    let Some(s) = html.find(start_tag) else {
        return String::new();
    };
    let content_start = html[s..].find('>').map(|i| s + i + 1).unwrap_or(s);
    // 在 comments 或 extlink-part（含 iframe 的投递链接区块）处截断，取较早者
    let comments_end = html[content_start..]
        .find("<div class=\"comments\"")
        .map(|i| content_start + i);
    let extlink_end = html[content_start..]
        .find("<div class=\"extlink-part\"")
        .map(|i| content_start + i);
    let content_end = match (comments_end, extlink_end) {
        (Some(a), Some(b)) => a.min(b),
        (Some(a), None) => a,
        (None, Some(b)) => b,
        (None, None) => html.len(),
    };
    html[content_start..content_end].trim().to_string()
}

fn collect_rustcc(dir: &PathBuf) {
    let bytes = match fetch(RUSTCC_URL) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("拉取 Rust 中文社区招聘失败: {e}，保留原有数据");
            return;
        }
    };
    let html = String::from_utf8_lossy(&bytes).to_string();

    let mut posts: Vec<RustccPost> = Vec::new();
    let mut pos = 0;
    loop {
        // 找下一个帖子标题链接
        let Some(rel) = html[pos..].find("class=\"title left\"") else { break };
        let abs = pos + rel;
        // 回退定位 href="/article?id=..."
        let href_rel = html[..abs].rfind("href=\"").unwrap_or(0);
        let href_abs = href_rel + 6;
        let quote_end = html[href_abs..].find('"').map(|i| href_abs + i).unwrap_or(html.len());
        let article_path = &html[href_abs..quote_end];
        // 标题文本
        let title_start = html[abs..].find('>').map(|i| abs + i + 1).unwrap_or(abs);
        let title_end = html[title_start..].find("</a>").map(|i| title_start + i).unwrap_or(html.len());
        let title_raw = html[title_start..title_end].to_string();
        // 作者/标签 right span
        let right = match html[title_end..].find("class=\"right") {
            Some(r_rel) => {
                let r_abs = title_end + r_rel;
                let r_start = html[r_abs..].find('>').map(|i| r_abs + i + 1).unwrap_or(r_abs);
                let r_end = html[r_start..].find("</span>").map(|i| r_start + i).unwrap_or(html.len());
                html[r_start..r_end].to_string()
            }
            None => String::new(),
        };

        pos = title_end;

        // 清洗标题
        let title = clean_title(&title_raw);
        // 过滤无效帖：标题为空/过短/纯标点、求职帖、删除帖
        let title_trimmed = title.trim();
        if title_trimmed.is_empty() || title_trimmed.chars().count() < 3 {
            continue;
        }
        // 求职帖（个人求职，非招聘）
        if title_trimmed.contains("求职") {
            continue;
        }
        // 删除帖标记
        if title_trimmed == "-" || title_trimmed == "deleted" {
            continue;
        }
        let (location, mode) = extract_city(&title);
        let company = extract_company(&title_raw);
        // 标签：从 right span 提取，先剥掉 HTML 标签再按逗号分隔
        let right_text = strip_tags(&right);
        let tags: Vec<String> = right_text
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s.len() < 20 && !s.contains('<'))
            .collect();

        posts.push(RustccPost {
            title,
            company,
            location,
            mode: mode.to_string(),
            tags,
            source_url: format!("https://rustcc.cn{article_path}"),
        });
    }

    if posts.is_empty() {
        eprintln!("Rust 中文社区招聘栏目为空，保留原有数据");
        return;
    }

    // 逐条抓取文章正文
    let mut items: Vec<Recruitment> = Vec::new();
    for p in posts {
        let content = match fetch(&p.source_url) {
            Ok(b) => extract_article_body(&String::from_utf8_lossy(&b)),
            Err(e) => {
                eprintln!("拉取文章正文失败 {}: {e}", p.source_url);
                String::new()
            }
        };
        // 过滤删除帖/空正文：content 为空或仅含 deleted
        let text_content = strip_tags(&content).trim().to_lowercase();
        if text_content.is_empty() || text_content == "deleted" || text_content.len() < 10 {
            continue;
        }
        items.push(Recruitment {
            id: 0,
            title: p.title.clone(),
            company: p.company,
            location: p.location,
            mode: p.mode,
            salary: "面议".to_string(),
            tags: p.tags,
            summary: p.title.chars().take(200).collect(),
            source_url: p.source_url,
            content: if content.is_empty() {
                format!("<p>{}</p>", esc(&p.title))
            } else {
                content
            },
            posted: String::new(),
        });
    }

    for (i, r) in items.iter_mut().enumerate() {
        r.id = i as i32 + 1;
    }
    write(dir, "recruitment_rustcc.json", &items);
}

// ---------- 招聘：智联招聘真实 Rust 岗位 ----------

const ZHAOPIN_KEYWORDS: &[&str] = &["Rust", "Rust开发", "Rust工程师"];

#[derive(Deserialize)]
struct ZpPosition {
    name: String,
    #[serde(rename = "companyName")]
    company_name: Option<String>,
    #[serde(rename = "workCity")]
    work_city: Option<String>,
    #[serde(rename = "salary60")]
    salary60: Option<String>,
    #[serde(rename = "workingExp")]
    working_exp: Option<String>,
    #[serde(rename = "education")]
    education: Option<String>,
    #[serde(rename = "industryName")]
    industry_name: Option<String>,
    #[serde(rename = "jobDescription")]
    job_description: Option<String>,
    #[serde(rename = "positionURL")]
    position_url: Option<String>,
    #[serde(rename = "publishTime")]
    publish_time: Option<String>,
    #[serde(rename = "workMode")]
    work_mode: Option<String>,
}

#[derive(Deserialize)]
struct ZpState {
    #[serde(rename = "positionList")]
    position_list: Vec<ZpPosition>,
}

fn collect_zhaopin(dir: &PathBuf) {
    let mut items: Vec<Recruitment> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

    for kw in ZHAOPIN_KEYWORDS {
        let url = format!(
            "https://www.zhaopin.com/jobs/?jl=530&kw={}&kt=3",
            urlencoding(kw)
        );
        let bytes = match fetch(&url) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("拉取智联招聘失败 {kw}: {e}，保留原有数据");
                continue;
            }
        };
        let html = String::from_utf8_lossy(&bytes).to_string();
        // 提取 __INITIAL_STATE__={...}</script> 中的 JSON
        let start = match html.find("__INITIAL_STATE__=") {
            Some(i) => i + "__INITIAL_STATE__=".len(),
            None => {
                eprintln!("智联招聘页面无 __INITIAL_STATE__，跳过 {kw}");
                continue;
            }
        };
        let end = match html[start..].find("</script>") {
            Some(j) => start + j,
            None => continue,
        };
        let json_text = &html[start..end];
        // 去掉可能的前导/尾随非 JSON 字符：JSON 以 { 开始
        let json_start = match json_text.find('{') {
            Some(i) => i,
            None => continue,
        };
        let state: ZpState = match serde_json::from_str(&json_text[json_start..]) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("解析智联招聘失败 {kw}: {e}，保留原有数据");
                continue;
            }
        };

        for p in state.position_list {
            let desc = p
                .job_description
                .clone()
                .unwrap_or_default()
                .replace("<br>", "\n")
                .replace("<br/>", "\n")
                .replace("&nbsp;", " ");
            let text = format!("{} {}", p.name, desc);
            // 职位名或 JD 须含 rust
            if !text.to_lowercase().contains("rust") {
                continue;
            }
            let key = format!("{}|{}", p.name, p.company_name.clone().unwrap_or_default());
            if !seen.insert(key) {
                continue;
            }
            items.push(Recruitment {
                id: 0,
                title: p.name.clone(),
                company: p.company_name.clone().unwrap_or_default(),
                location: p.work_city.clone().unwrap_or_default(),
                mode: if p.work_mode.as_deref() == Some("远程") {
                    "remote".to_string()
                } else {
                    "onsite".to_string()
                },
                salary: p.salary60.clone().unwrap_or_else(|| "面议".to_string()),
                tags: [
                    p.working_exp.clone(),
                    p.education.clone(),
                    p.industry_name.clone(),
                ]
                .into_iter()
                .flatten()
                .collect(),
                summary: desc.chars().take(200).collect(),
                source_url: p
                    .position_url
                    .clone()
                    .unwrap_or_else(|| url.clone()),
                content: format!("<p>{}</p>", esc(&desc)),
                posted: p
                    .publish_time
                    .clone()
                    .unwrap_or_default()
                    .chars()
                    .take(10)
                    .collect(),
            });
        }
    }

    if items.is_empty() {
        eprintln!("智联招聘无 Rust 岗位，保留原有数据");
        return;
    }
    for (i, r) in items.iter_mut().enumerate() {
        r.id = i as i32 + 1;
    }
    write(dir, "recruitment_zhaopin.json", &items);
}

// ---------- 工具 ----------

fn urlencoding(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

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
