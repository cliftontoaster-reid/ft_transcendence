<script lang="ts">
  import { resolve } from '$app/paths';
  import * as m from '$lib/paraglide/messages.js';

  let {
    slug,
    color,
    title
  }: {
    slug: string;
    color: string;
    title: string;
  } = $props();

  // All cards navigate to their detail page normally
  const colorUrl = $derived(resolve(`/colors/${slug}`));

  let startTime = 0;
  let startX = 0;
  let startY = 0;

  function handlePointerDown(event: PointerEvent) {
    startTime = Date.now();
    startX = event.clientX;
    startY = event.clientY;
  }

  function handleClick(event: MouseEvent) {
    const moveX = Math.abs(event.clientX - startX);
    const moveY = Math.abs(event.clientY - startY);
    const elapsedTime = Date.now() - startTime;

    // Merged single check: if it moved far AND took longer than a quick tap
    if ((moveX > 1 || moveY > 1) && elapsedTime > 100) {
      event.preventDefault();
      event.stopPropagation();
    }
  }

  function handlePointerMove() {
    // Intentionally empty - used for drag detection
  }

</script>

<a
  class="color-card"
  href={colorUrl}
  aria-label={m.colors_view_summary({ title })}
  draggable="false"
  onpointerdown={handlePointerDown}
  onclick={handleClick}
>
  <div
    class="color-content"
    style={`background-color: ${color}`}
  >
    <span>{title}</span>
  </div>
</a>

<style>
  .color-card {
    display: block;
    width: 100%;
    padding: 5px;
    box-sizing: border-box;
    color: inherit;
    text-decoration: none;
    -webkit-user-select: none;
    user-select: none;
    touch-action: pan-y; 
  }

  .color-content {
    width: 100%;
    aspect-ratio: 16 / 9;
    border-radius: 12px;
    color: white;

    display: flex;
    align-items: center;
    justify-content: center;

    box-sizing: border-box;
    transform: scale(1);
  }

  @media (hover: hover) {
    .color-card:hover .color-content {
      transition:
        transform 0.2s ease,
        box-shadow 0.2s ease,
        filter 0.2s ease;
      box-shadow:
        0 0 0 4px rgb(255 255 255 / 25%),
        0 12px 25px rgb(0 0 0 / 55%);
      filter: brightness(1.15);
    }

    .color-card:hover .color-content span {
      transition: transform 0.2s ease;
      transform: scale(1.08);
    }
  }
</style>