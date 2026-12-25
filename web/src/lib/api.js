// 后端 API 客户端
import { apiBase } from "./config.js";

async function get(path) {
  const r = await fetch(apiBase + path);
  if (!r.ok) {
    const j = await r.json().catch(() => ({}));
    throw new Error(j.error || "HTTP " + r.status);
  }
  return r.json();
}

export const api = {
  resources: () => get("/api/resources").then((d) => d.items),
  news: (limit) => get("/api/news" + (limit ? `?limit=${limit}` : "")).then((d) => d.items),
  newsById: (id) => get(`/api/news/${id}`),
  blog: () => get("/api/blog").then((d) => d.items),
  blogById: (id) => get(`/api/blog/${id}`),
  events: (limit) => get("/api/events" + (limit ? `?limit=${limit}` : "")).then((d) => d.items),
  eventById: (id) => get(`/api/events/${id}`),
  recruitment: (limit) => get("/api/recruitment" + (limit ? `?limit=${limit}` : "")).then((d) => d.items),
  recruitmentById: (id) => get(`/api/recruitment/${id}`),
  history: () => get("/api/history").then((d) => d.items),
  historyByDate: (date) => get(`/api/history/${date}`),
};
