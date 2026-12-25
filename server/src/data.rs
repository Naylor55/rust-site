// 数据层：从 server/data/*.json 读取。
// JSON 由 GitHub Actions 每日采集任务更新，构建时通过 include_str! 打包进二进制。
use serde::{Deserialize, Serialize};

const RESOURCES: &str = include_str!("../data/resources.json");
const TRENDING: &str = include_str!("../data/trending.json");
const NEWS: &str = include_str!("../data/news.json");
const BLOG: &str = include_str!("../data/blog.json");
const EVENTS: &str = include_str!("../data/events.json");
const RECRUITMENT: &str = include_str!("../data/recruitment.json");
const RECRUITMENT_RUSTCC: &str = include_str!("../data/recruitment_rustcc.json");
const RECRUITMENT_ZHAOPIN: &str = include_str!("../data/recruitment_zhaopin.json");
const HISTORY: &str = include_str!("../data/history.json");

fn parse<T: for<'de> Deserialize<'de>>(name: &str, raw: &str) -> Vec<T> {
    serde_json::from_str(raw).unwrap_or_else(|e| panic!("data/{name} 解析失败: {e}"))
}

// ================= 资源 =================

#[derive(Serialize, Deserialize, Clone)]
pub struct Resource {
    pub id: i32,
    pub name: String,
    pub url: String,
    pub desc: String,
    pub cat: String,
    pub tag: String,
    pub tag_color: String,
}

pub fn resources() -> Vec<Resource> {
    // 人工精选 + 每日采集的 GitHub 热门项目
    let mut items: Vec<Resource> = parse("resources.json", RESOURCES);
    let mut trending = parse::<Resource>("trending.json", TRENDING);
    // 两类数据的 id 都从 1 开始，合并后需顺延重编号，否则前端 keyed each 会因重复 key 报错
    let base = items.iter().map(|r| r.id).max().unwrap_or(0);
    for (i, r) in trending.iter_mut().enumerate() {
        r.id = base + 1 + i as i32;
    }
    items.extend(trending);
    items
}

// ================= 新闻 =================

#[derive(Serialize, Deserialize, Clone)]
pub struct News {
    pub id: i32,
    pub date: String,
    pub day: String,
    pub year: String,
    pub cat: String,
    pub cat_label: String,
    pub title: String,
    pub summary: String,
    pub source_url: String,
    pub content: String,
}

pub fn news() -> Vec<News> {
    parse("news.json", NEWS)
}

// ================= 博客 =================

#[derive(Serialize, Deserialize, Clone)]
pub struct BlogPost {
    pub id: i32,
    pub date: String,
    pub title: String,
    pub excerpt: String,
    pub tag: String,
    pub author: String,
    pub read_time: String,
    pub source_url: String,
    pub content: String,
}

pub fn blog() -> Vec<BlogPost> {
    parse("blog.json", BLOG)
}

// ================= 活动 =================

#[derive(Serialize, Deserialize, Clone)]
pub struct Event {
    pub id: i32,
    pub day: String,
    pub year: String,
    pub date_full: String,
    pub title: String,
    pub mode: String,   // "online" | "offline"
    pub place: String,
    pub status: String, // "open" | "tbd"
    pub summary: String,
    pub source_url: String,
    pub content: String,
}

pub fn events() -> Vec<Event> {
    parse("events.json", EVENTS)
}

// ================= 招聘 =================

#[derive(Serialize, Deserialize, Clone)]
pub struct Recruitment {
    pub id: i32,
    pub title: String,
    pub company: String,
    pub location: String,
    pub mode: String,   // "remote" | "onsite" | "hybrid"
    pub salary: String,
    pub tags: Vec<String>,
    pub summary: String,
    pub source_url: String,
    pub content: String,
    pub posted: String,
}

pub fn recruitment() -> Vec<Recruitment> {
    // 人工精选岗位 + Rust 中文社区招聘 + 智联招聘
    // 各类数据 id 都从 1 开始，合并后需顺延重编号，否则前端 keyed each 会因重复 key 报错
    let mut items: Vec<Recruitment> = parse("recruitment.json", RECRUITMENT);
    let mut extra: Vec<Recruitment> = parse("recruitment_rustcc.json", RECRUITMENT_RUSTCC);
    extra.extend(parse("recruitment_zhaopin.json", RECRUITMENT_ZHAOPIN));
    let base = items.iter().map(|r| r.id).max().unwrap_or(0);
    for (i, r) in extra.iter_mut().enumerate() {
        r.id = base + 1 + i as i32;
    }
    items.extend(extra);
    items
}

// ================= 历史 =================

/// 单日历史快照：当天采集到的完整新闻与热门项目
#[derive(Serialize, Deserialize, Clone)]
pub struct HistoryDay {
    pub date: String,
    pub news: Vec<News>,
    pub trending: Vec<Resource>,
}

#[derive(Deserialize)]
struct HistoryFile {
    days: Vec<HistoryDay>,
}

pub fn history() -> Vec<HistoryDay> {
    serde_json::from_str::<HistoryFile>(HISTORY)
        .unwrap_or_else(|e| panic!("data/history.json 解析失败: {e}"))
        .days
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_json_parses() {
        assert!(!resources().is_empty(), "resources.json 为空或解析失败");
        assert!(!news().is_empty(), "news.json 为空或解析失败");
        assert!(!blog().is_empty(), "blog.json 为空或解析失败");
        assert!(!events().is_empty(), "events.json 为空或解析失败");
        // recruitment.json / recruitment_github.json 允许为空数组（真实岗位由采集器填充）
        assert!(!history().is_empty(), "history.json 为空或解析失败");
    }

    #[test]
    fn resources_include_trending() {
        assert!(resources().iter().any(|r| r.cat == "trending"));
    }
}

