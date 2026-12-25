<script>
  let { crumb, title, desc } = $props();
</script>

<section class="px-4 pb-10 pt-16 sm:px-6 sm:pt-20">
  <div class="mx-auto max-w-6xl">
    <p class="mb-4 text-[13px] text-zinc-400 dark:text-zinc-500">
      <a href="#/" class="transition-colors hover:text-orange-600 dark:hover:text-orange-400">首页</a>
      <span class="mx-1.5">/</span>{crumb}
    </p>
    <h1 class="text-3xl font-extrabold tracking-tight sm:text-4xl">{title}</h1>
    <p class="mt-3 max-w-xl break-keep text-zinc-500 dark:text-zinc-400">{@html desc}</p>
  </div>
</section>
