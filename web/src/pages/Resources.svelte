<script>
  import { onMount } from "svelte";
  import { api } from "../lib/api.js";
  import { tagCls } from "../lib/labels.js";
  import PageHero from "../components/PageHero.svelte";
  import FilterBar from "../components/FilterBar.svelte";

  let items = $state([]);
  let filter = $state("all");
  const shown = $derived(filter === "all" ? items : items.filter((r) => r.cat === filter));
  onMount(() => api.resources().then((d) => (items = d)).catch(console.error));

  const options = [
    ["all", "全部"],
    ["docs", "官方文档"],
    ["tools", "工具链"],
    ["learn", "学习"],
    ["eco", "生态框架"],
    ["community", "社区"],
    ["trending", "热门项目"],
  ];
</script>

<PageHero
  crumb="资源导航"
  title="资源导航"
  desc="精选官方文档、工具链、学习资料、生态框架与社区入口，并每日同步 GitHub 热门 Rust 项目。"
/>

<section class="px-4 pb-20 sm:px-6">
  <div class="mx-auto max-w-6xl">
    <FilterBar {options} value={filter} onChange={(v) => (filter = v)} />
    <div class="grid gap-3.5 md:grid-cols-2">
      {#each shown as r (r.id)}
        <div
          class="rounded-2xl border border-zinc-200 bg-white p-5 transition-all hover:-translate-y-0.5 hover:border-zinc-300 dark:border-zinc-800 dark:bg-zinc-950 dark:hover:border-zinc-700"
        >
          <div class="text-[15.5px] font-bold tracking-tight">
            <a href={r.url} target="_blank" rel="noopener" class="transition-colors hover:text-orange-600 dark:hover:text-orange-400">{r.name}</a>
          </div>
          <p class="mt-1 text-[13.5px] leading-6 text-zinc-500 dark:text-zinc-400">{r.desc}</p>
          <span class="mt-3 inline-block rounded-full px-3 py-0.5 text-[11.5px] font-medium" class:list={tagCls[r.tag_color]}>
            {r.tag}
          </span>
        </div>
      {:else}
        <p class="col-span-full py-16 text-center text-sm text-zinc-500">加载中…</p>
      {/each}
    </div>
  </div>
</section>
