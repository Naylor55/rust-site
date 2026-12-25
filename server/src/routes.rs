use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use crate::data::{self, BlogPost, Event, HistoryDay, News, Recruitment, Resource};

#[derive(Clone)]
pub struct AppState {
    pub news: Vec<News>,
    pub blog: Vec<BlogPost>,
    pub events: Vec<Event>,
    pub recruitment: Vec<Recruitment>,
    pub resources: Vec<Resource>,
    pub history: Vec<HistoryDay>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            news: data::news(),
            blog: data::blog(),
            events: data::events(),
            recruitment: data::recruitment(),
            resources: data::resources(),
            history: data::history(),
        }
    }
}

type ApiError = (StatusCode, Json<serde_json::Value>);

fn not_found() -> ApiError {
    (
        StatusCode::NOT_FOUND,
        Json(serde_json::json!({ "error": "not found" })),
    )
}

#[derive(Deserialize)]
pub struct ListQuery {
    limit: Option<usize>,
}

fn limited<T: Clone>(items: &[T], q: &ListQuery) -> Vec<T> {
    items.iter().take(q.limit.unwrap_or(usize::MAX)).cloned().collect()
}

// ---------- 资源 ----------

pub async fn resources_list(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "items": st.resources }))
}

// ---------- 新闻 ----------

pub async fn news_list(
    State(st): State<Arc<AppState>>,
    Query(q): Query<ListQuery>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "items": limited(&st.news, &q) }))
}

pub async fn news_detail(
    State(st): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<Json<News>, ApiError> {
    st.news
        .iter()
        .find(|n| n.id == id)
        .cloned()
        .map(Json)
        .ok_or(not_found())
}

// ---------- 博客 ----------

pub async fn blog_list(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "items": st.blog }))
}

pub async fn blog_detail(
    State(st): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<Json<BlogPost>, ApiError> {
    st.blog
        .iter()
        .find(|b| b.id == id)
        .cloned()
        .map(Json)
        .ok_or(not_found())
}

// ---------- 活动 ----------

pub async fn events_list(
    State(st): State<Arc<AppState>>,
    Query(q): Query<ListQuery>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "items": limited(&st.events, &q) }))
}

pub async fn events_detail(
    State(st): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<Json<Event>, ApiError> {
    st.events
        .iter()
        .find(|e| e.id == id)
        .cloned()
        .map(Json)
        .ok_or(not_found())
}

// ---------- 招聘 ----------

pub async fn recruitment_list(
    State(st): State<Arc<AppState>>,
    Query(q): Query<ListQuery>,
) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "items": limited(&st.recruitment, &q) }))
}

pub async fn recruitment_detail(
    State(st): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Result<Json<Recruitment>, ApiError> {
    st.recruitment
        .iter()
        .find(|r| r.id == id)
        .cloned()
        .map(Json)
        .ok_or(not_found())
}

// ---------- 历史 ----------

/// 日期索引：`GET /api/history`
pub async fn history_index(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let days: Vec<serde_json::Value> = st
        .history
        .iter()
        .map(|d| {
            serde_json::json!({
                "date": d.date,
                "news_count": d.news.len(),
                "trending_count": d.trending.len(),
            })
        })
        .collect();
    Json(serde_json::json!({ "items": days }))
}

/// 单日快照：`GET /api/history/{date}`，date 形如 2026-11-30
pub async fn history_detail(
    State(st): State<Arc<AppState>>,
    Path(date): Path<String>,
) -> Result<Json<HistoryDay>, ApiError> {
    st.history
        .iter()
        .find(|d| d.date == date)
        .cloned()
        .map(Json)
        .ok_or(not_found())
}
