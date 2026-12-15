<script lang="ts">
  import Chat from '$lib/components/chat/Chat.svelte';
  import VideoPlayer from '$lib/components/videoPlayer/videoPlayer.svelte';
  import '$lib/components/chat/css/watch-room.scss';
  import type { PageData } from './$types';

  let { data }: { data: PageData } = $props();
  const film = $derived(data.film);

  let isContactsOpen = $state(true);
  let playerContainer: HTMLDivElement;
  let chatOverlay: HTMLDivElement;
  let isFullscreen = $state(false);
  let showOverlayChat = $state(false);

  // [FACETIME / SPEAKER STATE]
  // let isVoiceCallActive = $state(true);
  // let isSpeakerLocked = $state(false);
  // let activeSpeaker = $state<{ name: string } | null>(null);
  // const activeSpeakerInitial = $derived(
  //   activeSpeaker?.name?.trim().charAt(0).toUpperCase() || ''
  // );

  // Mouse coordinates and visibility states
  let mouseX = $state(0);
  let mouseY = $state(0);
  let chatMouseX = $state(0);
  let chatMouseY = $state(0);
  let isCursorVisible = $state(false);

  let mouseTimer: ReturnType<typeof setTimeout> | undefined;
  let cursorIdleTimer: ReturnType<typeof setTimeout> | undefined;

  function handleBack() {
    history.back();
  }

  function toggleFullscreen() {
    if (!document.fullscreenElement) {
      playerContainer.requestFullscreen().catch((err) => {
        console.error(`Fullscreen error: ${err.message}`);
      });
    } else {
      document.exitFullscreen();
    }
  }

  function handleFullscreenChange() {
    isFullscreen = !!document.fullscreenElement;
    if (isFullscreen) {
      isContactsOpen = false;
    } else {
      isContactsOpen = true;
      showOverlayChat = false;
      isCursorVisible = false;
    }
  }

  function handleMouseMove(event: MouseEvent) {
    if (!isFullscreen) return;

    if (playerContainer) {
      const rect = playerContainer.getBoundingClientRect();
      mouseX = event.clientX - rect.left;
      mouseY = event.clientY - rect.top;
    }

    if (chatOverlay) {
      const chatRect = chatOverlay.getBoundingClientRect();
      chatMouseX = event.clientX - chatRect.left;
      chatMouseY = event.clientY - chatRect.top;
    }

    showOverlayChat = true;
    clearTimeout(mouseTimer);
    mouseTimer = setTimeout(() => {
      showOverlayChat = false;
    }, 2500);

    isCursorVisible = true;
    clearTimeout(cursorIdleTimer);
    cursorIdleTimer = setTimeout(() => {
      isCursorVisible = false;
    }, 1200);
  }
</script>

<svelte:head>
  <title>{film.title} - Watch Room</title>
</svelte:head>

<svelte:document onfullscreenchange={handleFullscreenChange} />

<main class="watch-page">
  <div class="top-bar">
    <button class="back-btn" onclick={handleBack}>
      ← Retour au catalogue
    </button>
    <h1 class="room-title">Watch Room</h1>
  </div>

  <div class="watch-layout" class:contacts-hidden={!isContactsOpen}>
    <section class="video-section">
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div
        class="player-wrapper"
        bind:this={playerContainer}
        onmousemove={handleMouseMove}
      >
        <VideoPlayer
          src={film.src}
          poster={film.poster}
          title={film.title}
        />

        <!-- Standard fullscreen button (Normal mode) -->
        <button
          class="fullscreen-btn"
          class:visible={!isFullscreen}
          onclick={toggleFullscreen}
          title="Fullscreen"
          aria-label="Toggle fullscreen"
        >
          ⛶
        </button>

        {#if isFullscreen}
          <!-- Compact custom cursor with purple fill and idle fade-out -->
          <div
            class="dionysus-cursor"
            class:visible={isCursorVisible}
            style="left: {mouseX}px; top: {mouseY}px;"
          ></div>

          <!-- [FACETIME / PINNED FULLSCREEN SPEAKER]
          {#if isVoiceCallActive && isSpeakerLocked}
            <div
              class="speaker-rect locked fullscreen-pinned"
              class:contacts-hidden={!isContactsOpen}
              class:chat-open={showOverlayChat}
            >
              {#if activeSpeaker}
                <span class="speaker-avatar">{activeSpeakerInitial}</span>
                <span class="speaker-name">{activeSpeaker.name}</span>
              {:else}
                <span class="speaker-name">Voice Standby</span>
              {/if}
            </div>
          {/if}
          -->

          <!-- Fullscreen chat overlay with spotlight effect -->
          <div
            class="fullscreen-chat-overlay"
            class:visible={showOverlayChat}
            class:contacts-hidden={!isContactsOpen}
            bind:this={chatOverlay}
            style="--mouse-x: {chatMouseX}px; --mouse-y: {chatMouseY}px;"
          >
            <div class="chat-wrapper-inner">
              <!-- [FACETIME / OVERLAY SPEAKER]
              {#if isVoiceCallActive && !isSpeakerLocked}
                <div class="speaker-rect">
                  {#if activeSpeaker}
                    <span class="speaker-avatar">{activeSpeakerInitial}</span>
                    <span class="speaker-name">{activeSpeaker.name}</span>
                  {:else}
                    <span class="speaker-name">Voice Standby</span>
                  {/if}
                </div>
              {/if}
              -->
              <Chat variant="watch-room" />
              <!-- [FACETIME / OVERLAY LOCK BUTTON]
              {#if isVoiceCallActive}
                <button
                  class="speaker-lock-btn"
                  class:locked={isSpeakerLocked}
                  onclick={() => (isSpeakerLocked = !isSpeakerLocked)}
                  title={isSpeakerLocked ? "Unlock camera" : "Lock camera"}
                  aria-label={isSpeakerLocked ? "Unlock camera" : "Lock camera"}
                  aria-pressed={isSpeakerLocked}
                >
                  {isSpeakerLocked ? '🔒\uFE0E' : '🔓\uFE0E'}
                </button>
              {/if}
              -->
              <button
                class="contacts-toggle-tab"
                onclick={() => (isContactsOpen = !isContactsOpen)}
                title={isContactsOpen ? "Hide contacts" : "Show contacts"}
                aria-label="Toggle contacts"
              >
                {isContactsOpen ? '›' : '‹'}
              </button>
              <button
                class="fullscreen-toggle-btn"
                onclick={toggleFullscreen}
                title="Exit fullscreen"
                aria-label="Exit fullscreen"
              >
                ⛶
              </button>
            </div>
          </div>
        {/if}
      </div>

      <div class="film-info">
        <h2>{film.title}</h2>
      </div>
    </section>

    <!-- Normal sidebar chat -->
    <aside class="chat-sidebar" aria-label="Watch room chat">
      <div class="chat-wrapper-inner">
        <!-- [FACETIME / SIDEBAR SPEAKER]
        {#if isVoiceCallActive}
          <div class="speaker-rect" class:locked={isSpeakerLocked}>
            {#if activeSpeaker}
              <span class="speaker-avatar">{activeSpeakerInitial}</span>
              <span class="speaker-name">{activeSpeaker.name}</span>
            {:else}
              <span class="speaker-name">Voice Standby</span>
            {/if}
          </div>
        {/if}
        -->
        <Chat variant="watch-room" />
        <!-- [FACETIME / SIDEBAR LOCK BUTTON]
        {#if isVoiceCallActive}
          <button
            class="speaker-lock-btn"
            class:locked={isSpeakerLocked}
            onclick={() => (isSpeakerLocked = !isSpeakerLocked)}
            title={isSpeakerLocked ? "Unlock camera" : "Lock camera"}
            aria-label={isSpeakerLocked ? "Unlock camera" : "Lock camera"}
            aria-pressed={isSpeakerLocked}
          >
            {isSpeakerLocked ? '🔒\uFE0E' : '🔓\uFE0E'}
          </button>
        {/if}
        -->
        <button
          class="contacts-toggle-tab"
          onclick={() => (isContactsOpen = !isContactsOpen)}
          title={isContactsOpen ? "Hide contacts" : "Show contacts"}
          aria-label="Toggle contacts"
        >
          {isContactsOpen ? '›' : '‹'}
        </button>
      </div>
    </aside>
  </div>
</main>