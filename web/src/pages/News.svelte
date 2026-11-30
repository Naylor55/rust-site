<script>
  import { onMount } from "svelte";
  import { api } from "../lib/api.js";
  import { newsBadge } from "../lib/labels.js";
  import PageHero from "../components/PageHero.svelte";
  import FilterBar from "../components/FilterBar.svelte";

  let items = $state([]); // 最新新闻
  let historyDays = $state([]); // [{date, news_count, trending_count}]
  let snapshots = $state({}); // date -> 单日快照（按需加载缓存）
  let view = $state("latest"); // "latest" | "2026-11-30"
  let filter = $state("all");

  const isHistory = $derived(view !== "latest");
  const day = $derived(isHistory ? snapshots[view] : null);

  // 筛选同时作用于最新数据与历史快照
  const shown = $derived.by(() => {
    const list = view === "latest" ? items : (day?.news ?? []);
    return filter === "all" ? list : list.filter((n) => n.cat === filter);
  });

  // 切到某个历史日期时按需拉取，已缓存的不重复请求
  $effect(() => {
    if (view !== "latest" && !snapshots[view]) {
      api
        .historyByDate(view)
        .then((d) => (snapshots[view] = d))
        .catch(console.error);
    }
  });

  onMount(() => {
    api.news().then((d) => (items = d)).catch(console.error);
    api.history().then((d) => (historyDays = d)).catch(console.error);
  });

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
    <!-- 历史数据切换 -->
    {#if historyDays.length}
      <div
        class="mb-4 flex flex-wrap items-center gap-3 rounded-xl border border-zinc-200 bg-white px-4 py-3 dark:border-zinc-800 dark:bg-zinc-950"
      >
        <span class="text-[13px] font-semibold text-zinc-600 dark:text-zinc-300">历史数据</span>
        <select
          bind:value={view}
          class="rounded-lg border border-zinc-200 bg-zinc-50 px-3 py-1.5 text-[13px] text-zinc-700 outline-none focus:border-orange-400 dark:border-zinc-700 dark:bg-zinc-900 dark:text-zinc-300"
        >
          <option value="latest">最新数据</option>
          {#each historyDays as h (h.date)}
            <option value={h.date}>{h.date}（新闻 {h.news_count} 条）</option>
          {/each}
        </select>
        <span class="text-[12px] text-zinc-400 dark:text-zinc-500">每日采集时自动存档，永久保留</span>
      </div>
    {/if}

    {#if isHistory}
      <div
        class="mb-6 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-orange-300/60 bg-orange-500/10 px-4 py-3 dark:border-orange-500/30"
      >
        <span class="text-[13px] font-medium text-orange-700 dark:text-orange-300">
          正在查看 {view} 的历史快照，条目直接跳转原文
        </span>
        <button
          class="rounded-lg bg-orange-600 px-3 py-1.5 text-[12.5px] font-semibold text-white transition-colors hover:bg-orange-500"
          onclick={() => (view = "latest")}
        >
          返回最新
        </button>
      </div>
    {:else}
      <p
        class="mb-6 rounded-xl border border-zinc-200 bg-zinc-50 px-4 py-3 text-[13px] text-zinc-500 dark:border-zinc-800 dark:bg-zinc-900/40 dark:text-zinc-400"
      >
        以下条目由每日自动采集生成；往期内容可在上方「历史数据」中查看。
      </p>
    {/if}

    <FilterBar {options} value={filter} onChange={(v) => (filter = v)} />

    {#if isHistory && !day}
      <p class="py-16 text-center text-sm text-zinc-500">加载快照中…</p>
    {:else}
      <div class="flex flex-col gap-3.5">
        {#each shown as n (n.id)}
          {#if isHistory}
            <!-- 历史卡片：直接外链原文，不走路由（避免与最新数据 id 冲突） -->
            <div
              class="flex flex-col gap-4 rounded-2xl border border-zinc-200 bg-white p-5 sm:flex-row sm:items-start dark:border-zinc-800 dark:bg-zinc-950"
            >
              <div
                class="flex w-full shrink-0 items-center justify-center gap-2 rounded-xl border border-zinc-200 bg-zinc-50 px-2 py-1.5 sm:w-[78px] sm:flex-col sm:gap-0.5 dark:border-zinc-800 dark:bg-zinc-900"
              >
                <b class="text-[15px] font-bold text-zinc-500 dark:text-zinc-400">{n.day}</b>
                <span class="text-[11.5px] text-zinc-500 dark:text-zinc-400">{n.year}</span>
              </div>
              <div>
                <h3 class="flex flex-wrap items-center gap-2.5 text-[16.5px] font-bold tracking-tight">
                  {n.title}
                  {#if newsBadge[n.cat]}
                    <span class="rounded-full px-3 py-0.5 text-[11.5px] font-semibold" class:list={newsBadge[n.cat].cls}>
                      {newsBadge[n.cat].label}
                    </span>
                  {/if}
                </h3>
                <p class="mt-1.5 text-sm leading-6 text-zinc-500 dark:text-zinc-400">{n.summary}</p>
                <a
                  href={n.source_url}
                  target="_blank"
                  rel="noopener noreferrer"
                  class="mt-2 inline-flex items-center gap-1 text-[12.5px] font-semibold text-orange-600 hover:text-orange-500 dark:text-orange-400"
                >阅读原文<span aria-hidden="true">↗</span></a>
              </div>
            </div>
          {:else}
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
                  {#if newsBadge[n.cat]}
                    <span class="rounded-full px-3 py-0.5 text-[11.5px] font-semibold" class:list={newsBadge[n.cat].cls}>
                      {newsBadge[n.cat].label}
                    </span>
                  {/if}
                </h3>
                <p class="mt-1.5 text-sm leading-6 text-zinc-500 dark:text-zinc-400">{n.summary}</p>
              </div>
            </a>
          {/if}
        {:else}
          <p class="py-16 text-center text-sm text-zinc-500">加载中…</p>
        {/each}
      </div>
    {/if}
  </div>
</section>
