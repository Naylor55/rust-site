<script>
  import { onMount } from "svelte";
  import { api } from "../lib/api.js";
  import { modeLabel, statusBadge, modeBadge } from "../lib/labels.js";
  import PageHero from "../components/PageHero.svelte";
  import FilterBar from "../components/FilterBar.svelte";

  let items = $state([]);
  let filter = $state("all");
  const shown = $derived(filter === "all" ? items : items.filter((e) => e.mode === filter));
  onMount(() => api.events().then((d) => (items = d)).catch(console.error));

  const options = [
    ["all", "全部"],
    ["online", "线上"],
    ["offline", "线下"],
  ];
</script>

<PageHero
  crumb="活动日历"
  title="活动日历"
  desc="国际会议、城市 Meetup 与线上工作坊——和开发者们一起交流 Rust。点击任意活动查看详情。"
/>

<section class="px-4 pb-20 sm:px-6">
  <div class="mx-auto max-w-4xl">
    <p
      class="mb-6 rounded-xl border border-zinc-200 bg-zinc-50 px-4 py-3 text-[13px] text-zinc-500 dark:border-zinc-800 dark:bg-zinc-900/40 dark:text-zinc-400"
    >
      演示说明：以下活动由后端 API 提供，为示例数据；实际日程请以各活动官方页面为准。
    </p>
    <FilterBar {options} value={filter} onChange={(v) => (filter = v)} />
    <div class="flex flex-col gap-3.5">
      {#each shown as e (e.id)}
        <a
          href="#/events/{e.id}"
          class="flex flex-col gap-4 rounded-2xl border border-zinc-200 bg-white p-5 transition-all hover:-translate-y-0.5 hover:border-zinc-300 sm:flex-row sm:items-center dark:border-zinc-800 dark:bg-zinc-950 dark:hover:border-zinc-700"
        >
          <div
            class="shrink-0 rounded-xl bg-orange-500/10 px-2 py-2.5 text-center sm:w-[86px]"
          >
            <b class="block text-[17px] font-bold text-orange-600 dark:text-orange-400">{e.day}</b>
            <span class="text-xs text-zinc-500 dark:text-zinc-400">{e.year}</span>
          </div>
          <div class="flex-1">
            <h3 class="flex flex-wrap items-center gap-2.5 text-[16.5px] font-bold tracking-tight">
              {e.title}
              <span class="rounded-full px-3 py-0.5 text-[11.5px] font-semibold" class:list={modeBadge(e)}>
                {modeLabel(e)}
              </span>
              <span class="rounded-full px-3 py-0.5 text-[11.5px] font-semibold" class:list={statusBadge[e.status].cls}>
                {statusBadge[e.status].label}
              </span>
            </h3>
            <p class="mt-1 text-sm leading-6 text-zinc-500 dark:text-zinc-400">{e.summary}</p>
          </div>
        </a>
      {:else}
        <p class="py-16 text-center text-sm text-zinc-500">加载中…</p>
      {/each}
    </div>
  </div>
</section>
