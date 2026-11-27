// 轻量 hash 路由（无需后端改动，构建产物可直接由 axum 静态托管）
import { writable } from "svelte/store";

function parse(hash) {
  const raw = (hash || "#/").replace(/^#/, "");
  const parts = raw.split("/").filter(Boolean);
  return { parts };
}

export const route = writable(parse(location.hash));

let started = false;
export function startRouter() {
  if (started) return;
  started = true;
  const sync = () => {
    route.set(parse(location.hash));
    window.scrollTo({ top: 0 });
  };
  window.addEventListener("hashchange", sync);
  if (!location.hash) history.replaceState(null, "", "#/");
  sync();
}
