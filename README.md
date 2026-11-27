# RustHub

Rust 主题的一站式资源站：聚合 Rust 的官方文档、学习资料、生态工具、新闻、博客与线上线下活动。

前后端分离：后端 Rust（axum）提供 JSON API 并托管前端静态产物，前端为 Svelte 5 单页应用。

## 功能

- **资源导航** — 27 个精选入口，按官方文档 / 工具链 / 学习 / 生态框架 / 社区分类筛选
- **新闻速递** — 按版本发布 / 生态 / 安全 / 社区分类，支持查看详情正文
- **博客精选** — 收录 CSDN 专栏《Rust》全部 24 篇长文，含导读与原文外链
- **活动日历** — 线上 / 线下筛选，含议程与报名状态
- **深浅主题** — 一键切换，`localStorage` 持久化，首帧无闪白
- **响应式** — PC / 手机自适应
- **运行时配置** — 打包后可直接修改后端接口地址，无需重新构建

## 目录

- [技术栈](#技术栈)
- [目录结构](#目录结构)
- [快速开始](#快速开始)
- [API](#api)
- [前端路由](#前端路由)
- [运行时配置](#运行时配置打包后可改)
- [主题切换](#主题切换)
- [响应式](#响应式)
- [部署](#部署)
- [数据来源](#数据来源)
- [常见问题](#常见问题)
- [公众号](#公众号)

---

## 技术栈

| 层 | 技术 |
|---|---|
| 后端 | Rust（edition 2021）+ [axum](https://github.com/tokio-rs/axum) 0.8、Tokio、serde、tower-http |
| 前端 | [Svelte 5](https://svelte.dev)（runes 语法）+ [Vite 6](https://vite.dev) + [Tailwind CSS 4](https://tailwindcss.com) |
| 路由 | 前端 hash 路由（`#/blog/1`），无需服务端 rewrite 配置 |
| 跨域 | 后端启用 CORS（允许任意来源、任意方法、任意请求头） |
| 主题 | 浅色 / 深色切换，`localStorage` 持久化 |

---

## 目录结构

```
rust-site/
├── README.md
├── server/                     # Rust 后端
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs             # 启动入口、路由注册、CORS、静态文件托管
│       ├── routes.rs           # API handler
│       └── data.rs             # 演示数据（资源/新闻/博客/活动）
└── web/                        # Svelte 前端
    ├── index.html              # SPA 宿主页（运行时配置引用、防主题闪烁脚本）
    ├── vite.config.js          # 构建配置（API 开发代理）
    ├── package.json
    ├── public/                 # 原样拷贝到 dist，不参与打包
    │   ├── config.js           # 运行时配置（接口地址）
    │   └── img/                # 公众号二维码
    └── src/
        ├── main.js             # 应用挂载入口
        ├── App.svelte          # 根组件 + 路由分发
        ├── app.css             # Tailwind 入口、深色变体、Hero 网格
        ├── components/         # Header / Footer / Icon / FilterBar / PageHero / Reveal / Content / Brand
        ├── pages/              # 8 个页面组件
        └── lib/                # api / config / router / theme / labels
```

---

## 快速开始

### 环境要求

- Rust 1.75+（`cargo`）
- Node.js 18+（`npm`）

### 一键启动（生产模式）

```bash
# 1. 构建前端
cd web
npm install
npm run build          # 产物输出到 web/dist

# 2. 启动后端（会托管 web/dist）
cd ../server
cargo run              # http://localhost:3000
```

访问 <http://localhost:3000> 即可。

指定端口：

```bash
# PowerShell
$env:PORT=8080; cargo run

# bash
PORT=8080 cargo run
```

### 前端开发模式（热更新）

```bash
# 终端 1：启动后端
cd server && cargo run

# 终端 2：启动 Vite，API 请求自动代理到 3000
cd web && npm run dev    # http://localhost:5173
```

可用脚本：

| 命令 | 说明 |
|---|---|
| `npm run dev` | 开发服务器，热更新，`/api` 代理到 `localhost:3000` |
| `npm run build` | 生产构建，输出到 `web/dist` |
| `npm run preview` | 本地预览构建产物 |

后端可用脚本：

| 命令 | 说明 |
|---|---|
| `cargo run` | 开发模式启动 |
| `cargo build --release` | 生产构建（已配置 `strip = true`） |

---

## API

所有接口返回 JSON。`news` 与 `events` 的列表接口支持 `?limit=N` 截断（`resources` 与 `blog` 不支持）。

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `/api/resources` | 资源列表 |
| GET | `/api/news` | 新闻列表（支持 `?limit=N`） |
| GET | `/api/news/{id}` | 新闻详情 |
| GET | `/api/blog` | 博客列表 |
| GET | `/api/blog/{id}` | 博客详情 |
| GET | `/api/events` | 活动列表（支持 `?limit=N`） |
| GET | `/api/events/{id}` | 活动详情 |

列表示例（`GET /api/news?limit=1`）：

```json
{
  "items": [
    {
      "id": 1,
      "date": "2026-11-12",
      "day": "11-12",
      "year": "2026",
      "cat": "release",
      "cat_label": "版本发布",
      "title": "Rust 1.99 稳定版发布，工具链与语言特性持续演进",
      "summary": "按 6 周节奏如期推出……",
      "source_url": "https://blog.rust-lang.org/",
      "content": "<p>Rust 1.99 稳定版已按 6 周发布节奏如期推出……</p>"
    }
  ]
}
```

详情示例（`GET /api/blog/1`）：直接返回单个对象，字段同上（不含 `items` 包装）。

请求失败返回 `404` 与 `{"error":"not found"}`。

新闻、博客、活动三类数据均带 `source_url` 字段（原文地址），详情页底部提供「阅读原文 ↗」入口，在新标签页打开。

未匹配的路径会回退到静态文件服务，因此前端路由与静态资源可共存于同一端口。

---

## 前端路由

| 页面 | 地址 |
|---|---|
| 首页 | `#/` |
| 资源导航 | `#/resources` |
| 新闻列表 / 详情 | `#/news` / `#/news/{id}` |
| 博客列表 / 详情 | `#/blog` / `#/blog/{id}` |
| 活动列表 / 详情 | `#/events` / `#/events/{id}` |

使用 hash 路由的原因：部署时不需要服务端配置 history fallback，任意静态托管都能直接跑。

---

## 运行时配置（打包后可改）

配置放在 `web/public/config.js`。`public/` 目录**不参与打包**，会原样拷贝到 `dist/`，因此部署后可直接编辑 `dist/config.js`，保存后刷新页面即生效，**不需要重新构建或替换前端包**。

`dist/config.js`：

```js
window.__RUSTHUB_CONFIG__ = {
  // 后端接口地址前缀
  // 留空 "" = 与前端同源（默认），请求形如 /api/news
  // 前后端分离部署时填写后端地址，如 "https://api.example.com"
  apiBase: "",
};
```

加载链路：`config.js` 在 `index.html` 的 `<head>` 中以普通脚本加载，先于应用模块执行 → `src/lib/config.js` 读取全局变量并与内置默认值合并 → `src/lib/api.js` 用 `apiBase + path` 拼接请求地址。

由于后端已启用 CORS，`apiBase` 可以直接填独立部署的后端地址。

### 构建产物

```
dist/index.html                 # 宿主页
dist/config.js                  # 运行时配置（可改）
dist/assets/index-*.js          # 应用代码（单个 bundle）
dist/assets/index-*.css         # 样式（Tailwind 产物）
dist/img/                       # 静态图片
```

---

## 主题切换

- 点击导航栏月亮 / 太阳按钮切换，写入 `localStorage["rusthub-theme"]`
- 首次访问跟随系统 `prefers-color-scheme`
- `web/index.html` 内联脚本在首帧渲染前应用主题，避免闪白
- 深色样式由 `<html data-theme="dark">` 驱动，对应 Tailwind 的 `@custom-variant dark`，不依赖系统偏好

---

## 响应式

| 断点 | 表现 |
|---|---|
| `≥768px`（`md`） | 完整横向导航栏、多列卡片网格、页脚多栏 |
| `<768px` | 汉堡菜单、单列布局、筛选栏横向滚动、页脚单栏 |

断点基于 Tailwind 默认 `sm / md / lg`。

---

## 部署

### 方式一：单进程（推荐）

后端同时提供 API 与静态页面，无跨域、无额外配置：

```bash
cd web && npm run build
cd ../server && cargo build --release
./target/release/rusthub-server      # Windows: target\release\rusthub-server.exe
```

> 端口由 `PORT` 环境变量控制，默认 `3000`；监听地址为 `127.0.0.1`，需要外网访问时自行调整 `main.rs` 中的绑定地址。
>
> 静态目录为 `server/../web/dist`，由 `CARGO_MANIFEST_DIR` 推导。**移动二进制时需保持 `web/dist` 的相对位置**，或自行调整 `main.rs` 中的路径。

### 方式二：前后端分别部署

1. 前端 `dist/` 放到任意静态托管（Nginx / OSS / CDN 均可，hash 路由无需 fallback 配置）
2. 后端单独部署，监听公网端口
3. 编辑前端 `dist/config.js`，把 `apiBase` 指向后端地址

```js
window.__RUSTHUB_CONFIG__ = { apiBase: "https://api.your-domain.com" };
```

后端已允许任意来源跨域，无需额外配置。

---

## 数据来源

`server/src/data.rs` 中的资源、新闻、活动为**演示数据**；博客为 [CSDN 专栏《Rust》](https://blog.csdn.net/naylor_5/category_11705544.html) 的 24 篇真实文章标题与摘要，正文为导读，完整内容通过 `source_url` 跳转原文。

接入真实数据时替换该模块即可，API 签名与前端无需改动。

资源链接均指向真实站点。

---

## 常见问题

**Q：为什么前端打包成了单个 JS 文件？**
默认构建把全部页面打进一个 bundle（约 94 KB / gzip 32 KB）。此前曾试过按路由拆分为 18 个 chunk，但核心诉求是"配置能在打包后直接修改"，而代码分割对此没有帮助——真正起作用的是把配置放到不参与打包的 `public/`。若后续需要按路由懒加载，在 `App.svelte` 中把静态 `import` 换成动态 `import()`，并在 `vite.config.js` 中加 `manualChunks` 即可。

**Q：改了 `dist/config.js` 为什么不生效？**
确认改的是 `dist/` 里的文件（不是 `web/public/`），并强制刷新（`Ctrl+F5`）绕过缓存。浏览器 DevTools 控制台执行 `window.__RUSTHUB_CONFIG__` 可确认是否加载成功。

**Q：构建时提示 `config.js can't be bundled without type="module" attribute`？**
预期行为。该文件本来就应当保持独立、不被内联进 bundle，这条警告说明排除成功。

**Q：跨域请求被拦截？**
后端已启用 `CorsLayer`（任意来源 / 任意方法 / 任意请求头）。若仍被拦，检查是否访问到了旧版本后端，或请求走了未更新的反向代理。

**Q：`?limit` 对 `/api/blog` 无效？**
是的，当前仅 `news` 与 `events` 列表支持 `limit`，`blog` 与 `resources` 不支持。

---

## 公众号

页脚展示公众号 **TechnologyRamble** 二维码，图片位于 `web/public/img/qrcode-technologyramble.jpg`。

---

## 说明

本项目为社区演示站点，内容仅供学习交流。
