// ============ RustHub 运行时配置 ============
// 本文件位于 public/ 目录，构建时原样拷贝为 dist/config.js，不参与打包。
// 部署后可直接编辑 dist/config.js，保存后刷新页面即生效，无需重新构建。
window.__RUSTHUB_CONFIG__ = {
  // 后端接口地址前缀
  // 留空 "" = 与前端同源（默认），请求形如 /api/news
  // 前后端分离部署时填写后端地址，如 "https://api.example.com"
  apiBase: "",
};
