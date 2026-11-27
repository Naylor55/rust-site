<script>
  import { api } from "../lib/api.js";
  import { modeLabel, statusBadge, modeBadge } from "../lib/labels.js";
  import Content from "../components/Content.svelte";

  let { id } = $props();
  let item = $state(null);
  let err = $state(null);

  $effect(() => {
    if (id) load();
  });
  async function load() {
    item = null;
    err = null;
    try {
      item = await api.eventById(id);
      document.title = item.title + " — RustHub";
    } catch (e) {
      err = e.message;
    }
  }
</script>

<section class="px-4 pb-20 pt-12 sm:px-6">
  <div class="mx-auto max-w-3xl">
    {#if err}
      <div class="rounded-2xl border border-zinc-200 bg-white p-10 text-center dark:border-zinc-800 dark:bg-zinc-950">
        <p class="text-sm text-zinc-500 dark:text-zinc-400">未找到该内容（{err}）</p>
        <a href="#/events" class="mt-4 inline-block text-sm font-semibold text-orange-600 hover:text-orange-500 dark:text-orange-400">← 返回活动列表</a>
      </div>
    {:else if item}
      <a href="#/events" class="inline-block text-sm font-medium text-orange-600 hover:text-orange-500 dark:text-orange-400">← 返回活动列表</a>
      <h1 class="mt-5 text-[clamp(24px,4vw,32px)] font-extrabold leading-[1.3] tracking-tight">{item.title}</h1>
      <div class="mb-6 mt-3.5 flex flex-wrap items-center gap-2.5 text-[13.5px] text-zinc-500 dark:text-zinc-400">
        <span>{item.date_full}</span>
        <span class="rounded-full px-3 py-0.5 text-[11.5px] font-semibold" class:list={modeBadge(item)}>
          {modeLabel(item)}
        </span>
        <span class="rounded-full px-3 py-0.5 text-[11.5px] font-semibold" class:list={statusBadge[item.status].cls}>
          {statusBadge[item.status].label}
        </span>
      </div>
      <Content content={item.content} />
      <div
        class="mt-6 rounded-2xl border border-zinc-200 bg-white p-5 text-center dark:border-zinc-800 dark:bg-zinc-950"
      >
        <a
          href={item.source_url}
          target="_blank"
          rel="noopener noreferrer"
          class="inline-flex items-center gap-1.5 text-sm font-semibold text-orange-600 hover:text-orange-500 dark:text-orange-400"
        >
          查看活动原文<span aria-hidden="true">↗</span>
        </a>
        <p class="mt-1.5 text-xs text-zinc-500 dark:text-zinc-400">将在新标签页打开原始来源</p>
      </div>
    {:else}
      <p class="py-20 text-center text-sm text-zinc-500">加载中…</p>
    {/if}
  </div>
</section>
