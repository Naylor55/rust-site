<script>
  import { onMount } from "svelte";
  import { api } from "../lib/api.js";
  import { jobModeLabel, jobModeBadge } from "../lib/labels.js";
  import PageHero from "../components/PageHero.svelte";

  let items = $state([]);
  let loaded = $state(false);
  onMount(() =>
    api.recruitment().then((d) => {
      items = d;
      loaded = true;
    }).catch(console.error)
  );
</script>

<PageHero
  crumb="招聘"
  title="Rust 招聘"
  desc="汇聚 Rust 语言中文社区与智联招聘的真实 Rust 岗位，点击卡片查看职位<span class='whitespace-nowrap'>详情</span>与<span class='whitespace-nowrap'>投递</span>入口。"
/>

<section class="px-4 pb-20 sm:px-6">
  <div class="mx-auto max-w-4xl">
    <div class="flex flex-col gap-3.5">
      {#each items as j (j.id)}
        <a
          href="#/recruitment/{j.id}"
          class="flex flex-col gap-4 rounded-2xl border border-zinc-200 bg-white p-5 transition-all hover:-translate-y-0.5 hover:border-zinc-300 sm:flex-row sm:items-center dark:border-zinc-800 dark:bg-zinc-950 dark:hover:border-zinc-700"
        >
          <div class="flex-1">
            <h3 class="flex flex-wrap items-center gap-2.5 text-[16.5px] font-bold tracking-tight">
              {j.title}
              <span class="rounded-full px-3 py-0.5 text-[11.5px] font-semibold" class:list={jobModeBadge(j.mode)}>
                {jobModeLabel(j.mode)}
              </span>
            </h3>
            <p class="mt-1 text-sm text-zinc-500 dark:text-zinc-400">
              {j.company} · {j.location} · <span class="font-medium text-orange-600 dark:text-orange-400">{j.salary}</span>
            </p>
            <p class="mt-2 text-sm leading-6 text-zinc-500 dark:text-zinc-400">{j.summary}</p>
            <div class="mt-2.5 flex flex-wrap gap-1.5">
              {#each j.tags as t}
                <span class="rounded-full bg-zinc-100 px-2.5 py-0.5 text-[11px] text-zinc-500 dark:bg-zinc-800 dark:text-zinc-400">{t}</span>
              {/each}
            </div>
          </div>
          {#if j.posted}
            <span class="shrink-0 self-end text-xs text-zinc-400 dark:text-zinc-500 sm:self-center">发布于 {j.posted} →</span>
          {/if}
        </a>
      {:else}
        {#if loaded}
          <p class="py-16 text-center text-sm text-zinc-500">暂无岗位，数据由每日采集任务填充，请稍后再来。</p>
        {:else}
          <p class="py-16 text-center text-sm text-zinc-500">加载中…</p>
        {/if}
      {/each}
    </div>
  </div>
</section>
