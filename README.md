# RustHub

Rust 主题的一站式资源站：聚合 Rust 的官方文档、学习资料、生态工具、新闻、博客与线上线下活动。

完全前后端分离：`server/` 为纯 API 服务（Rust + axum），不托管任何前端文件；`web/` 为独立构建的 Svelte 5 单页应用，可部署到任意静态托管，两者通过 HTTP + CORS 通信。

## 功能

- **资源导航** — 27 个精选入口，按官方文档 / 工具链 / 学习 / 生态框架 / 社区分类筛选
- **新闻速递** — 按版本发布 / 生态 / 安全 / 社区分类，支持查看详情正文
- **博客精选** — 收录 CSDN 专栏《Rust》全部 24 篇长文，含导读与原文外链
- **活动日历** — 线上 / 线下筛选，含议程与报名状态
- **招聘** — Rust 语言中文社区招聘 + 智联招聘双源真实采集，含职位详情与投递入口
- **深浅主题** — 一键切换，`localStorage` 持久化，首帧无闪白
- **响应式** — PC / 手机自适应
- **运行时配置** — 打包后可直接修改后端接口地址，无需重新构建

## 目录

- [技术栈](#技术栈)
- [目录结构](#目录结构)
- [快速开始](#快速开始)
- [线上地址](#线上地址)
- [配置](#配置)
- [API](#api)
- [前端路由](#前端路由)
- [运行时配置](#运行时配置打包后可改)
- [主题切换](#主题切换)
- [响应式](#响应式)
- [部署](#部署)
- [数据更新](#数据更新)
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
├── .github/workflows/collect.yml  # 每日数据采集任务
├── README.md
├── server/                        # Rust 后端
│   ├── Cargo.toml                 # lib + 三个 bin（服务 / 采集 / 函数）
│   ├── config.toml                # 本地常驻服务的 host / port
│   ├── vercel.json                # Vercel 函数路由 rewrite
│   ├── api/index.rs               # Vercel Functions 入口
│   ├── data/                      # 数据文件，采集任务每日更新
│   │   ├── resources.json         # 人工精选资源（不自动覆盖）
│   │   ├── trending.json          # GitHub 热门项目（自动生成）
│   │   ├── news.json              # 新闻（自动生成）
│   │   ├── blog.json              # 博客（自动生成）
│   │   ├── events.json            # 活动
│   │   ├── recruitment.json       # 招聘（人工补充，可选）
│   │   ├── recruitment_rustcc.json # Rust 中文社区招聘（自动抓取）
│   │   ├── recruitment_zhaopin.json # 智联招聘 Rust 岗位（自动抓取）
│   │   └── history.json           # 每日快照存档
│   └── src/
│       ├── lib.rs                 # 共享 axum 路由（两个入口复用）
│       ├── main.rs                # 本地常驻入口
│       ├── config.rs              # 配置加载（文件 + 环境变量）
│       ├── routes.rs              # API handler
│       ├── data.rs                # JSON 加载与数据结构
│       └── bin/collect.rs         # 数据采集器
└── web/                           # Svelte 前端
```

---

## 快速开始

### 环境要求

- Rust 1.75+（`cargo`）
- Node.js 18+（`npm`）

### 本地启动（两个服务）

```bash
# 终端 1：后端 API，监听 0.0.0.0:3000
cd server && cargo run --bin rusthub-server

# 终端 2：前端开发服务器，/api 自动代理到 3000
cd web && npm install && npm run dev
```

浏览器访问 <http://localhost:5173>。前端与后端各自独立运行，后端不提供任何页面。

后端监听地址来自 [server/config.toml](server/config.toml)，详见[配置](#配置)。

可用脚本：

| 命令 | 说明 |
|---|---|
| `npm run dev` | 开发服务器，热更新，`/api` 代理到 `localhost:3000` |
| `npm run build` | 生产构建，输出到 `web/dist` |
| `npm run preview` | 本地预览构建产物 |

后端可用脚本：

| 命令 | 说明 |
|---|---|
| `cargo run --bin rusthub-server` | 开发模式启动（`default-run` 指向 Vercel 函数入口，本地服务需显式指定 bin） |
| `cargo build --release` | 生产构建（已配置 `strip = true`） |

---

## 线上地址

| 服务 | 地址 | 说明 |
|---|---|---|
| 前端站点 | <https://rusthub-web.vercel.app> | Vercel 静态托管，源码目录 `web/` |
| 后端 API | <https://rusthub-api.vercel.app> | Vercel Functions，源码目录 `server/`，单函数 `api/index` |

前端请求 `/api/*` 由 Vercel rewrite 同源转发到 API 项目，所以 `config.js` 的 `apiBase` 保持空值 `""`，无需跨域配置。

接口自检（返回 JSON 且状态码 200 即正常）：

```bash
# bash / Git Bash / macOS / Linux
curl -s "https://rusthub-api.vercel.app/api/news?limit=1"
curl -s "https://rusthub-api.vercel.app/api/resources"
curl -s "https://rusthub-api.vercel.app/api/events"

# 经前端域名的同源转发
curl -s "https://rusthub-web.vercel.app/api/news?limit=1"

# 前端页面
curl -I "https://rusthub-web.vercel.app/"
```

Windows 写法：

```cmd
:: cmd.exe（Windows 10/11 自带 curl.exe；URL 必须加引号，否则 & 会被当成命令分隔符）
curl -s "https://rusthub-api.vercel.app/api/news?limit=1"
```

```powershell
# PowerShell 7+：curl 直接是 curl.exe，用法同上
curl -s "https://rusthub-api.vercel.app/api/news?limit=1"

# PowerShell 5.1（Windows 自带）：curl 是 Invoke-WebRequest 的别名，不认 -s，需显式 curl.exe
curl.exe -s "https://rusthub-api.vercel.app/api/news?limit=1"
# 或使用原生命令
Invoke-RestMethod "https://rusthub-api.vercel.app/api/news?limit=1"
```

**需要走代理时（临时）**

部分网络无法直连 Vercel。以下代理都只对当前终端窗口生效，关闭终端即失效；也可以直接用 curl 自带的 `-x` 参数，一次性生效、不设置任何环境变量：

```bash
# 任意 shell 一次性代理（推荐；PowerShell 5.1 请把 curl 换成 curl.exe）
curl -x http://127.0.0.1:7890 -s "https://rusthub-api.vercel.app/api/news?limit=1"

# bash / Git Bash：只对本次命令生效
HTTPS_PROXY=http://127.0.0.1:7890 curl -s "https://rusthub-api.vercel.app/api/news?limit=1"
# 或对当前 shell 生效
export HTTPS_PROXY=http://127.0.0.1:7890 HTTP_PROXY=http://127.0.0.1:7890
```

```cmd
:: cmd.exe：只对当前窗口生效
set "HTTPS_PROXY=http://127.0.0.1:7890"
set "HTTP_PROXY=http://127.0.0.1:7890"
curl -s "https://rusthub-api.vercel.app/api/news?limit=1"
```

```powershell
# PowerShell：只对当前会话生效，关闭窗口即失效
$env:HTTPS_PROXY = "http://127.0.0.1:7890"
$env:HTTP_PROXY  = "http://127.0.0.1:7890"
curl.exe -s "https://rusthub-api.vercel.app/api/news?limit=1"
```

> `/api/news?limit=1` 正常返回形如 `{"items":[{"id":1,...}]}`；`/api/blog/1`、`/api/news/1` 返回单个对象；不存在的 id 返回 `404 {"error":"not found"}`。

---

## 配置

后端配置在 [server/config.toml](server/config.toml)，**不需要重新编译**，改完重启进程即可。

```toml
# 监听地址：0.0.0.0 允许外部访问，127.0.0.1 仅本机
host = "0.0.0.0"

# 监听端口
port = 3000
```

| 配置项 | 类型 | 默认值 | 说明 |
|---|---|---|---|
| `host` | string | `0.0.0.0` | 监听地址 |
| `port` | number | `3000` | 监听端口 |

### 查找顺序

配置文件位置按以下顺序确定，命中即停：

1. 命令行参数 `--config <路径>`
2. 环境变量 `RUSTHUB_CONFIG=<路径>`
3. **可执行文件所在目录**的 `config.toml`（部署场景）
4. **当前工作目录**的 `config.toml`（`cargo run` 场景）
5. 都没有 → 使用内置默认值，启动日志会提示

### 优先级

`HOST` / `PORT` 环境变量优先级最高，会覆盖文件里的值，便于容器或 PaaS 场景注入：

```bash
# PowerShell
$env:PORT=8080; cargo run

# bash
PORT=8080 cargo run
```

### 行为约定

- 字段可省略，缺省项自动取默认值
- 配置文件**不存在**：用默认值继续运行
- 配置文件**解析失败**：打印文件路径与错误位置后退出，不会静默回退

启动时会打印配置来源与最终监听地址：

```
配置文件: config.toml
RustHub API 已启动: http://0.0.0.0:3000
```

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
| GET | `/api/recruitment` | 招聘列表（支持 `?limit=N`） |
| GET | `/api/recruitment/{id}` | 招聘详情 |
| GET | `/api/history` | 历史快照日期索引（新→旧，含每日条数） |
| GET | `/api/history/{date}` | 单日完整快照（date 形如 `2026-11-30`） |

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

服务为纯 API，未匹配的路径返回 `404`；前端页面由独立的静态托管提供，不经过后端。

---

## 前端路由

| 页面 | 地址 |
|---|---|
| 首页 | `#/` |
| 资源导航 | `#/resources` |
| 新闻列表 / 详情 | `#/news` / `#/news/{id}` |
| 博客列表 / 详情 | `#/blog` / `#/blog/{id}` |
| 活动列表 / 详情 | `#/events` / `#/events/{id}` |
| 招聘列表 / 详情 | `#/recruitment` / `#/recruitment/{id}` |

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

### Vercel（推荐，无需服务器）

一个仓库部署两个项目：API 项目和前端项目，**各自的 Root Directory 分别指向 `server/` 和 `web/`**。

**第一步：部署 API**

1. Vercel → New Project → 导入本仓库
2. 在导入页的 **Root Directory** 一栏填 `server`（点 Edit 后输入）
3. **Framework Preset 选 `Other`**（关键，原因见下方“注意”）
4. 部署完成后得到 `https://<API 项目>.vercel.app`

`server/vercel.json` 已把所有路径转发给 `api/index.rs` 这一个函数：

```json
{ "rewrites": [{ "source": "/(.*)", "destination": "/api/index" }] }
```

rewrite 会保留原始请求路径，axum 仍按 `/api/news` 这类路径正常路由。

> **注意：为什么必须选 `Other`**
> Vercel 的 Rust 框架预设只要看到仓库里有 `src/main.rs`，就会把项目锁定为 framework=`rust`，并把函数入口写死为 `src/main.rs`。本项目有两个 bin（常驻服务 `rusthub-server` 与 Vercel 函数 `api/index`），入口一旦被写死，部署出来的函数不是 serverless 入口，调用会挂起并最终报 `INTERNAL_FUNCTION_INVOCATION_FAILED`。所以 API 项目必须是 framework-less（`Other`）。
> 如果面板里已被自动识别成 Rust：Settings → Build & Development Settings → Framework Preset 改成 `Other` → Save → Deployments 里 Redeploy 一次（改设置不会自动重建）。

**第二步：部署前端**

1. 再新建一个项目，同样导入本仓库
2. **Root Directory** 填 `web`
3. Framework Preset 选 `Vite`，Build Command `npm run build`，Output Directory `dist`
4. 路由规则把 `/api` 转发到 API 域名

面板操作：项目 Settings → Routing Rules；或提交 `web/vercel.json`（本仓库已包含）：

```json
{
  "rewrites": [
    { "source": "/api/:path*", "destination": "https://<API 项目>.vercel.app/api/:path*" }
  ]
}
```

这样前端请求 `/api/news` 仍是同源，由 Vercel 在边缘转发到 API 项目，`dist/config.js` 的 `apiBase` 保持空值即可。

**Root Directory 怎么改（已创建的项目）**

1. 打开项目 → 顶部 **Settings** → 左侧 **General** → 找到 **Root Directory**
2. 点 **Edit**，填 `server` 或 `web`，点 **Save**
3. 回到 **Deployments**，对最新一次部署点 **Redeploy**（改设置本身不会触发构建，必须手动重新部署一次）

Root Directory 决定“从这个仓库的哪个子目录开始构建”。两个项目都设置好之后，Git push 和每日采集提交才能触发正确的自动部署；不设置时 Vercel 会从仓库根目录构建，找不到 `vercel.json`，构建会失败或产出空站点。

**部署后自检**

见[线上地址](#线上地址)一节的 curl 命令；确认 `/api/news?limit=1` 返回 JSON、浏览器打开前端各页面能正常加载数据即部署成功。

> 已知坑：在 Dashboard 重新 Import 同一仓库时，Vercel 会重新探测框架，又因 `src/main.rs` 存在而把 API 项目识别成 `rust`。此时重复上面的“Framework Preset 改 Other + Redeploy”即可，不需要改代码。

### 自有服务器

后端：

```bash
cd server && cargo build --release
```

把 `target/release/rusthub-server`（Windows 为 `rusthub-server.exe`）与 `config.toml` 放到**同一目录**后启动：

```
deploy/
├── rusthub-server
└── config.toml
```

```bash
./rusthub-server
```

程序优先读取自身所在目录的 `config.toml`，移动目录或改端口都不需要重新编译；也可以用 `--config /etc/rusthub.toml` 指定路径。

前端：`npm run build` 后把 `web/dist/` 上传到任意静态托管。若与 API 不同域，改 `dist/config.js` 的 `apiBase`，或让 Nginx 把 `/api` 反代到后端。

### 说明

- 后端允许任意来源跨域；如需收紧，改 `lib.rs` 里的 `allow_origin(Any)`
- 后端只提供 `/api/*`，访问根路径返回 `404`，属预期行为

---

## 数据更新

数据存放在 `server/data/*.json`。GitHub Actions 每天 UTC 22:00（北京时间 06:00）自动采集并提交，提交后 Vercel 自动重新部署（前提：两个项目的 Root Directory 已按[部署](#部署)一节设置好）。

| 文件 | 来源 | 是否自动覆盖 |
|---|---|---|
| `news.json` | Rust 官方博客、Inside Rust、This Week in Rust 的 RSS | 是 |
| `blog.json` | CSDN 专栏 RSS | 是（失败时保留原数据） |
| `trending.json` | GitHub Search API，stars > 200 的 Rust 仓库 | 是 |
| `history.json` | 每日快照存档（新闻全量 + trending 全量） | 追加，永久保留 |
| `resources.json` | 人工精选 | 否 |
| `events.json` | 人工维护 | 否 |
| `recruitment.json` | 人工补充（可选） | 否 |
| `recruitment_rustcc.json` | Rust 语言中文社区招聘栏目（真实岗位） | 是 |
| `recruitment_zhaopin.json` | 智联招聘 Rust 岗位（真实岗位） | 是 |

### 历史数据

每次采集完成时，把当天完整快照写入 `history.json` 顶部（同日重跑覆盖当天条目，永不删除历史）。前端新闻页默认展示最新数据，通过页面顶部的日期选择器可查看任意历史快照；快照条目直接外链原文。

体积参考：约 17 KB/天，永久保留意味着二进制每年增大约 6 MB；后期如需控制体积，可改为运行时加载或归档压缩。

### 手动触发

GitHub 仓库 → Actions → `collect-data` → Run workflow。

本地执行：

```bash
cd server
cargo run --bin collect
```

### 容错行为

任一来源失败只打印日志并保留原有 JSON，不会清空数据。例如 CSDN 拒绝请求时，`blog.json` 会保持上一次成功采集的结果。

> 注意：`server/data/trending.json` 为采集产物，首次提交前需要有该文件，否则编译期 `include_str!` 会失败。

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

## 更新日志

### 2026-12-25

- 新增**招聘栏目**：Rust 语言中文社区招聘 + 智联招聘双源真实采集（去除 GitHub/RemoteOK 渠道）
- 招聘列表页 + 详情页：完整 JD 正文、公司/地点/薪资/工作模式、来源渠道标注、原文投递跳转
- 采集器加固：过滤无效帖（空标题/求职帖/删除帖）、剔除正文 iframe 嵌入、解码 HTML 实体
- 说明文字改用 `word-break: keep-all`，避免中文词语被拆行

---

## 说明

本项目为社区演示站点，内容仅供学习交流。

> AI生成
