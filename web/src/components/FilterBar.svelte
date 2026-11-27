<script>
  let { options, value, onChange } = $props();
</script>

<div
  class="mb-7 flex justify-center gap-2 overflow-x-auto px-4 pb-1 [scrollbar-width:none] sm:px-0 [&::-webkit-scrollbar]:hidden"
>
  {#each options as [val, label]}
    <button
      class="shrink-0 cursor-pointer rounded-full border px-4 py-1.5 text-[13.5px] transition-colors"
      class:list={[
        value === val
          ? "border-zinc-900 bg-zinc-900 font-semibold text-white dark:border-zinc-50 dark:bg-zinc-50 dark:text-zinc-900"
          : "border-zinc-200 bg-white text-zinc-500 hover:border-zinc-300 hover:bg-zinc-50 hover:text-zinc-900 dark:border-zinc-700 dark:bg-zinc-950 dark:text-zinc-400 dark:hover:border-zinc-600 dark:hover:bg-zinc-900",
      ]}
      onclick={() => onChange(val)}
    >{label}</button>
  {/each}
</div>
