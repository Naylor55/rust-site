<script>
  import { route } from "../lib/router.js";
  import { theme, toggleTheme } from "../lib/theme.js";
  import Brand from "./Brand.svelte";
  import Icon from "./Icon.svelte";

  let open = $state(false);
  const links = [
    ["", "首页"],
    ["resources", "资源导航"],
    ["news", "新闻"],
    ["blog", "博客"],
    ["events", "活动"],
    ["recruitment", "招聘"],
  ];
  const active = $derived($route.parts[0] || "");
  function close() {
    open = false;
  }
</script>

<header
  class="sticky top-0 z-50 border-b border-zinc-200 bg-white/80 backdrop-blur-md dark:border-zinc-800 dark:bg-zinc-950/80"
>
  <div class="mx-auto flex h-16 max-w-6xl items-center justify-between gap-4 px-4 sm:px-6">
    <Brand />
    <nav class="hidden items-center gap-1 md:flex">
      {#each links as [href, label]}
        <a
          href="#/{href}"
          onclick={close}
          class="rounded-lg px-3.5 py-2 text-sm transition-colors"
          class:list={[
            active === href
              ? "bg-zinc-100 font-semibold text-zinc-900 dark:bg-zinc-800 dark:text-zinc-50"
              : "font-medium text-zinc-500 hover:bg-zinc-100 hover:text-zinc-900 dark:text-zinc-400 dark:hover:bg-zinc-800 dark:hover:text-zinc-50",
          ]}
        >{label}</a>
      {/each}
    </nav>
    <div class="flex items-center gap-2">
      <button
        onclick={toggleTheme}
        aria-label="切换深色/浅色主题"
        class="grid h-9 w-9 cursor-pointer place-items-center rounded-lg border border-zinc-200 text-zinc-500 transition-colors hover:bg-zinc-100 hover:text-zinc-900 dark:border-zinc-700 dark:text-zinc-400 dark:hover:bg-zinc-800 dark:hover:text-zinc-50"
      >
        {#if $theme === "dark"}
          <Icon name="sun" className="h-[18px] w-[18px]" />
        {:else}
          <Icon name="moon" className="h-[18px] w-[18px]" />
        {/if}
      </button>
      <button
        class="grid h-9 w-9 cursor-pointer place-items-center rounded-lg text-zinc-500 hover:bg-zinc-100 dark:text-zinc-400 dark:hover:bg-zinc-800 md:hidden"
        onclick={() => (open = !open)}
        aria-label="打开菜单"
      >
        <Icon name="menu" className="h-5 w-5" />
      </button>
    </div>
  </div>

  {#if open}
    <nav class="border-t border-zinc-200 bg-white px-4 py-3 dark:border-zinc-800 dark:bg-zinc-950 md:hidden">
      {#each links as [href, label]}
        <a
          href="#/{href}"
          onclick={close}
          class="block rounded-lg px-3.5 py-2.5 text-[15px]"
          class:list={[
            active === href
              ? "bg-zinc-100 font-semibold text-zinc-900 dark:bg-zinc-800 dark:text-zinc-50"
              : "font-medium text-zinc-500 dark:text-zinc-400",
          ]}
        >{label}</a>
      {/each}
    </nav>
  {/if}
</header>
