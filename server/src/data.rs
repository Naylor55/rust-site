// 数据层：从 server/data/*.json 读取。
// JSON 由 GitHub Actions 每日采集任务更新，构建时通过 include_str! 打包进二进制。
use serde::{Deserialize, Serialize};

const RESOURCES: &str = include_str!("../data/resources.json");
const TRENDING: &str = include_str!("../data/trending.json");
const NEWS: &str = include_str!("../data/news.json");
const BLOG: &str = include_str!("../data/blog.json");
const EVENTS: &str = include_str!("../data/events.json");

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
    let mut items = parse("resources.json", RESOURCES);
    items.extend(parse::<Resource>("trending.json", TRENDING));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_json_parses() {
        assert!(!resources().is_empty(), "resources.json 为空或解析失败");
        assert!(!news().is_empty(), "news.json 为空或解析失败");
        assert!(!blog().is_empty(), "blog.json 为空或解析失败");
        assert!(!events().is_empty(), "events.json 为空或解析失败");
    }

    #[test]
    fn resources_include_trending() {
        assert!(resources().iter().any(|r| r.cat == "trending"));
    }
}

