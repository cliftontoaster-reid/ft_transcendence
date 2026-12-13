<script lang="ts">
  import { replaceState } from '$app/navigation';
  import { onMount } from 'svelte';
  import { isUuid } from '$lib/uuid';
  import type { PageData } from './$types';
  import Chat from '$lib/components/chat/Chat.svelte';
  import VideoPlayer from '$lib/components/videoPlayer/videoPlayer.svelte';
  import * as m from '$lib/paraglide/messages.js';
  import '$lib/components/chat/css/watch-room.scss';


  let { data }: { data: PageData } = $props();

  let roomId = $state<string | null>(null);
  let roomInviteUrl = $state('');
  const groupChannelId = $derived(
    roomId ? `watch:${roomId.replaceAll('-', '').toLowerCase()}` : null
  );
  let isContactsOpen = $state(true);
  let playerContainer: HTMLDivElement;
  let chatOverlay: HTMLDivElement;
  let isFullscreen = $state(false);
  let fullscreenError = $state('');
  let showOverlayChat = $state(false);

  // Active speaker state (set to { name: currentSpeakerName } when someone speaks, or null when silent)
  let isVoiceCallActive = $state(true);
  let isSpeakerLocked = $state(false);
  let activeSpeaker = $state<{ name: string } | null>(null);
  const activeSpeakerInitial = $derived(
    activeSpeaker?.name?.trim().charAt(0).toUpperCase() || ''
  );

  // Mouse coordinates and visibility states
  let mouseX = $state(0);
  let mouseY = $state(0);
  let chatMouseX = $state(0);
  let chatMouseY = $state(0);
  let isCursorVisible = $state(false);

  let mouseTimer: ReturnType<typeof setTimeout> | undefined;
  let cursorIdleTimer: ReturnType<typeof setTimeout> | undefined;

  onMount(() => {
    const url = new URL(window.location.href);
    const requestedRoomId = url.searchParams.get('room');
    const selectedRoomId =
      requestedRoomId && isUuid(requestedRoomId)
        ? requestedRoomId.toLowerCase()
        : crypto.randomUUID();

    if (requestedRoomId !== selectedRoomId) {
      url.searchParams.set('room', selectedRoomId);
      replaceState(`${url.pathname}${url.search}${url.hash}`, {});
    }

    roomId = selectedRoomId;
    roomInviteUrl = url.toString();
  });

  async function toggleFullscreen() {
    fullscreenError = '';
    try {
      if (!document.fullscreenElement) {
        await playerContainer.requestFullscreen();
      } else {
        await document.exitFullscreen();
      }
    } catch (error) {
      console.error('Fullscreen action failed', error);
      fullscreenError = m.watchroom_fullscreen_error();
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
  <title>{data.film.title} - Watch Room</title>
</svelte:head>

<svelte:document onfullscreenchange={handleFullscreenChange} />

<main class="watch-page">
  <div class="top-bar">
    <h1 class="room-title">{m.watch_room_title()}</h1>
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
          src={data.film.src}
          poster={data.film.poster}
          title={data.film.title}
        />

        <!-- Standard fullscreen button (Normal mode) -->
        <button
          class="fullscreen-btn"
          class:visible={!isFullscreen}
          onclick={toggleFullscreen}
          title={m.watch_room_fullscreen()}
          aria-label={m.watch_room_fullscreen()}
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

          <!-- Pinned locked speaker glides left when chat + contacts are open, and glides back when chat leaves -->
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
                <span class="speaker-name">{m.watch_room_voice_standby()}</span>
              {/if}
            </div>
          {/if}

          <!-- Fullscreen chat overlay with spotlight effect -->
          <div
            class="fullscreen-chat-overlay"
            class:visible={showOverlayChat}
            class:contacts-hidden={!isContactsOpen}
            bind:this={chatOverlay}
            style="--mouse-x: {chatMouseX}px; --mouse-y: {chatMouseY}px;"
          >
            <div class="chat-wrapper-inner">
              {#if isVoiceCallActive && !isSpeakerLocked}
                <div class="speaker-rect">
                  {#if activeSpeaker}
                    <span class="speaker-avatar">{activeSpeakerInitial}</span>
                    <span class="speaker-name">{activeSpeaker.name}</span>
                  {:else}
                    <span class="speaker-name">{m.watch_room_voice_standby()}</span>
                  {/if}
                </div>
              {/if}
              {#if groupChannelId}
                <Chat
                  variant="watch-room"
                  {groupChannelId}
                  {roomInviteUrl}
                />
              {/if}
              {#if isVoiceCallActive}
                <button
                  class="speaker-lock-btn"
                  class:locked={isSpeakerLocked}
                  onclick={() => (isSpeakerLocked = !isSpeakerLocked)}
                  title={isSpeakerLocked ? m.watch_room_unlock_camera() : m.watch_room_lock_camera()}
                  aria-label={isSpeakerLocked ? m.watch_room_unlock_camera() : m.watch_room_lock_camera()}
                  aria-pressed={isSpeakerLocked}
                >
                  {isSpeakerLocked ? '🔒\uFE0E' : '🔓\uFE0E'}
                </button>
              {/if}
              <button
                class="contacts-toggle-tab"
                onclick={() => (isContactsOpen = !isContactsOpen)}
                title={isContactsOpen ? m.watch_room_hide_contacts() : m.watch_room_show_contacts()}
                aria-label={isContactsOpen ? m.watch_room_hide_contacts() : m.watch_room_show_contacts()}
              >
                {isContactsOpen ? '›' : '‹'}
              </button>
              <button
                class="fullscreen-toggle-btn"
                onclick={toggleFullscreen}
                title={m.watch_room_exit_fullscreen()}
                aria-label={m.watch_room_exit_fullscreen()}
              >
                ⛶
              </button>
            </div>
          </div>
        {/if}
      </div>

      <div class="film-info">
        <h2>{data.film.title}</h2>
      </div>
      {#if fullscreenError}
        <p class="watch-error" role="alert">{fullscreenError}</p>
      {/if}
    </section>

    <!-- Normal sidebar chat -->
    <aside class="chat-sidebar" aria-label={m.watch_room_chat_label()}>
      <div class="chat-wrapper-inner">
        {#if isVoiceCallActive}
          <div class="speaker-rect" class:locked={isSpeakerLocked}>
            {#if activeSpeaker}
              <span class="speaker-avatar">{activeSpeakerInitial}</span>
              <span class="speaker-name">{activeSpeaker.name}</span>
            {:else}
              <span class="speaker-name">{m.watch_room_voice_standby()}</span>
            {/if}
          </div>
        {/if}
        {#if groupChannelId}
          <Chat
            variant="watch-room"
            {groupChannelId}
            {roomInviteUrl}
          />
        {/if}
        {#if isVoiceCallActive}
          <button
            class="speaker-lock-btn"
            class:locked={isSpeakerLocked}
            onclick={() => (isSpeakerLocked = !isSpeakerLocked)}
            title={isSpeakerLocked ? m.watch_room_unlock_camera() : m.watch_room_lock_camera()}
            aria-label={isSpeakerLocked ? m.watch_room_unlock_camera() : m.watch_room_lock_camera()}
            aria-pressed={isSpeakerLocked}
          >
            {isSpeakerLocked ? '🔒\uFE0E' : '🔓\uFE0E'}
          </button>
        {/if}
        <button
          class="contacts-toggle-tab"
          onclick={() => (isContactsOpen = !isContactsOpen)}
          title={isContactsOpen ? m.watch_room_hide_contacts() : m.watch_room_show_contacts()}
          aria-label={isContactsOpen ? m.watch_room_hide_contacts() : m.watch_room_show_contacts()}
        >
          {isContactsOpen ? '›' : '‹'}
        </button>
      </div>
    </aside>
  </div>
</main>

<style>
  .watch-error {
    margin: 0.75rem 0;
    color: #fca5a5;
    font-size: 0.9rem;
  }
</style>