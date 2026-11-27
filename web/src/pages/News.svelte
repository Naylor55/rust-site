<script>
  import { onMount } from "svelte";
  import { api } from "../lib/api.js";
  import { newsBadge } from "../lib/labels.js";
  import PageHero from "../components/PageHero.svelte";
  import FilterBar from "../components/FilterBar.svelte";

  let items = $state([]);
  let filter = $state("all");
  const shown = $derived(filter === "all" ? items : items.filter((n) => n.cat === filter));
  onMount(() => api.news().then((d) => (items = d)).catch(console.error));

  const options = [
    ["all", "全部"],
    ["release", "版本发布"],
    ["eco", "生态"],
    ["security", "安全"],
    ["community", "社区"],
  ];
</script>

<PageHero
  crumb="新闻速递"
  title="新闻速递"
  desc="聚合版本发布、基金会动态、生态更新与安全公告，按分类快速浏览。点击任意条目查看完整内容。"
/>

<section class="px-4 pb-20 sm:px-6">
  <div class="mx-auto max-w-4xl">
    <p
      class="mb-6 rounded-xl border border-zinc-200 bg-zinc-50 px-4 py-3 text-[13px] text-zinc-500 dark:border-zinc-800 dark:bg-zinc-900/40 dark:text-zinc-400"
    >
      演示说明：以下条目由后端 API 提供，为编辑整理的示例数据；实时新闻请参考
      <a class="text-orange-600 hover:text-orange-500 dark:text-orange-400" href="https://blog.rust-lang.org" target="_blank" rel="noopener">Rust 官方博客</a>
      与
      <a class="text-orange-600 hover:text-orange-500 dark:text-orange-400" href="https://this-week-in-rust.org" target="_blank" rel="noopener">This Week in Rust</a>。
    </p>
    <FilterBar {options} value={filter} onChange={(v) => (filter = v)} />
    <div class="flex flex-col gap-3.5">
      {#each shown as n (n.id)}
        <a
          href="#/news/{n.id}"
          class="flex flex-col gap-4 rounded-2xl border border-zinc-200 bg-white p-5 transition-all hover:translate-x-1 hover:border-zinc-300 sm:flex-row sm:items-start dark:border-zinc-800 dark:bg-zinc-950 dark:hover:border-zinc-700"
        >
          <div
            class="flex w-full shrink-0 items-center justify-center gap-2 rounded-xl border border-zinc-200 bg-zinc-50 px-2 py-1.5 sm:w-[78px] sm:flex-col sm:gap-0.5 dark:border-zinc-800 dark:bg-zinc-900"
          >
            <b class="text-[15px] font-bold text-orange-600 dark:text-orange-400">{n.day}</b>
            <span class="text-[11.5px] text-zinc-500 dark:text-zinc-400">{n.year}</span>
          </div>
          <div>
            <h3 class="flex flex-wrap items-center gap-2.5 text-[16.5px] font-bold tracking-tight">
              {n.title}
              <span class="rounded-full px-3 py-0.5 text-[11.5px] font-semibold" class:list={newsBadge[n.cat].cls}>
                {newsBadge[n.cat].label}
              </span>
            </h3>
            <p class="mt-1.5 text-sm leading-6 text-zinc-500 dark:text-zinc-400">{n.summary}</p>
          </div>
        </a>
      {:else}
        <p class="py-16 text-center text-sm text-zinc-500">加载中…</p>
      {/each}
    </div>
  </div>
</section>
