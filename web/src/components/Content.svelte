<script>
  let { content } = $props();
</script>

<div
  class="rounded-2xl border border-zinc-200 bg-white p-6 sm:p-8 dark:border-zinc-800 dark:bg-zinc-950 [&_b]:text-zinc-900 dark:[&_b]:text-zinc-50 [&_code]:font-mono [&_code]:text-[13.5px] [&_h4]:mb-2.5 [&_h4]:mt-6 [&_h4]:text-base [&_h4]:font-bold [&_h4:first-child]:mt-0 [&_p]:mb-4 [&_p]:text-[15.5px] [&_p]:leading-7 [&_p]:text-zinc-600 dark:[&_p]:text-zinc-300 [&_pre]:mb-4 [&_pre]:overflow-x-auto [&_pre]:rounded-xl [&_pre]:border [&_pre]:border-zinc-200 [&_pre]:bg-zinc-100 [&_pre]:p-4 dark:[&_pre]:border-zinc-800 dark:[&_pre]:bg-zinc-900"
>
  {@html content}
</div>
