<script>
  import { onMount } from "svelte";
  import { api } from "../lib/api.js";
  import PageHero from "../components/PageHero.svelte";

  let items = [];
  onMount(() => api.blog().then((d) => (items = d)).catch(console.error));
</script>

<PageHero
  crumb="博客精选"
  title="博客精选"
  desc="收录 CSDN 专栏《Rust》的全部 24 篇文章：从所有权到异步，从宏到工程实践。点进可看导读，也可直达原文。"
/>

<section class="px-4 pb-20 sm:px-6">
  <div class="mx-auto max-w-6xl">
    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      {#each items as p (p.id)}
        <a
          href="#/blog/{p.id}"
          class="group relative flex h-full flex-col overflow-hidden rounded-2xl border border-zinc-200 bg-white p-6 transition-all hover:-translate-y-1 hover:border-zinc-300 hover:shadow-lg dark:border-zinc-800 dark:bg-zinc-950 dark:hover:border-zinc-700"
        >
          <span
            class="absolute inset-x-0 top-0 h-[3px] bg-gradient-to-r from-orange-400 via-orange-500 to-amber-600 opacity-0 transition-opacity group-hover:opacity-100"
          ></span>
          <span class="w-fit rounded-full bg-orange-500/10 px-3 py-0.5 text-[11.5px] font-medium text-orange-600 dark:text-orange-400">
            {p.tag}
          </span>
          <h3 class="mb-2 mt-3.5 text-[17px] font-bold leading-7 tracking-tight">{p.title}</h3>
          <p class="flex-1 text-sm leading-6 text-zinc-500 dark:text-zinc-400">{p.excerpt}</p>
          <div class="mt-4 flex flex-wrap items-center gap-2.5 text-xs text-zinc-500 dark:text-zinc-400">
            <span>{p.date}</span>
            <span class="h-[3px] w-[3px] rounded-full bg-zinc-300 dark:bg-zinc-600"></span>
            <span>{p.read_time}</span>
            <span class="h-[3px] w-[3px] rounded-full bg-zinc-300 dark:bg-zinc-600"></span>
            <span>{p.author}</span>
          </div>
        </a>
      {:else}
        <p class="col-span-full py-16 text-center text-sm text-zinc-500">加载中…</p>
      {/each}
    </div>
  </div>
</section>
