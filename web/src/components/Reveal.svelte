<script>
  import { onMount } from "svelte";
  let { children } = $props();
  let el;
  let visible = $state(false);
  onMount(() => {
    if (!("IntersectionObserver" in window)) {
      visible = true;
      return;
    }
    const io = new IntersectionObserver(
      ([e]) => {
        if (e.isIntersecting) {
          visible = true;
          io.disconnect();
        }
      },
      { threshold: 0.08 }
    );
    io.observe(el);
    return () => io.disconnect();
  });
</script>

<div
  bind:this={el}
  class="transition-all duration-500"
  class:list={[visible ? "translate-y-0 opacity-100" : "translate-y-4 opacity-0"]}
>
  {@render children()}
</div>
