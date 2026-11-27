<script>
  import { onMount } from "svelte";
  import { api } from "../lib/api.js";
  import Icon from "../components/Icon.svelte";
  import Reveal from "../components/Reveal.svelte";

  let news = $state([]);
  let events = $state([]);
  onMount(async () => {
    try {
      [news, events] = await Promise.all([api.news(3), api.events(3)]);
    } catch (e) {
      console.error(e);
    }
  });

  const stats = [
    ["27", "精选资源"],
    ["5", "大板块"],
    ["每周", "持续更新"],
    ["100%", "社区驱动"],
  ];
  const sections = [
    ["#/resources", "grid", "资源导航", "官方文档、工具链、学习资料与生态框架的精选目录，支持分类筛选。"],
    ["#/news", "news", "新闻速递", "版本发布、基金会动态、生态更新与安全公告，按分类快速浏览。"],
    ["#/blog", "pen", "博客精选", "CSDN 专栏《Rust》24 篇深度长文，从所有权到异步、并发与工程实践。"],
    ["#/events", "calendar", "活动日历", "RustConf、社区 Meetup、线上工作坊与分享会的最新日程。"],
    ["https://doc.rust-lang.org/", "book", "官方入口", "直达 Rust 官方网站、文档、博客与 Playground，第一手信息。"],
    ["https://www.reddit.com/r/rust/", "users", "社区生态", "Reddit、Discord、This Week in Rust——与全球 Rust 社区保持同步。"],
  ];
  const featured = [
    ["https://doc.rust-lang.org/book/", "book", "Rust 官方教程", "The Rust Book：最权威的官方入门书，系统讲解所有权与类型系统。"],
    ["https://rustlings.github.io/", "check", "Rustlings", "通过 60+ 个小练习动手学习语法与核心概念，报错驱动式学习。"],
    ["https://crates.io", "box", "crates.io", "官方包注册表，数百万个 crate：框架、工具、库应有尽有。"],
    ["https://this-week-in-rust.org", "news", "This Week in Rust", "每周生态汇总：新 crate、RFC 讨论、语言路线图一网打尽。"],
  ];
  const statusLabel = (s) => (s === "open" ? "报名中" : "详情待定");
  const modeLabel = (e) => (e.mode === "online" ? "线上" : `线下 · ${e.place}`);
</script>

<!-- Hero -->
<section class="relative overflow-hidden px-4 pb-16 pt-20 sm:px-6 sm:pt-24">
  <div class="hero-grid pointer-events-none absolute inset-0" aria-hidden="true"></div>
  <div
    class="pointer-events-none absolute inset-0"
    aria-hidden="true"
    style="background: radial-gradient(ellipse 700px 340px at 50% -8%, rgb(249 115 22 / 0.10), transparent 70%), radial-gradient(ellipse 480px 260px at 82% 4%, rgb(37 99 235 / 0.06), transparent 70%)"
  ></div>
  <div class="relative mx-auto max-w-6xl text-center">
    <span
      class="mb-7 inline-flex items-center gap-2 rounded-full border border-zinc-200 bg-white px-4 py-1.5 text-[13px] font-medium text-zinc-500 shadow-sm dark:border-zinc-800 dark:bg-zinc-950 dark:text-zinc-400"
    >
      <span class="h-[7px] w-[7px] rounded-full bg-orange-500"></span>
      SAFE · FAST · PRODUCTIVE
    </span>
    <h1 class="mx-auto max-w-3xl text-[clamp(38px,7vw,68px)] font-extrabold leading-[1.12] tracking-tight">
      探索 Rust 的<br />
      <span class="bg-gradient-to-r from-orange-500 via-orange-600 to-amber-700 bg-clip-text text-transparent dark:from-orange-300 dark:via-orange-400 dark:to-orange-500">整个生态</span>
    </h1>
    <p class="mx-auto mt-6 max-w-xl text-[clamp(16px,2.2vw,18px)] leading-8 text-zinc-500 dark:text-zinc-400">
      从官方文档、学习路线到生态框架、社区新闻与线下活动——RustHub 把 Rust 世界的资源聚合在一个地方。
    </p>
    <div class="mt-9 flex flex-wrap justify-center gap-3">
      <a
        href="#/resources"
        class="inline-flex items-center justify-center rounded-full bg-zinc-900 px-7 py-3 text-[15px] font-semibold text-white transition-all hover:-translate-y-0.5 hover:bg-zinc-700 dark:bg-zinc-50 dark:text-zinc-900 dark:hover:bg-zinc-200"
      >浏览资源</a>
      <a
        href="#/news"
        class="inline-flex items-center justify-center rounded-full border border-zinc-200 bg-white px-7 py-3 text-[15px] font-semibold text-zinc-900 transition-all hover:-translate-y-0.5 hover:border-zinc-300 hover:bg-zinc-50 dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-50 dark:hover:border-zinc-600 dark:hover:bg-zinc-900"
      >查看新闻</a>
    </div>
    <Reveal>
      <div class="mx-auto mt-16 grid max-w-2xl grid-cols-2 gap-6 border-t border-zinc-200 pt-9 sm:grid-cols-4 dark:border-zinc-800">
        {#each stats as [v, l]}
          <div class="text-center">
            <b class="block text-3xl font-extrabold tracking-tight">{v}</b>
            <span class="text-[13px] text-zinc-500 dark:text-zinc-400">{l}</span>
          </div>
        {/each}
      </div>
    </Reveal>
  </div>
</section>

<!-- 板块导航 -->
<section class="px-4 py-16 sm:px-6 sm:py-20">
  <div class="mx-auto max-w-6xl">
    <Reveal>
      <div class="mx-auto mb-11 max-w-xl text-center">
        <h2 class="text-3xl font-extrabold tracking-tight sm:text-4xl">板块导航</h2>
        <p class="mt-3 text-zinc-500 dark:text-zinc-400">选择你感兴趣的方向，直达对应板块。</p>
      </div>
    </Reveal>
    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      {#each sections as [href, icon, title, desc]}
        <Reveal>
          <a
            {href}
            target={href.startsWith("http") ? "_blank" : undefined}
            rel={href.startsWith("http") ? "noopener" : undefined}
            class="group flex h-full flex-col rounded-2xl border border-zinc-200 bg-white p-6 transition-all hover:-translate-y-1 hover:border-zinc-300 hover:shadow-lg dark:border-zinc-800 dark:bg-zinc-950 dark:hover:border-zinc-700"
          >
            <span class="mb-4 grid h-11 w-11 place-items-center rounded-xl bg-orange-500/10 text-orange-600 dark:text-orange-400">
              <Icon name={icon} />
            </span>
            <h3 class="mb-2 text-[17px] font-bold tracking-tight">{title}</h3>
            <p class="flex-1 text-sm leading-6 text-zinc-500 dark:text-zinc-400">{desc}</p>
            <span class="mt-4 text-sm font-semibold text-orange-600 group-hover:text-orange-500 dark:text-orange-400">进入 →</span>
          </a>
        </Reveal>
      {/each}
    </div>
  </div>
</section>

<!-- 精选资源 -->
<section class="bg-zinc-50 px-4 py-16 sm:px-6 sm:py-20 dark:bg-zinc-900/40">
  <div class="mx-auto max-w-6xl">
    <Reveal>
      <div class="mx-auto mb-11 max-w-xl text-center">
        <h2 class="text-3xl font-extrabold tracking-tight sm:text-4xl">精选资源</h2>
        <p class="mt-3 text-zinc-500 dark:text-zinc-400">入门到进阶，这些是每个 Rustacean 都值得收藏的入口。</p>
      </div>
    </Reveal>
    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
      {#each featured as [href, icon, title, desc]}
        <Reveal>
          <a
            {href}
            target="_blank"
            rel="noopener"
            class="group flex h-full flex-col rounded-2xl border border-zinc-200 bg-white p-6 transition-all hover:-translate-y-1 hover:border-zinc-300 hover:shadow-lg dark:border-zinc-800 dark:bg-zinc-950 dark:hover:border-zinc-700"
          >
            <span class="mb-4 grid h-11 w-11 place-items-center rounded-xl bg-orange-500/10 text-orange-600 dark:text-orange-400">
              <Icon name={icon} />
            </span>
            <h3 class="mb-2 text-[17px] font-bold tracking-tight">{title}</h3>
            <p class="text-sm leading-6 text-zinc-500 dark:text-zinc-400">{desc}</p>
          </a>
        </Reveal>
      {/each}
    </div>
  </div>
</section>

<!-- 最新动态 -->
<section class="px-4 py-16 sm:px-6 sm:py-20">
  <div class="mx-auto max-w-6xl">
    <Reveal>
      <div class="mx-auto mb-11 max-w-xl text-center">
        <h2 class="text-3xl font-extrabold tracking-tight sm:text-4xl">最新动态</h2>
        <p class="mt-3 text-zinc-500 dark:text-zinc-400">版本、社区与活动，一手掌握。</p>
      </div>
    </Reveal>
    <div class="grid gap-5 lg:grid-cols-[1.2fr_1fr]">
      <Reveal>
        <div class="overflow-hidden rounded-2xl border border-zinc-200 bg-white dark:border-zinc-800 dark:bg-zinc-950">
          <div class="flex items-center justify-between border-b border-zinc-200 px-5 py-4 dark:border-zinc-800">
            <h3 class="text-[15px] font-bold">最新新闻</h3>
            <a class="text-[13px] text-orange-600 hover:text-orange-500 dark:text-orange-400" href="#/news">全部 →</a>
          </div>
          {#each news as n}
            <a href="#/news/{n.id}" class="block border-b border-zinc-100 px-5 py-4 transition-colors last:border-0 hover:bg-zinc-50 dark:border-zinc-800/60 dark:hover:bg-zinc-900">
              <span class="block text-[14.5px] font-medium">{n.title}</span>
              <span class="mt-0.5 block text-xs text-zinc-500 dark:text-zinc-400">{n.date} · {n.cat_label}</span>
            </a>
          {:else}
            <p class="px-5 py-8 text-center text-sm text-zinc-500">加载中…</p>
          {/each}
        </div>
      </Reveal>
      <Reveal>
        <div class="overflow-hidden rounded-2xl border border-zinc-200 bg-white dark:border-zinc-800 dark:bg-zinc-950">
          <div class="flex items-center justify-between border-b border-zinc-200 px-5 py-4 dark:border-zinc-800">
            <h3 class="text-[15px] font-bold">近期活动</h3>
            <a class="text-[13px] text-orange-600 hover:text-orange-500 dark:text-orange-400" href="#/events">全部 →</a>
          </div>
          {#each events as e}
            <a href="#/events/{e.id}" class="block border-b border-zinc-100 px-5 py-4 transition-colors last:border-0 hover:bg-zinc-50 dark:border-zinc-800/60 dark:hover:bg-zinc-900">
              <span class="block text-[14.5px] font-medium">{e.title}</span>
              <span class="mt-0.5 block text-xs text-zinc-500 dark:text-zinc-400">{e.date_full} · {modeLabel(e)} · {statusLabel(e.status)}</span>
            </a>
          {:else}
            <p class="px-5 py-8 text-center text-sm text-zinc-500">加载中…</p>
          {/each}
        </div>
      </Reveal>
    </div>
  </div>
</section>

<!-- CTA -->
<section class="px-4 pb-20 sm:px-6">
  <div
    class="mx-auto max-w-6xl rounded-3xl border border-zinc-200 bg-white px-6 py-14 text-center dark:border-zinc-800 dark:bg-zinc-950"
    style="background-image: radial-gradient(ellipse 500px 220px at 50% -20%, rgb(249 115 22 / 0.10), transparent 70%)"
  >
    <h2 class="text-2xl font-extrabold tracking-tight sm:text-3xl">准备好开始写 Rust 了吗？</h2>
    <p class="mt-3 text-zinc-500 dark:text-zinc-400">安装 rustup 只需一条命令，5 分钟后你就能运行第一个程序。</p>
    <div class="mt-7 flex flex-wrap justify-center gap-3">
      <a
        href="https://rustup.rs"
        target="_blank"
        rel="noopener"
        class="inline-flex items-center justify-center rounded-full bg-zinc-900 px-7 py-3 text-[15px] font-semibold text-white transition-all hover:-translate-y-0.5 hover:bg-zinc-700 dark:bg-zinc-50 dark:text-zinc-900 dark:hover:bg-zinc-200"
      >安装 Rust 工具链</a>
      <a
        href="https://play.rust-lang.org"
        target="_blank"
        rel="noopener"
        class="inline-flex items-center justify-center rounded-full border border-zinc-200 bg-white px-7 py-3 text-[15px] font-semibold text-zinc-900 transition-all hover:-translate-y-0.5 hover:border-zinc-300 hover:bg-zinc-50 dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-50 dark:hover:border-zinc-600 dark:hover:bg-zinc-900"
      >在线 Playground</a>
    </div>
  </div>
</section>
