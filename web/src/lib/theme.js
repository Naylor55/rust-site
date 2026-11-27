// 主题状态（深色 = <html data-theme="dark">，浅色 = 无属性）
import { writable } from "svelte/store";

function current() {
  return document.documentElement.getAttribute("data-theme") === "dark" ? "dark" : "light";
}

export const theme = writable(current());

export function toggleTheme() {
  const next = current() === "dark" ? "light" : "dark";
  const root = document.documentElement;
  if (next === "dark") root.setAttribute("data-theme", "dark");
  else root.removeAttribute("data-theme");
  try {
    localStorage.setItem("rusthub-theme", next);
  } catch (e) {}
  theme.set(next);
}
