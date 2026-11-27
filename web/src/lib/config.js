// 读取运行时配置（dist/config.js 注入的 window.__RUSTHUB_CONFIG__）
const defaults = {
  apiBase: "",
};

const raw = (typeof window !== "undefined" && window.__RUSTHUB_CONFIG__) || {};

export const config = { ...defaults, ...raw };

// 去掉末尾斜杠，避免拼接出 //api/xxx
export const apiBase = String(config.apiBase || "").replace(/\/+$/, "");
