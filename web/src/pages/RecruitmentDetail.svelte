<script>
  import { api } from "../lib/api.js";
  import { jobModeLabel, jobModeBadge } from "../lib/labels.js";
  import Content from "../components/Content.svelte";

  let { id } = $props();
  let item = $state(null);
  let err = $state(null);

  // 来源渠道标注（按数据特征判断）
  let source = $derived(
    item && item.salary && item.salary !== "面议" ? "智联招聘" : "Rust 语言中文社区"
  );

  $effect(() => {
    if (id) load();
  });
  async function load() {
    item = null;
    err = null;
    try {
      item = await api.recruitmentById(id);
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
        <a href="#/recruitment" class="mt-4 inline-block text-sm font-semibold text-orange-600 hover:text-orange-500 dark:text-orange-400">← 返回招聘列表</a>
      </div>
    {:else if item}
      <a href="#/recruitment" class="inline-block text-sm font-medium text-orange-600 hover:text-orange-500 dark:text-orange-400">← 返回招聘列表</a>
      <h1 class="mt-5 text-[clamp(24px,4vw,32px)] font-extrabold leading-[1.3] tracking-tight">{item.title}</h1>

      <!-- 结构化信息 -->
      <div class="mt-4 grid grid-cols-2 gap-3 sm:grid-cols-2">
        <div class="rounded-xl border border-zinc-200 bg-zinc-50 p-3.5 dark:border-zinc-800 dark:bg-zinc-900/40">
          <p class="text-[11px] uppercase tracking-wide text-zinc-400 dark:text-zinc-500">公司</p>
          <p class="mt-1 text-sm font-semibold">{item.company}</p>
        </div>
        <div class="rounded-xl border border-zinc-200 bg-zinc-50 p-3.5 dark:border-zinc-800 dark:bg-zinc-900/40">
          <p class="text-[11px] uppercase tracking-wide text-zinc-400 dark:text-zinc-500">工作地点</p>
          <p class="mt-1 text-sm font-semibold">{item.location}</p>
        </div>
        <div class="rounded-xl border border-zinc-200 bg-zinc-50 p-3.5 dark:border-zinc-800 dark:bg-zinc-900/40">
          <p class="text-[11px] uppercase tracking-wide text-zinc-400 dark:text-zinc-500">薪资</p>
          <p class="mt-1 text-sm font-semibold text-orange-600 dark:text-orange-400">{item.salary}</p>
        </div>
        <div class="rounded-xl border border-zinc-200 bg-zinc-50 p-3.5 dark:border-zinc-800 dark:bg-zinc-900/40">
          <p class="text-[11px] uppercase tracking-wide text-zinc-400 dark:text-zinc-500">工作模式</p>
          <p class="mt-1 inline-block rounded-full px-2.5 py-0.5 text-[12px] font-semibold" class:list={jobModeBadge(item.mode)}>
            {jobModeLabel(item.mode)}
          </p>
        </div>
      </div>

      <!-- 标签 -->
      {#if item.tags.length}
        <div class="mt-4 flex flex-wrap gap-1.5">
          {#each item.tags as t}
            <span class="rounded-full bg-zinc-100 px-2.5 py-0.5 text-[11px] text-zinc-500 dark:bg-zinc-800 dark:text-zinc-400">{t}</span>
          {/each}
        </div>
      {/if}

      <!-- 来源渠道 -->
      <div class="mt-4 flex items-center gap-2 text-[12px] text-zinc-400 dark:text-zinc-500">
        <span class="inline-block h-1.5 w-1.5 rounded-full bg-orange-500"></span>
        数据来源：{source}
      </div>

      <!-- 正文 -->
      <div class="mt-6">
        <Content content={item.content} />
      </div>

      <!-- 跳转原文 -->
      <div class="mt-8 rounded-2xl border border-zinc-200 bg-white p-5 text-center dark:border-zinc-800 dark:bg-zinc-950">
        <a
          href={item.source_url}
          target="_blank"
          rel="noopener noreferrer"
          class="inline-flex items-center gap-1.5 text-sm font-semibold text-orange-600 hover:text-orange-500 dark:text-orange-400"
        >
          前往社区帖/原文投递<span aria-hidden="true">↗</span>
        </a>
        <p class="mt-1.5 text-xs text-zinc-500 dark:text-zinc-400">将在新标签页打开招聘方页面</p>
      </div>
    {:else}
      <p class="py-20 text-center text-sm text-zinc-500">加载中…</p>
    {/if}
  </div>
</section>
