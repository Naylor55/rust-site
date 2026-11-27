<script>
  import Brand from "./Brand.svelte";
  const year = new Date().getFullYear();
  const innerLinks = [
    ["#/resources", "资源导航"],
    ["#/news", "新闻速递"],
    ["#/blog", "博客精选"],
    ["#/events", "活动日历"],
  ];
  const outerLinks = [
    ["https://doc.rust-lang.org/", "官方文档"],
    ["https://blog.rust-lang.org", "官方博客"],
    ["https://crates.io", "crates.io"],
    ["https://this-week-in-rust.org", "This Week in Rust"],
  ];
  const linkCls = "text-sm text-zinc-500 transition-colors hover:text-zinc-900 dark:text-zinc-400 dark:hover:text-zinc-50";
  const headCls = "mb-3.5 text-xs font-bold uppercase tracking-wider text-zinc-400 dark:text-zinc-500";
</script>

<footer class="mt-20 border-t border-zinc-200 bg-zinc-50 dark:border-zinc-800 dark:bg-zinc-900/40">
  <div class="mx-auto max-w-6xl px-4 py-12 sm:px-6">
    <div class="grid gap-10 sm:grid-cols-2 lg:grid-cols-[1.6fr_1fr_1fr_1.5fr]">
      <div>
        <Brand />
        <p class="mt-3 max-w-xs text-sm leading-6 text-zinc-500 dark:text-zinc-400">
          聚合 Rust 语言的文档、学习、生态、新闻与活动的中文社区资源站。
        </p>
      </div>
      <div>
        <h4 class={headCls}>站内导航</h4>
        <ul class="space-y-2.5">
          {#each innerLinks as [href, label]}
            <li><a class={linkCls} href={href}>{label}</a></li>
          {/each}
        </ul>
      </div>
      <div>
        <h4 class={headCls}>外部链接</h4>
        <ul class="space-y-2.5">
          {#each outerLinks as [href, label]}
            <li><a class={linkCls} href={href} target="_blank" rel="noopener">{label}</a></li>
          {/each}
        </ul>
      </div>
      <div>
        <h4 class={headCls}>我的公众号</h4>
        <div class="flex items-center gap-3 rounded-xl border border-zinc-200 bg-white p-3 dark:border-zinc-800 dark:bg-zinc-950">
          <img
            src="/img/qrcode-technologyramble.jpg"
            alt="TechnologyRamble 公众号二维码"
            class="h-[86px] w-[86px] shrink-0 rounded-lg bg-white object-cover"
          />
          <div>
            <b class="block text-sm font-bold">TechnologyRamble</b>
            <span class="block text-xs leading-6 text-zinc-500 dark:text-zinc-400">
              微信扫码关注<br />获取 Rust 技术内容
            </span>
          </div>
        </div>
      </div>
    </div>
    <div
      class="mt-10 flex flex-wrap items-center justify-between gap-2 border-t border-zinc-200 pt-5 text-xs text-zinc-500 dark:border-zinc-800 dark:text-zinc-400"
    >
      <span>© {year} RustHub · 社区演示站点，内容仅供学习交流</span>
      <span>
        后端 <code class="font-mono text-orange-600 dark:text-orange-400">axum</code> ·
        前端 <code class="font-mono text-orange-600 dark:text-orange-400">Svelte + Tailwind</code>
      </span>
    </div>
  </div>
</footer>
