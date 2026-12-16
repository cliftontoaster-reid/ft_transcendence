<script lang="ts">
  import * as m from '$lib/paraglide/messages.js';

  // --- Props passed by the parent page ---
  // In Svelte 5, use $props() to declare incoming values.
  let { 
    src = "", 
    poster = "", 
    title = "" 
  } = $props();

  // --- Internal state ---
  // $state() makes these variables reactive.
  let videoRef = $state<HTMLVideoElement | null>(null);
  let isPlaying = $state(false);
  let playbackError = $state('');

  // --- Functions ---
  async function togglePlay() {
    if (!videoRef) return;

    if (!videoRef.paused) {
      videoRef.pause();
      return;
    }

    playbackError = '';
    try {
      await videoRef.play();
    } catch (error) {
      console.error('Video playback failed', error);
      playbackError = m.watchroom_video_error();
    }
  }

  function handleVideoError() {
    playbackError = m.watchroom_video_error();
  }
</script>

<!-- --- HTML structure --- -->
<div class="player-container">
  <!-- Standard HTML5 video element -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<video 
  bind:this={videoRef}
    {src} 
    {poster}
    onclick={togglePlay}
    onplay={() => (isPlaying = true)}
    onpause={() => (isPlaying = false)}
    onerror={handleVideoError}
  >
    <track kind="captions" />
  </video>

  <!-- Overlay controls -->
  <div class="overlay">
    {#if title}
      <h3 class="video-title">{title}</h3>
    {/if}

    <!-- Central Play/Pause button -->
    <button type="button" class="play-btn" onclick={togglePlay}>
      {isPlaying ? '❚❚' : '▶'}
    </button>
    {#if playbackError}
      <p class="playback-error" role="alert">{playbackError}</p>
    {/if}
  </div>
</div>

<!-- --- Styles --- -->
<style>
  /* The container fills 100% of its parent. */
  .player-container {
    position: relative;
    width: 100%;
    height: 100%;
    min-height: 200px;
    background-color: #000;
    border-radius: 8px;
    overflow: hidden; /* Prevent elements from extending beyond the rounded corners. */
    display: flex;
    align-items: center;
    justify-content: center;
  }

  /* The video fills the available space. */
  video {
    width: 100%;
    height: 100%;
    object-fit: contain; /* Preserve the video's aspect ratio. */
    cursor: pointer;
  }

  /* Position the overlay above the video. */
  .overlay {
    position: absolute;
    inset: 0; /* Equivalent to setting top, right, bottom, and left to 0. */
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    align-items: center;
    padding: 16px;
    box-sizing: border-box;
    background: linear-gradient(to bottom, rgba(0,0,0,0.6), transparent 40%, rgba(0,0,0,0.6));
    pointer-events: none; /* Let clicks pass through the overlay to the video. */
  }

  /* Re-enable clicks on interactive buttons. */
  .overlay button {
    pointer-events: auto;
  }

  .video-title {
    color: white;
    margin: 0;
    font-family: sans-serif;
    font-size: 1rem;
    align-self: flex-start;
  }

  .playback-error {
    margin: 0;
    padding: 0.6rem 0.8rem;
    border-radius: 6px;
    background: rgb(0 0 0 / 75%);
    color: #fff;
    font-size: 0.85rem;
    text-align: center;
  }

  .play-btn {
    background: rgba(229, 9, 20, 0.9);
    border: none;
    color: white;
    width: 50px;
    height: 50px;
    border-radius: 50%;
    font-size: 1.2rem;
    cursor: pointer;
    transition: transform 0.2s ease;
  }

  .play-btn:hover {
    transform: scale(1.1);
  }
</style>