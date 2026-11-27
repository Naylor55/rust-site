//! 站内数据（演示数据，后续可替换为数据库）

use serde::Serialize;

// ================= 资源 =================

#[derive(Serialize, Clone)]
pub struct Resource {
    pub id: i32,
    pub name: &'static str,
    pub url: &'static str,
    pub desc: &'static str,
    pub cat: &'static str,
    pub tag: &'static str,
    pub tag_color: &'static str,
}

pub fn resources() -> Vec<Resource> {
    vec![
        Resource { id: 1, name: "The Rust Book", url: "https://doc.rust-lang.org/book/", desc: "官方权威入门书，系统讲解所有权、借用与类型系统。", cat: "docs", tag: "入门", tag_color: "orange" },
        Resource { id: 2, name: "Rust 官方文档", url: "https://doc.rust-lang.org/", desc: "语言参考与标准库文档，查问题的第一站。", cat: "docs", tag: "参考", tag_color: "orange" },
        Resource { id: 3, name: "Rust by Example", url: "https://doc.rust-lang.org/rust-by-example/", desc: "以可运行实例逐章讲解语法，适合快速上手。", cat: "docs", tag: "入门", tag_color: "orange" },
        Resource { id: 4, name: "The Rust Reference", url: "https://doc.rust-lang.org/reference/", desc: "语言参考手册，语法与语义的准确描述。", cat: "docs", tag: "参考", tag_color: "orange" },
        Resource { id: 5, name: "docs.rs", url: "https://docs.rs", desc: "第三方 crate 文档门户，按名字查任意库的 API。", cat: "docs", tag: "API", tag_color: "blue" },
        Resource { id: 6, name: "Rust Playground", url: "https://play.rust-lang.org", desc: "浏览器里运行与分享 Rust 代码，附二进制大小信息。", cat: "docs", tag: "在线", tag_color: "blue" },
        Resource { id: 7, name: "crates.io", url: "https://crates.io", desc: "Rust 官方包注册表，数百万个 crate 的中心。", cat: "tools", tag: "包管理", tag_color: "green" },
        Resource { id: 8, name: "Cargo", url: "https://doc.rust-lang.org/cargo/", desc: "构建工具与包管理器：依赖、测试、文档一站式。", cat: "tools", tag: "构建", tag_color: "green" },
        Resource { id: 9, name: "rustup", url: "https://rustup.rs", desc: "工具链管理器：安装、切换 stable / beta / nightly。", cat: "tools", tag: "工具链", tag_color: "green" },
        Resource { id: 10, name: "Clippy", url: "https://github.com/rust-lang/rust-clippy", desc: "静态检查集合，帮你提前写出更地道的 Rust。", cat: "tools", tag: "检查", tag_color: "green" },
        Resource { id: 11, name: "rustfmt", url: "https://github.com/rust-lang/rustfmt", desc: "官方代码格式化工具，统一团队代码风格。", cat: "tools", tag: "格式化", tag_color: "green" },
        Resource { id: 12, name: "lib.rs", url: "https://lib.rs", desc: "crates.io 社区站点，分类更细、检索体验更好。", cat: "tools", tag: "发现", tag_color: "blue" },
        Resource { id: 13, name: "Rustlings", url: "https://rustlings.github.io/", desc: "60+ 小练习，改错即学习，最流行的动手练习集。", cat: "learn", tag: "练习", tag_color: "purple" },
        Resource { id: 14, name: "Exercism Rust", url: "https://exercism.org/tracks/rust", desc: "免费练习 + 社区导师逐题点评，循序渐进。", cat: "learn", tag: "练习", tag_color: "purple" },
        Resource { id: 15, name: "Rust Quiz", url: "https://rustquiz.github.io/", desc: "在线选择题，快速巩固所有权与生命周期概念。", cat: "learn", tag: "测验", tag_color: "purple" },
        Resource { id: 16, name: "rust-lang.cn", url: "https://rust-lang.cn", desc: "Rust 官方文档中文站，社区维护的中文翻译。", cat: "learn", tag: "中文", tag_color: "purple" },
        Resource { id: 17, name: "Rust 中文社区", url: "https://rustcc.cn", desc: "中文交流与资料聚合站，找中文学习材料的第一站。", cat: "learn", tag: "中文", tag_color: "purple" },
        Resource { id: 18, name: "Tokio", url: "https://tokio.rs", desc: "Rust 生态事实标准的异步运行时，IO / 定时器 / 任务调度。", cat: "eco", tag: "异步", tag_color: "blue" },
        Resource { id: 19, name: "Axum", url: "https://github.com/tokio-rs/axum", desc: "基于 Tower 的 Web 框架，与 Tokio 深度集成。", cat: "eco", tag: "Web", tag_color: "blue" },
        Resource { id: 20, name: "Actix-Web", url: "https://actix.rs", desc: "高性能 Web 框架，基准测试常年领先。", cat: "eco", tag: "Web", tag_color: "blue" },
        Resource { id: 21, name: "Serde", url: "https://serde.rs", desc: "序列化 / 反序列化神器，几乎所有生态的基石。", cat: "eco", tag: "基础库", tag_color: "blue" },
        Resource { id: 22, name: "SQLx", url: "https://sqlx.rs", desc: "编译期检查 SQL 的异步数据库工具箱。", cat: "eco", tag: "数据库", tag_color: "blue" },
        Resource { id: 23, name: "Bevy", url: "https://bevyengine.org", desc: "数据驱动的 ECS 游戏引擎，开发体验优先。", cat: "eco", tag: "游戏", tag_color: "purple" },
        Resource { id: 24, name: "Rust 官方博客", url: "https://blog.rust-lang.org", desc: "版本发布、RFC 结果与项目公告的官方出口。", cat: "community", tag: "官方", tag_color: "orange" },
        Resource { id: 25, name: "This Week in Rust", url: "https://this-week-in-rust.org", desc: "每周生态周报：新 crate、讨论热点与路线图进展。", cat: "community", tag: "周报", tag_color: "orange" },
        Resource { id: 26, name: "Rust Foundation", url: "https://www.rustfoundation.org", desc: "Rust 基金会：治理、商标、开源资助与标准。", cat: "community", tag: "基金会", tag_color: "green" },
        Resource { id: 27, name: "Rust 国际 Discord", url: "https://discord.gg/rust-lang", desc: "官方国际社区频道，实时提问与版本讨论。", cat: "community", tag: "即时", tag_color: "blue" },
    ]
}

// ================= 新闻 =================

#[derive(Serialize, Clone)]
pub struct News {
    pub id: i32,
    pub date: &'static str,
    pub day: &'static str,
    pub year: &'static str,
    pub cat: &'static str,
    pub cat_label: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub source_url: &'static str,
    pub content: &'static str,
}

pub fn news() -> Vec<News> {
    vec![
        News {
            id: 1,
            date: "2026-11-12",
            day: "11-12",
            year: "2026",
            cat: "release",
            cat_label: "版本发布",
            title: "Rust 1.99 稳定版发布，工具链与语言特性持续演进",
            summary: "按 6 周节奏如期推出，带来语言与工具链的持续演进；升级命令：rustup update stable。",
            source_url: "https://blog.rust-lang.org/",
            content: r#"<p>Rust 1.99 稳定版已按 6 周发布节奏如期推出。本次发布延续了"小步快跑"的策略，重点是工具链细节改进：cargo 的构建缓存命中率在跨工作区场景下有所提升，编译器诊断信息也针对常见借用错误给出了更明确的提示。</p>
<p>如果你使用 rustup 管理工具链，只需执行 <code>rustup update stable</code> 即可完成升级。对于依赖 nightly 特性（如专用内联汇编、新的过程宏能力）的项目，建议先阅读 changelog，确认所用特性的稳定状态没有变化，再安排升级窗口。</p>
<p>完整的发布说明、迁移指南与已知问题列表见 Rust 官方博客；This Week in Rust 的每周栏目也会对版本讨论做持续跟踪。</p>"#
        },
        News {
            id: 2,
            date: "2026-11-18",
            day: "11-18",
            year: "2026",
            cat: "community",
            cat_label: "社区",
            title: "Rust 中文社区年度线下聚会回顾",
            summary: "来自多城市的开发者聚首交流，分享 Web、系统与嵌入式三个方向的实践案例。",
            source_url: "https://rustcc.cn/",
            content: r#"<p>Rust 中文社区年度线下聚会在上月末举行，来自多个城市的开发者参加。现场设置了三个分会场：Web 服务、系统编程与嵌入式，共 8 位讲者分享了各自团队的落地经验。</p>
<p>Web 分会场聚焦 axum 在高并发场景下的实践与压测数据；系统分会场讨论了 unsafe 规范与 FFI 边界的工程化处理；嵌入式分会场则带来了基于 probe-rs 的调试工作流分享。议程结束后的自由交流环节持续到很晚，多个跨团队协作意向在现场达成。</p>
<p>分享 slides 与现场录制将在社区渠道陆续放出，下一场聚会计划在今年第一季度，关注本站活动日历获取日程。</p>"#
        },
        News {
            id: 3,
            date: "2026-11-10",
            day: "11-10",
            year: "2026",
            cat: "eco",
            cat_label: "生态",
            title: "Tokio 发布新版本：异步 IO 与定时器性能优化",
            summary: "新版本优化了高并发场景下的调度开销，建议依赖项目跟进升级并跑通 CI。",
            source_url: "https://tokio.rs/blog",
            content: r#"<p>Tokio 发布了新版本，主要优化集中在异步 IO 与定时器子系统：高并发场景下的调度器开销明显降低，定时器轮的实现减少了热点路径上的分配。</p>
<p>从基准测试看，连接数较大的服务在 p99 延迟上有可感知改善；changelog 同时列出了若干小型缺陷修复。对于生产项目，建议按常规流程升级依赖并跑通完整 CI，本次升级保持非破坏性，绝大多数项目无需改动代码。</p>
<p>使用 axum / hyper 等构建在 Tokio 之上的框架时，版本兼容性以各自 crates.io 页面标注为准。</p>"#
        },
        News {
            id: 4,
            date: "2026-11-05",
            day: "11-05",
            year: "2026",
            cat: "security",
            cat_label: "安全",
            title: "RustSec 发布 11 月安全公告汇总",
            summary: "汇总本月 crates.io 生态的 advisory，建议用 cargo audit 检查项目依赖树。",
            source_url: "https://rustsec.org/advisories/",
            content: r#"<p>RustSec 发布了 11 月安全公告汇总，覆盖本月 crates.io 生态中新增与更新的多条 advisory，其中部分涉及较广泛使用的中间件 crate。</p>
<p>建议所有项目执行 <code>cargo audit</code> 检查依赖树。若命中受影响版本，按公告指引升级到修复版本；个别 crate 暂无修复版本时，可临时锁定到已知安全的版本并在 TODO 中跟踪。</p>
<p>依赖较多的大型项目，建议将 <code>cargo audit</code> 加入 CI 的必跑步骤，并对核心依赖锁定版本，避免供应链层面的意外。</p>"#
        },
        News {
            id: 5,
            date: "2026-10-01",
            day: "10-01",
            year: "2026",
            cat: "release",
            cat_label: "版本发布",
            title: "Rust 1.98 稳定版发布，Cargo 工作区体验改进",
            summary: "构建体验与依赖解析细节优化，大型工作区项目可关注 changelog。",
            source_url: "https://blog.rust-lang.org/",
            content: r#"<p>Rust 1.98 稳定版正式发布，本版本的重心在 Cargo 工作区体验：依赖解析细节与构建产物复用策略均有优化，大型 monorepo 的冷启动时间有所下降。</p>
<p>语言层面本次变化较少，主要集中在编译器内部与诊断改进。维护工作区项目的团队建议对照 changelog 中的 Cargo 小节，确认是否有影响 CI 缓存策略的行为变化。</p>"#
        },
        News {
            id: 6,
            date: "2026-10-15",
            day: "10-15",
            year: "2026",
            cat: "community",
            cat_label: "社区",
            title: "Rust Foundation 公布新一期开源资助计划",
            summary: "面向工具链、安全与教育方向项目的资助申请通道开启，截止日期见官网。",
            source_url: "https://www.rustfoundation.org/",
            content: r#"<p>Rust Foundation 公布了新一期开源资助计划，申请通道已开启，截止日期见基金会官网。</p>
<p>本期资助面向三个方向：工具链与基础设施、内存安全生态、以及开发者教育项目。单期资助额度与评审流程沿用往期规则，评审委员会将优先支持有可持续维护计划的项目。</p>
<p>中文社区的优质项目也欢迎申请，申请模板与评审标准均以官网为准。</p>"#
        },
        News {
            id: 7,
            date: "2026-10-08",
            day: "10-08",
            year: "2026",
            cat: "eco",
            cat_label: "生态",
            title: "Bevy 游戏引擎发布新版本，渲染管线更新",
            summary: "渲染与资产管线改进，ECS 调度器开销进一步降低。",
            source_url: "https://bevyengine.org/news/",
            content: r#"<p>Bevy 游戏引擎发布新版本，渲染与资产管线进行了较大幅度的更新，ECS 调度器开销进一步降低。</p>
<p>在实体数量较多的场景中，帧率提升明显；资产加载管线也改为更细粒度的分帧处理，减少了加载卡顿。迁移指引见官方 changelog，绝大多数游戏项目可以平滑升级。</p>"#
        },
        News {
            id: 8,
            date: "2026-09-30",
            day: "09-30",
            year: "2026",
            cat: "community",
            cat_label: "社区",
            title: "语言路线图月度讨论汇总",
            summary: "本月的 RFC 讨论热点：错误处理方向、async 生态与 unsafe 规则演进。",
            source_url: "https://this-week-in-rust.org/",
            content: r#"<p>Rust 语言路线图完成了月度讨论，本月热点集中在三个方向：错误处理的下一步演进、async 生态的标准化议题，以及 unsafe 代码规则的细化。</p>
<p>讨论纪要已在官方渠道公开，各方向的进展会以周报形式在 This Week in Rust 持续跟踪。有意参与讨论的开发者可以直接在对应 tracking issue 下留言。</p>"#
        },
    ]
}

// ================= 博客 =================

#[derive(Serialize, Clone)]
pub struct BlogPost {
    pub id: i32,
    pub date: &'static str,
    pub title: &'static str,
    pub excerpt: &'static str,
    pub tag: &'static str,
    pub author: &'static str,
    pub read_time: &'static str,
    pub source_url: &'static str,
    pub content: &'static str,
}

pub fn blog() -> Vec<BlogPost> {
    vec![
        BlogPost {
            id: 1,
            date: "2026-11-20",
            title: "Rust 深度解读：过程宏 —— 编译器的外挂插件",
            excerpt: "过程宏是编译期的代码手术刀：接收 TokenStream，经 syn 解析、quote 生成。分清派生宏、属性宏与函数式宏，避开卫生性陷阱。",
            tag: "宏与元编程",
            author: "Ramble_Naylor",
            read_time: "10 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/171112948",
            content: r#"<p>声明宏只能做模式匹配，而过程宏突破了这层限制：它用任意 Rust 逻辑解析、修改和生成代码，相当于给编译器装了一个外挂插件。</p>
<h4>核心流程</h4>
<p>过程宏接收 <code>TokenStream</code>，用 <code>syn</code> 解析成语法树，处理后再用 <code>quote!</code> 生成新的代码。三步走完，编译期就完成了一次代码改写。</p>
<h4>三种形态</h4>
<ul>
<li><b>派生宏</b>：为结构体自动生成实现，例如给类型加上计时或序列化能力；</li>
<li><b>属性宏</b>：挂在函数或模块上方，改写被标注的目标；</li>
<li><b>函数式宏</b>：形如函数调用，输入输出都是 token 流。</li>
</ul>
<h4>卫生性注意点</h4>
<p>过程宏必须放在独立 crate 中实现。生成代码时要使用绝对路径，内部变量用双下划线命名，避免与调用方的标识符撞车——这类冲突排查起来往往很费时间。</p>"#
        },
        BlogPost {
            id: 2,
            date: "2026-11-13",
            title: "Rust 深度解读：值在内存里到底占几个字节",
            excerpt: "Option<&u32> 和 &u32 都是 8 字节，靠的是 niche 优化：空指针在引用中非法，正好拿来当 None。",
            tag: "内存布局",
            author: "Ramble_Naylor",
            read_time: "9 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/170744171",
            content: r#"<p>一个反直觉的事实：<code>Option&lt;&amp;u32&gt;</code> 和 <code>&amp;u32</code> 占用同样多的字节数。多出来的 <code>None</code> 分支，没有付出任何额外存储。</p>
<h4>niche 优化</h4>
<p>原因在于 <b>niche</b>（空位）优化：引用类型不允许为空指针，全零这个位模式在 <code>&amp;T</code> 中是非法值。编译器正好把这块空位拿来表示 <code>None</code>，于是 <code>Option</code> 不需要额外的标签位。</p>
<h4>同样受益的类型</h4>
<ul>
<li><code>Box&lt;T&gt;</code>、<code>NonNull&lt;T&gt;</code>：内部是指针，空指针可作 niche；</li>
<li><code>NonZero*</code> 系列：零值非法，天然自带空位；</li>
<li>由上述类型组合而成的嵌套结构，也可能继续瘦身。</li>
</ul>
<h4>能用来做什么</h4>
<p>把两者的关系讲清楚，就能反向推断 <code>Option&lt;T&gt;</code> 的实际占用：看 <code>T</code> 里是否存在“非法位模式”，有就能省掉标签。<code>size_of</code> 打印一下，比凭直觉猜靠谱得多。</p>"#
        },
        BlogPost {
            id: 3,
            date: "2026-11-03",
            title: "Rust 深度解读：宏 —— 写代码的代码",
            excerpt: "macro_rules! 靠语法树匹配（expr / ident / ty）生成代码，配合 $(...)* 做可变参数展开，卫生性保证内外作用域互不污染。",
            tag: "宏与元编程",
            author: "Ramble_Naylor",
            read_time: "8 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/169948632",
            content: r#"<p>宏在编译期生成代码，是 Rust 元编程的入口。声明宏用 <code>macro_rules!</code> 定义，本质是一组“模式 → 展开结果”的规则。</p>
<h4>匹配的是语法树，不是字符串</h4>
<p>模式里的片段说明符决定匹配粒度：<code>expr</code> 匹配表达式、<code>ident</code> 匹配标识符、<code>ty</code> 匹配类型。所以宏不会像文本替换那样把语法搞坏。</p>
<h4>可变参数靠重复符</h4>
<p><code>$(...)*</code> 让同一个模式重复展开，自定义 <code>my_vec!</code> 这类接受任意个参数的宏就靠它实现，配合同名的分隔符写法更清晰。</p>
<h4>卫生性</h4>
<p>宏内部声明的变量不会泄漏到调用方作用域，也不会意外捕获外部变量。这层保护让“写代码的代码”不至于变成调试噩梦。</p>
<p>三条主线记住即可：<b>模式匹配、重复展开、安全替换</b>。</p>"#
        },
        BlogPost {
            id: 4,
            date: "2026-11-02",
            title: "Rust 深度解读：高性能 Web 网关与 Axum 架构剖析",
            excerpt: "Axum 站在 hyper 与 tower 之上：万物皆 Service、提取器做类型化解包、State 零损耗共享，云原生场景下高并发低延迟。",
            tag: "Web 后端",
            author: "Ramble_Naylor",
            read_time: "12 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/169846089",
            content: r#"<p>Axum 建立在 <code>hyper</code> 与 <code>tower</code> 之上，把“类型安全、零成本抽象、极致可组合”这三件事同时做到了。</p>
<h4>万物皆 Service</h4>
<p>整个框架的抽象基座是 <code>Service</code> trait。路由、中间件、handler 都是 Service，所以它们能任意嵌套、自由组合，中间件不需要为某个框架单独适配。</p>
<h4>提取器做类型化解包</h4>
<p>Handler 的参数就是声明式的需求清单：要 JSON 就写 <code>Json&lt;T&gt;</code>，要路径参数就写 <code>Path&lt;T&gt;</code>。反序列化、校验、错误响应由提取器统一完成，业务代码只处理拿到的值。</p>
<h4>状态共享零损耗</h4>
<p><code>State&lt;T&gt;</code> 把共享状态注入每个 handler，配合 <code>Arc</code> 使用时不产生额外拷贝，编译期就确定了类型。</p>
<p>再加上 <code>tower-http</code> 提供的压缩、超时、CORS 等中间件，高并发、低延迟的网关形态基本就成型了。</p>"#
        },
        BlogPost {
            id: 5,
            date: "2026-11-02",
            title: "Rust 深度解读：异步流（Async Streams）与生成器的处理艺术",
            excerpt: "用 Stream trait 与 async-stream 的 yield 实现类似 Iterator 的异步迭代，适合 WebSocket、Kafka、SSE 这类连续数据流。",
            tag: "异步编程",
            author: "Ramble_Naylor",
            read_time: "9 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/169845850",
            content: r#"<p><code>Iterator</code> 处理的是“马上就有下一个”的序列，而现实里更多是“不知道什么时候才有下一个”。异步流补上的正是这个缺口。</p>
<h4>Stream trait</h4>
<p><code>Stream</code> 可以理解成异步版的 <code>Iterator</code>：每次取下一个值都要 <code>.await</code>，期间可以让出执行权，不阻塞线程。</p>
<h4>用生成器写法产出数据</h4>
<p><code>async-stream</code> 提供了 <code>yield</code> 风格的写法，把“循环 + 等待 + 产出”写成顺序代码，不必手写状态机。</p>
<h4>适用场景</h4>
<ul>
<li>WebSocket 消息推送；</li>
<li>Kafka 等消息队列的持续消费；</li>
<li>SSE（Server-Sent Events）流式响应。</li>
</ul>
<p>文中用 Tokio 演示了一条实时温度数据流，把“等待、产出、再等待”的节奏讲清楚后，剩下的就是套用。</p>"#
        },
        BlogPost {
            id: 6,
            date: "2026-11-02",
            title: "Rust 深度解读：Send 与 Sync 的本质与线程安全边界",
            excerpt: "Send 管所有权能否跨线程转移，Sync 管不可变引用能否共享。Rc / RefCell 不实现二者；.await 前别握着非 Send 值。",
            tag: "并发安全",
            author: "Ramble_Naylor",
            read_time: "10 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/169845788",
            content: r#"<p><code>Send</code> 与 <code>Sync</code> 是两个标记 trait，没有方法，却决定了类型能不能跨线程使用。</p>
<h4>各自管什么</h4>
<ul>
<li><b>Send</b>：所有权可以转移到另一个线程，<code>Arc&lt;T&gt;</code> 就是典型；</li>
<li><b>Sync</b>：<code>&amp;T</code> 可以同时被多个线程持有，<code>Mutex&lt;T&gt;</code> 满足这一点。</li>
</ul>
<h4>不满足的类型</h4>
<p><code>Rc</code> 的引用计数不是原子的，<code>RefCell</code> 的借用检查不是线程安全的，两者都不实现上述 trait，于是数据竞争在编译期就被挡住。</p>
<h4>自动推导与手动否定</h4>
<p>复合类型会按成员自动继承这两个属性：只要有一个成员不满足，整体就不满足。这种“传染性”正是安全的来源。</p>
<h4>异步中的两个坑</h4>
<p>一是 <code>.await</code> 之前不要持有非 <code>Send</code> 的变量，否则 Future 整体不再是 <code>Send</code>；二是尽早释放 <code>MutexGuard</code>，锁跨 await 持有很容易演变成死锁。</p>"#
        },
        BlogPost {
            id: 7,
            date: "2026-10-03",
            title: "Rust 实战：从零实现一个 RTMP 推流/拉流服务器",
            excerpt: "用 rtmp-rs 处理协议、tokio 驱动多连接，把所有权、trait、异步与并发安全落到一个真实流媒体服务器里。",
            tag: "项目实战",
            author: "Ramble_Naylor",
            read_time: "15 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/167037040",
            content: r#"<p>这一篇把前面讲过的所有权、trait、异步与并发安全，全部塞进一个能跑的项目：基于 Rust 的 RTMP 流媒体服务器。</p>
<h4>技术选型</h4>
<ul>
<li><code>rtmp-rs</code> 处理协议握手与消息解析；</li>
<li><code>tokio</code> 驱动多连接与异步 IO；</li>
<li><code>tracing</code> 记录全链路日志；</li>
<li><code>Mutex</code> 与 <code>AtomicUsize</code> 安全共享连接状态。</li>
</ul>
<h4>三条约柬</h4>
<p>实现过程中暴露出的三条硬约束，比 API 文档更有价值：</p>
<ul>
<li>只能拿到 <code>&amp;self</code> 时，想改状态就得依赖原子类型或锁；</li>
<li>库已经管理了共享，不需要再手动套一层 <code>Arc</code>；</li>
<li>锁不能跨 <code>.await</code> 持有，必须用块作用域限定生命周期。</li>
</ul>
<h4>最终形态</h4>
<p>推拉流鉴权、实时分发、完整日志追踪三件事跑通后，服务端的行为就完全可观测了。</p>"#
        },
        BlogPost {
            id: 8,
            date: "2026-10-02",
            title: "async/await：让一个线程同时等很多件事",
            excerpt: "async fn 不创建线程，只返回 Future；await 靠 poll 推进并让出控制权，编译器把 async 块变成隐式状态机。",
            tag: "异步编程",
            author: "Ramble_Naylor",
            read_time: "8 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/166993631",
            content: r#"<p><code>async fn</code> 不会创建线程，它只返回一个 <code>Future</code>。真正让任务跑起来的，是运行时。</p>
<h4>await 做了什么</h4>
<p><code>.await</code> 通过 <code>poll</code> 推进任务：就绪就继续，未就绪就把控制权交还给运行时。一个线程于是可以同时“等”很多件事，等的是 IO，不是 CPU。</p>
<h4>隐式状态机</h4>
<p>编译器会把 <code>async</code> 块转换成一个状态机，跨 <code>.await</code> 存活的局部变量会变成它的字段。这解释了为什么跨 await 持有变量会影响内存布局和 <code>Send</code> 性质。</p>
<h4>两个推论</h4>
<ul>
<li>Future 要在 await 之后继续有效，含有非 <code>Send</code> 值的 Future 就不能跨线程传递；</li>
<li>引用跨越 await 时，生命周期必须由借用检查器确认足够长。</li>
</ul>
<p>选型上记住一句话：<b>异步适合等待密集型，线程适合计算密集型</b>。</p>"#
        },
        BlogPost {
            id: 9,
            date: "2026-10-02",
            title: "无畏并发：为什么 Rust 能在编译期拦住数据竞争",
            excerpt: "从 E0373 讲清 move 闭包的必要性，用 Send / Sync 追踪跨线程约束，并说明 Rust 拦得住数据竞争、拦不住死锁。",
            tag: "并发安全",
            author: "Ramble_Naylor",
            read_time: "9 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/166993214",
            content: r#"<p>从一条 <code>E0373</code> 开始：闭包借用了局部变量，而线程活得比它久。加上 <code>move</code> 之后报错消失——这背后是所有权在起作用。</p>
<h4>move 为什么必要</h4>
<p>线程可能比创建它的作用域活得更久，借用出去的值随时可能失效。把所有权移进闭包，生命周期问题就消失了。</p>
<h4>Send 与 Sync 的分工</h4>
<p>标记 trait 决定了类型能不能跨线程转移、能不能共享引用。<code>Rc&lt;RefCell&lt;T&gt;&gt;</code> 与 <code>Arc&lt;Mutex&lt;T&gt;&gt;</code> 的对应关系，恰好展示了单线程结构与线程安全结构的一一映射。</p>
<h4>边界在哪里</h4>
<p>Rust 能在编译期防止数据竞争和非法借用，但<b>无法阻止死锁</b>——那属于逻辑错误，不是内存安全问题。“无畏并发”的准确含义是：并发错误尽量提前暴露在编译期，而不是运行时随机出现。</p>"#
        },
        BlogPost {
            id: 10,
            date: "2026-10-02",
            title: "智能指针：当只能有一个所有者不够用时",
            excerpt: "Box 打破无限大小、Rc 允许多所有者、RefCell 把借用检查挪到运行时，Rc<RefCell<T>> 是它们的组合解。",
            tag: "所有权",
            author: "Ramble_Naylor",
            read_time: "9 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/166993200",
            content: r#"<p>所有权规则很干净，但总会遇到两种情况：类型大小无法在编译期确定，或者确实需要多个所有者。</p>
<h4>三种指针的分工</h4>
<ul>
<li><b>Box</b>：把值放到堆上，类型大小因此固定下来，适合递归类型；仍是单一所有者。</li>
<li><b>Rc</b>：引用计数允许多个所有者，但只提供不可变访问。</li>
<li><b>RefCell</b>：把借用检查从编译期挪到运行时，实现内部可变性。</li>
</ul>
<h4>组合起来用</h4>
<p><code>Rc&lt;RefCell&lt;T&gt;&gt;</code> 同时满足“多所有者”和“可修改”，代价是运行时借用检查——违规时 panic 而不是编译报错。</p>
<h4>各自付的代价</h4>
<p>堆分配开销、非线程安全、运行时错误。三种代价恰好对应 Rust 的一贯思路：<b>默认严格，需要时显式放开</b>，放开的那一步必须自己承担后果。</p>"#
        },
        BlogPost {
            id: 11,
            date: "2026-10-01",
            title: "模块与包：为什么 Rust 默认不让你看见",
            excerpt: "分清 package、crate、module 三层，讲透 mod 与文件的对应、默认私有与 pub 各档可见性，以及跨文件路径写法。",
            tag: "工程组织",
            author: "Ramble_Naylor",
            read_time: "8 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/166944101",
            content: r#"<p>前面讲的都是单个文件里的语法。这一篇换到另一侧：当 <code>main.rs</code> 涨到八百行，代码该怎么放。</p>
<h4>三个层级</h4>
<ul>
<li><b>package</b>：一个 <code>Cargo.toml</code>，可以包含多个 crate；</li>
<li><b>crate</b>：一次编译的单位，有独立的根文件；</li>
<li><b>module</b>：crate 内部的命名空间，用 <code>mod</code> 声明。</li>
</ul>
<h4>默认私有</h4>
<p>模块内的条目默认对外不可见，需要 <code>pub</code> 逐层放开，还有 <code>pub(crate)</code>、<code>pub(super)</code> 等更细的档位。这一点和 Java、Python 差别最大。</p>
<h4>一条贯穿的主线</h4>
<p>你已经在好几处见过同一个模式：变量默认不可变、引用默认只读、<code>Result</code> 不处理就报警告。模块系统的可见性，是同一件事在工程层面的又一次落地——<b>默认收紧，需要时再显式打开</b>。</p>"#
        },
        BlogPost {
            id: 12,
            date: "2026-10-01",
            title: "闭包与迭代器：函数式写法",
            excerpt: "闭包捕获环境的三种方式、Fn / FnMut / FnOnce 的区别，以及迭代器适配器链为什么被称为零成本抽象。",
            tag: "语言基础",
            author: "Ramble_Naylor",
            read_time: "8 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/166943771",
            content: r#"<p>Rust 的迭代器写法看起来像函数式语言，但编译后和手写循环几乎没有差别。这篇讲清楚它为什么能做到。</p>
<h4>闭包怎么捕获环境</h4>
<p>闭包会按需要自动选择借用、可变借用或移动所有权，对应 <code>Fn</code>、<code>FnMut</code>、<code>FnOnce</code> 三种 trait。约束写在哪一层，决定了闭包能被调用几次。</p>
<h4>适配器链</h4>
<p><code>map</code>、<code>filter</code>、<code>take</code> 都是惰性的，只有遇到 <code>collect</code>、<code>sum</code> 这类消费者才真正开始迭代。中间不产生临时集合，是性能的关键。</p>
<h4>零成本从哪来</h4>
<p>单态化把每条适配器链展开成具体类型的循环，编译器再顺手内联。所以“写得像函数式”和“跑得像手写循环”可以同时成立。</p>"#
        },
        BlogPost {
            id: 13,
            date: "2026-09-22",
            title: "dyn Trait 与动态分发：具体类型要等到运行时才知道",
            excerpt: "Box<dyn Draw> 靠虚表实现异构容器，代价是间接调用、无法内联、胖指针；只有 dyn 兼容的 trait 才能生成虚表。",
            tag: "类型系统",
            author: "Ramble_Naylor",
            read_time: "9 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/166344209",
            content: r#"<p><code>Vec&lt;Box&lt;dyn Draw&gt;&gt;</code> 能装下任意实现了 <code>Draw</code> 的类型，这是泛型做不到的——泛型要求集合元素类型一致。</p>
<h4>虚表机制</h4>
<p><code>dyn Trait</code> 是一个胖指针：数据指针加虚表指针。调用方法时先查虚表再跳转，所以具体实现可以晚到运行时才确定。</p>
<h4>代价清单</h4>
<ul>
<li>间接调用，无法内联；</li>
<li>胖指针占两个机器字；</li>
<li>编译器难以做跨调用的优化。</li>
</ul>
<h4>dyn 兼容性</h4>
<p>并非所有 trait 都能生成虚表：方法签名不能依赖 <code>Self</code>、不能有泛型参数、不能有关联函数。这类限制被称为 dyn compatibility。</p>
<h4>怎么选</h4>
<p>默认用泛型，只有在需要异构容器或想控制编译体积与单态化膨胀时，才显式引入 <code>dyn</code>。Java 默认动态分发，Rust 让你自己选——代价和收益都摆在明面上。</p>"#
        },
        BlogPost {
            id: 14,
            date: "2026-09-22",
            title: "trait：一份可以事后贴上去的行为契约",
            excerpt: "trait 是行为契约而非继承；四种泛型约束写法各有取舍，孤儿规则逼出 newtype 模式。",
            tag: "类型系统",
            author: "Ramble_Naylor",
            read_time: "9 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/166344033",
            content: r#"<p>一条 <code>PartialOrd</code> 的报错，牵出 trait 的全部要点。</p>
<h4>契约，不是继承</h4>
<p>trait 描述“这个类型能做什么”，和它“是什么”无关。同一个类型可以事后实现任意多个 trait，也可以为 trait 提供默认方法。</p>
<h4>四种约束写法</h4>
<ul>
<li><code>impl Trait</code>：参数位置最简洁；</li>
<li><code>T: Trait</code>：需要多次引用 <code>T</code> 时更清楚；</li>
<li><code>T: A + B</code>：组合多个约束；</li>
<li><code>where</code> 子句：约束多到影响可读性时使用。</li>
</ul>
<h4>孤儿规则</h4>
<p>只有当 trait 或类型至少有一个属于当前 crate 时，才能写这个实现。这条规则保证了全局一致性，也解释了为什么 <code>Vec</code> 不能直接实现 <code>Display</code>。</p>
<h4>newtype 绕过</h4>
<p>包一层新类型 <code>struct Wrapper(Vec&lt;T&gt;)</code>，类型就归你所有，实现立刻合法。这是孤儿规则下最常用的破局方式。</p>"#
        },
        BlogPost {
            id: 15,
            date: "2026-09-16",
            title: "泛型：为什么 Rust 的抽象不付运行时代价",
            excerpt: "单态化在编译期为每个具体类型生成专属代码，换来零开销；代价是编译时间与二进制体积。",
            tag: "类型系统",
            author: "Ramble_Naylor",
            read_time: "9 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/165615113",
            content: r#"<p>三种语言对泛型给出了三种答案：Java 用类型擦除，Python 运行时不做检查，Rust 用单态化。</p>
<h4>单态化是什么</h4>
<p>编译器在编译期为每个具体类型生成一份专属代码。调用处没有运行时类型检查，也没有装箱拆箱，生成的机器码和你手写针对该类型的版本基本一致。</p>
<h4>代价</h4>
<ul>
<li>编译时间随实例数量增长；</li>
<li>二进制体积增大，嵌入式场景需要权衡；</li>
<li>代码缓存压力上升，极端情况下反而影响性能。</li>
</ul>
<h4>和约束的关系</h4>
<p>泛型本身不保证类型可操作，必须用 <code>T: PartialOrd</code> 之类的约束声明能力。约束在编译期检查，不产生运行时开销——这是“零成本抽象”的完整含义：<b>不用的不付钱，用的付得和手写一样多</b>。</p>"#
        },
        BlogPost {
            id: 16,
            date: "2026-09-16",
            title: "错误是一种值：Result、? 与 panic!",
            excerpt: "Result 是一等值，? 负责传播，From 负责统一错误类型。调用方能处理的就返回 Result，否则才 panic。",
            tag: "错误处理",
            author: "Ramble_Naylor",
            read_time: "9 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/165613843",
            content: r#"<p>Rust 没有异常。可恢复的错误用 <code>Result&lt;T, E&gt;</code> 表示，不可恢复的用 <code>panic!</code> 终止。</p>
<h4>Result 是一等值</h4>
<p>它能被匹配、被链式处理、被存进结构体。<code>#[must_use]</code> 让忽略返回值变成编译警告，错误不会悄悄溜走。</p>
<h4>? 做传播</h4>
<p><code>?</code> 遇到 <code>Err</code> 就提前返回，遇到 <code>Ok</code> 就取出值。配合 <code>From</code> trait，不同类型的错误会自动转换，函数签名里只需要声明一个统一的错误类型。</p>
<h4>什么时候 panic</h4>
<p>判断标准只有一条：<b>调用方能不能合理处理</b>。能，就返回 <code>Result</code>；不能，或者继续执行下去必然出错，才用 <code>panic!</code>。</p>
<p><code>unwrap</code> 与 <code>expect</code> 只适合示例、测试，以及你已经确知不会失败的场景。</p>"#
        },
        BlogPost {
            id: 17,
            date: "2026-09-11",
            title: "枚举与 match：一个值只能是几种情况之一",
            excerpt: "enum 让变体携带不同数据，match 强制穷尽检查；Option 用枚举取代 null，把空指针错误挡在编译期。",
            tag: "语言基础",
            author: "Ramble_Naylor",
            read_time: "8 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/164996410",
            content: r#"<p>当一个值只可能是几种情况之一，而且每种情况携带的数据还不一样，这就是 enum 的主场。</p>
<h4>变体可以带数据</h4>
<p>和 C 语言那种纯标签的枚举不同，Rust 的每个变体都可以附带不同类型、不同数量的数据。</p>
<h4>match 强制穷尽</h4>
<p>编译器要求所有变体都被覆盖，漏一个就报错。新增变体时，所有处理它的地方都会立刻暴露出来——这是重构时最有用的一道保险。</p>
<h4>Option 取代 null</h4>
<p><code>Option&lt;T&gt;</code> 只有 <code>Some</code> 和 <code>None</code> 两个变体，把“可能缺失”写进了类型。要取值就必须显式处理 <code>None</code>，空指针错误因此在编译期就消失了。</p>
<p>只需处理一种情况时，<code>if let</code> 能让代码更短。</p>"#
        },
        BlogPost {
            id: 18,
            date: "2026-09-10",
            title: "结构体与 impl：把散落的变量装进自己的类型",
            excerpt: "struct 定义数据、impl 绑定行为，三种方法接收者精准控制访问权限；没有构造函数，习惯用 new 关联函数。",
            tag: "语言基础",
            author: "Ramble_Naylor",
            read_time: "7 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/164869457",
            content: r#"<p><code>struct</code> 负责数据，<code>impl</code> 负责行为，两者分开写是 Rust 的显式风格。</p>
<h4>字段拥有所有权</h4>
<p>结构体字段和其他值一样遵循移动语义，赋值即转移，使用前必须明确归属。</p>
<h4>三种接收者</h4>
<ul>
<li><code>&amp;self</code>：只读方法，最常见；</li>
<li><code>&amp;mut self</code>：需要修改自身状态；</li>
<li><code>self</code>：消耗所有权，常用于链式构建或类型转换。</li>
</ul>
<p>接收者写错，往往不是语法问题，而是设计问题：它暴露了调用方到底有没有权利改这个值。</p>
<h4>没有构造函数</h4>
<p>Rust 不提供构造语法，惯例是写一个 <code>new</code> 关联函数返回实例。<code>#[derive(Debug)]</code> 可以自动生成调试输出，省掉大段样板代码。</p>"#
        },
        BlogPost {
            id: 19,
            date: "2026-08-31",
            title: "切片：指向一段数据，而不是全部",
            excerpt: "切片用指针加长度引用连续数据而不拥有所有权；&str 与 String、&String 的区别，以及为什么参数优先用 &str。",
            tag: "所有权",
            author: "Ramble_Naylor",
            read_time: "7 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/164224220",
            content: r#"<p>切片是最轻量的“部分视图”：一个起始指针加一个长度，指向一段连续数据，但不拥有它。</p>
<h4>三种字符串要分清</h4>
<ul>
<li><code>String</code>：拥有所有权，可增长；</li>
<li><code>&amp;String</code>：对 String 的引用；</li>
<li><code>&amp;str</code>：字符串切片，不拥有数据，字符串字面量本身就是它。</li>
</ul>
<h4>函数参数优先用 &str</h4>
<p>写 <code>&amp;str</code> 时，<code>String</code> 和 <code>&amp;String</code> 都能通过解引用强制转换传进来；写 <code>&amp;String</code> 则把调用方绑死在一种类型上。</p>
<h4>返回切片而不是下标</h4>
<p>返回切片能把越界这类运行时错误提前到编译期，借用检查器还会顺带保证这块数据在使用期间不被修改。</p>
<p><code>&amp;[T]</code> 是同一套机制在任意元素类型上的推广。</p>"#
        },
        BlogPost {
            id: 20,
            date: "2026-08-31",
            title: "生命周期：给编译器的一张存活说明书",
            excerpt: "借用检查器靠生命周期标注确认引用不悬垂；函数是黑盒时无法推断输出与输入的关系，这时必须手写 <'a>。",
            tag: "所有权",
            author: "Ramble_Naylor",
            read_time: "9 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/164223440",
            content: r#"<p>生命周期标注不改变任何运行时行为，它只是写给借用检查器的一张存活说明书。</p>
<h4>为什么需要标注</h4>
<p>作用域肉眼可见时，编译器自己能比较出谁活得更久。但函数对调用方是黑盒，当有多个引用输入时，它无法判断返回的引用跟着谁走——这时必须由你声明。</p>
<h4>写法</h4>
<p>用 <code>&lt;'a&gt;</code> 声明生命周期参数，再把它绑定到输入和输出的引用上，等于告诉编译器：返回值不能活得比这个输入更久。</p>
<h4>省略规则</h4>
<p>大多数场景不需要手写，编译器有一套省略规则自动补全：单个输入引用直接沿用；有 <code>&amp;self</code> 时默认绑定到 self。只有规则覆盖不了的多输入场景才需要显式标注。</p>
<h4>'static</h4>
<p><code>'static</code> 表示整个程序期间有效，字符串字面量就是这种类型。它是最长的生命周期，通常不该用来“消掉”报错。</p>"#
        },
        BlogPost {
            id: 21,
            date: "2026-08-28",
            title: "只借不占：Rust 的引用与借用",
            excerpt: "引用让借用而不是夺取所有权；不可变借用可共存，可变借用互斥，借用范围到最后一处使用为止。",
            tag: "所有权",
            author: "Ramble_Naylor",
            read_time: "7 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/164150753",
            content: r#"<p>每次都转移所有权太笨重。引用提供了另一种选择：只看不拿。</p>
<h4>两条基本规则</h4>
<ul>
<li>同一时间可以有任意多个不可变借用；</li>
<li>可变借用必须独占，不能和任何其他借用共存。</li>
</ul>
<p>这两条合起来就杜绝了“一边读一边改”导致的数据不一致。</p>
<h4>借用什么时候结束</h4>
<p>不是到作用域末尾，而是到最后一次使用为止（NLL）。所以“先借用、用完再改”的写法是合法的，不必为了绕过报错去加额外的大括号。</p>
<h4>和所有权的分工</h4>
<p>需要长期持有、需要转移给别人，就取所有权；只是临时读一读、算一算，就借用。这个判断几乎能解决日常遇到的大多数所有权报错。</p>"#
        },
        BlogPost {
            id: 22,
            date: "2026-08-28",
            title: "没有 GC 的 Rust，凭什么保证内存安全？",
            excerpt: "用 Java / Python 作对照：没有垃圾回收也不用手动 free，靠的是所有权这一整套编译期检查。",
            tag: "所有权",
            author: "Ramble_Naylor",
            read_time: "8 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/164150428",
            content: r#"<p>如果你一直写 Java 或 Python，第一次听说 Rust 时会愣一下：没有垃圾回收，也不需要手动释放内存，却能保证不泄漏、不悬垂、不重复释放。</p>
<h4>这不是既要又要</h4>
<p>答案是所有权。每个值有且只有一个所有者，所有者离开作用域，值就被释放。释放时机在编译期就确定了，不需要运行时扫描，也不需要人工插手。</p>
<h4>和另外两条路的区别</h4>
<ul>
<li>GC：安全，但运行时需要付出停顿与额外内存；</li>
<li>手动管理：没有运行时开销，但把正确性押在人的注意力上；</li>
<li>所有权：把检查挪到编译期，两者兼得，代价是学习曲线。</li>
</ul>
<h4>它是基石</h4>
<p>借用、生命周期、并发安全，全都是所有权规则的延伸。理解这一层，后面所有内容都会顺很多。</p>"#
        },
        BlogPost {
            id: 23,
            date: "2022-03-28",
            title: "Rust-Sqlx 极简教程",
            excerpt: "sqlx 原生异步、编译期校验 SQL、多数据库多运行时、内置连接池，但它不是 ORM。",
            tag: "数据库",
            author: "Ramble_Naylor",
            read_time: "10 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/123772038",
            content: r#"<p><code>sqlx</code> 是 Rust 生态里常用的数据库访问工具，定位是“异步 SQL 客户端”，而不是 ORM。</p>
<h4>几个特点</h4>
<ul>
<li><b>原生异步</b>：高并发场景下表现更好；</li>
<li><b>编译期检查查询</b>：<code>cargo build</code> 阶段就能校验 SQL 与返回类型是否匹配；</li>
<li><b>多数据库</b>：PostgresSQL、MySQL、SQLite、MSSQL、MariaDB；</li>
<li><b>多运行时</b>：tokio、async-std 等主流运行时都支持；</li>
<li><b>内置连接池</b>与查询缓存。</li>
</ul>
<h4>要注意的地方</h4>
<p>编译期检查需要能连上数据库或提供离线元数据，CI 环境要提前准备好。另外它不做实体映射，SQL 仍然要自己写——这正是它轻的原因。</p>"#
        },
        BlogPost {
            id: 24,
            date: "2022-03-22",
            title: "Rust 极简教程",
            excerpt: "从安装、cargo 常用命令到所有权、切片、结构体、枚举、集合、泛型、trait、并发，一份完整的入门索引。",
            tag: "入门",
            author: "Ramble_Naylor",
            read_time: "20 分钟",
            source_url: "https://blog.csdn.net/Naylor_5/article/details/123674276",
            content: r#"<p>这是一篇覆盖面很广的入门总览，适合作为学习路线的索引，按需跳到对应小节。</p>
<h4>环境与工具链</h4>
<p>安装 rustup、认识核心组件，熟悉 <code>cargo new / build / run / test</code> 这几个最常用的命令。</p>
<h4>语言核心</h4>
<ul>
<li>标量类型与复合类型；</li>
<li>所有权、引用与切片；</li>
<li>结构体、枚举与 match；</li>
<li>Option 与 if let。</li>
</ul>
<h4>工程与生态</h4>
<p>模块与命名空间、可见性控制、跨文件引用、引入第三方 crate、泛型与 trait（接口）、文件 IO。</p>
<h4>进阶</h4>
<p>面向对象写法、线程与消息传递、互斥锁、引用计数。这些内容串起来，基本就是 Rust 的完整入门地图。</p>"#
        },
    ]
}

// ================= 活动 =================

#[derive(Serialize, Clone)]
pub struct Event {
    pub id: i32,
    pub day: &'static str,
    pub year: &'static str,
    pub date_full: &'static str,
    pub title: &'static str,
    pub mode: &'static str, // "online" | "offline"
    pub place: &'static str,
    pub status: &'static str, // "open" | "tbd"
    pub summary: &'static str,
    pub source_url: &'static str,
    pub content: &'static str,
}

pub fn events() -> Vec<Event> {
    vec![
        Event {
            id: 1,
            day: "12-05",
            year: "2026",
            date_full: "2026-12-05",
            title: "Rust 语言路线图月度线上讨论会",
            mode: "online",
            place: "线上",
            status: "open",
            summary: "与语言工作组一起回顾本月路线图进展，现场提问环节用英文交流。",
            source_url: "https://blog.rust-lang.org/",
            content: r#"<h4>基本信息</h4>
<p>时间：2026-12-05（周六）20:00 – 21:30（北京时间）<br>形式：90 分钟视频会议（报名后发放链接）<br>语言：英文</p>
<h4>议程</h4>
<p>① 路线图进展汇报（约 30 分钟）：本月各 working group 的里程碑与阻塞点。<br>② 现场提问（约 40 分钟）：围绕错误处理方向、async 生态与 unsafe 规则的进展提问。<br>③ 自由交流（约 20 分钟）。</p>
<h4>报名</h4>
<p>报名通道已开启，名额不限。会议录制将在社区渠道发布，无法到场的开发者可观看回放。</p>"#
        },
        Event {
            id: 2,
            day: "12-18",
            year: "2026",
            date_full: "2026-12-18",
            title: "Async & Safe Rust 线上工作坊",
            mode: "online",
            place: "线上",
            status: "open",
            summary: "两小时动手工作坊：Send/Sync 边界、Future 组合与常见的 async 陷阱。",
            source_url: "https://tokio.rs/",
            content: r#"<h4>基本信息</h4>
<p>时间：2026-12-18（周五）20:00 – 22:00（北京时间）<br>形式：在线直播 + 浏览器 Playground 实时编码<br>前置要求：熟悉 async/await 基本语法</p>
<h4>内容</h4>
<p>① Send/Sync 边界分析：为什么你的 Future 不能跨线程？<br>② Future 组合：join / select / race 的正确姿势与性能差异。<br>③ 常见 async 陷阱：.await 之后的生命周期问题、阻塞调用误入 async 上下文、pin 的直觉建立。</p>
<h4>报名</h4>
<p>报名中，建议提前准备好 Rust Playground 环境。工作坊录屏与示例代码将在活动后公开。</p>"#
        },
        Event {
            id: 3,
            day: "12-19",
            year: "2026",
            date_full: "2026-12-19",
            title: "北京 Rust Meetup #12",
            mode: "offline",
            place: "北京",
            status: "open",
            summary: "三个分享席位：Web 服务、CLI 工具与嵌入式实践，附自由交流环节。",
            source_url: "https://rustcc.cn/",
            content: r#"<h4>基本信息</h4>
<p>时间：2026-12-19（周六）19:00 – 21:00<br>地点：北京（详细地址报名后公布）</p>
<h4>议程</h4>
<p>① 用 axum 构建高并发 Web 服务的压测与调优（20 分钟 + 问答）<br>② Rust CLI 工具实战：从 clap 到交叉编译发布（20 分钟 + 问答）<br>③ 嵌入式入门：probe-rs 调试工作流（20 分钟 + 问答）</p>
<h4>参与方式</h4>
<p>现场交流环节不设门槛，欢迎新手参加。报名通道已开启，场地容量有限，报满即止。</p>"#
        },
        Event {
            id: 4,
            day: "01-10",
            year: "2027",
            date_full: "2027-01-10",
            title: "上海 Rust 安全与系统编程分享会",
            mode: "offline",
            place: "上海",
            status: "tbd",
            summary: "围绕内存安全、unsafe 规范与 FFI 边界的技术分享，场地与讲者陆续公布。",
            source_url: "https://rustcc.cn/",
            content: r#"<h4>基本信息</h4>
<p>时间：2027-01-10（周六）<br>地点：上海（场地确认中）<br>状态：筹备中，讲者与场地信息陆续公布</p>
<h4>预计议题</h4>
<p>① 内存安全视角下的系统编程：Rust 在关键路径上的落地经验。<br>② unsafe 规范：如何给 unsafe 模块建立可审计的不变量文档。<br>③ FFI 边界设计：C/++ 与 Rust 混合项目的工程实践。</p>
<p>关注本站活动日历，信息确认后第一时间更新报名通道。</p>"#
        },
        Event {
            id: 5,
            day: "01-24",
            year: "2027",
            date_full: "2027-01-24",
            title: "Rust Foundation 年度社区日",
            mode: "online",
            place: "线上",
            status: "tbd",
            summary: "基金会年度社区活动：治理回顾、资助项目展示与跨社区圆桌。",
            source_url: "https://www.rustfoundation.org/",
            content: r#"<h4>基本信息</h4>
<p>时间：2027-01-24（周六）<br>形式：线上直播<br>状态：筹备中，具体议程待官方公布</p>
<h4>预计内容</h4>
<p>① 基金会年度治理与路线图回顾。<br>② 资助项目代表展示：工具链、安全与教育方向的进展。<br>③ 跨社区圆桌：国际社区与中文社区的协作机会。</p>
<p>活动链接与议程确认后将更新到本页面，并同步推送。</p>"#
        },
        Event {
            id: 6,
            day: "03",
            year: "2027",
            date_full: "2027-03",
            title: "Rust 中国 2027 年度大会",
            mode: "offline",
            place: "中国",
            status: "tbd",
            summary: "中文社区年度大会筹备中：主题演讲、分论坛与闪电演讲征集将陆续开启。",
            source_url: "https://rustcc.cn/",
            content: r#"<h4>基本信息</h4>
<p>时间：2027 年 3 月（具体日期待官宣）<br>地点：中国（城市确认中）<br>状态：筹备启动</p>
<h4>大会结构（规划中）</h4>
<p>① 主题演讲：语言演进与生态趋势。<br>② 分论坛：Web 服务、系统编程、嵌入式、游戏与图形、教育。<br>③ 闪电演讲：5 分钟短分享，面向一线开发者。<br>④ 展区与自由交流。</p>
<p>讲者征集（CFP）将于 2026 年底开启，关注本站活动日历获取最新进展。</p>"#
        },
    ]
}
