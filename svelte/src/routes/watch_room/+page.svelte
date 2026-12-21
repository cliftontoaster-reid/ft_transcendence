<script lang="ts">
	import { replaceState } from '$app/navigation';
	import { onDestroy, onMount } from 'svelte';
	import { isUuid } from '$lib/uuid';
	import type { PageData } from './$types';
	import Chat from '$lib/components/chat/Chat.svelte';
	import VideoPlayer from '$lib/components/videoPlayer/videoPlayer.svelte';
	import { chatStore } from '$lib/chat/store.svelte';
	import '$lib/components/chat/css/watch-room.scss';
	import * as m from '$lib/paraglide/messages.js';

	let { data }: { data: PageData } = $props();

	let roomId = $state<string | null>(null);
	let roomInviteUrl = $state('');
	const groupChannelId = $derived(
		roomId ? `watch:${roomId.replaceAll('-', '').toLowerCase()}` : null
	);

	let isContactsOpen = $state(true);
	let playerContainer = $state<HTMLDivElement | undefined>(undefined);
	let chatOverlay = $state<HTMLDivElement | undefined>(undefined);
	let isFullscreen = $state(false);
	let fullscreenError = $state('');
	let showOverlayChat = $state(false);

	// [FACETIME / SPEAKER STATE]
	// let isVoiceCallActive = $state(true);
	// let isSpeakerLocked = $state(false);
	// let activeSpeaker = $state<{ name: string } | null>(null);
	// const activeSpeakerInitial = $derived(
	// 	activeSpeaker?.name?.trim().charAt(0).toUpperCase() || ''
	// );

	let mouseX = $state(0);
	let mouseY = $state(0);
	let chatMouseX = $state(0);
	let chatMouseY = $state(0);
	let isCursorVisible = $state(false);

	let mouseTimer: ReturnType<typeof setTimeout> | undefined;
	let cursorIdleTimer: ReturnType<typeof setTimeout> | undefined;

	function clearTimers() {
		clearTimeout(mouseTimer);
		clearTimeout(cursorIdleTimer);
	}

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

	onDestroy(() => {
		clearTimers();
	});

	function handleBack() {
		history.back();
	}

	async function toggleFullscreen() {
		fullscreenError = '';
		try {
			if (!document.fullscreenElement) {
				if (!playerContainer) return;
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
			clearTimers();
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
	<title>{data.film ? `${data.film.title} - Watch Room` : 'Watch Room'}</title>
</svelte:head>

<svelte:document onfullscreenchange={handleFullscreenChange} />

<main class="watch-page">
	<div class="top-bar">
		<button class="back-btn" type="button" onclick={handleBack}>← Retour au catalogue</button>
		<h1 class="room-title">Watch Room</h1>
	</div>

	<div class="watch-layout" class:contacts-hidden={!isContactsOpen}>
		<section class="video-section">
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<div class="player-wrapper" bind:this={playerContainer} onmousemove={handleMouseMove}>
				{#if data.film}
					<VideoPlayer
						videoUrl={data.film.src}
						poster={data.film.poster}
						title={data.film.title}
						playbackState={groupChannelId ? chatStore.playbackStates[groupChannelId] : undefined}
						onPlaybackChange={(positionSeconds, isPlaying) => {
							if (groupChannelId) {
								chatStore.updatePlayback(groupChannelId, positionSeconds, isPlaying);
							}
						}}
					/>
				{:else}
					<div class="empty-watch" role="status">{m.home_library_empty()}</div>
				{/if}

				<button
					class="fullscreen-btn"
					class:visible={!isFullscreen}
					type="button"
					onclick={toggleFullscreen}
					title="Fullscreen"
					aria-label="Toggle fullscreen"
				>
					⛶
				</button>

				{#if isFullscreen}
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
							{#if groupChannelId}
								<Chat variant="watch-room" {groupChannelId} {roomInviteUrl} />
							{/if}
							<!-- [FACETIME / OVERLAY LOCK BUTTON]
							{#if isVoiceCallActive}
								<button
									class="speaker-lock-btn"
									class:locked={isSpeakerLocked}
									type="button"
									onclick={() => (isSpeakerLocked = !isSpeakerLocked)}
									title={isSpeakerLocked ? 'Unlock camera' : 'Lock camera'}
									aria-label={isSpeakerLocked ? 'Unlock camera' : 'Lock camera'}
									aria-pressed={isSpeakerLocked}
								>
									{isSpeakerLocked ? '🔒\uFE0E' : '🔓\uFE0E'}
								</button>
							{/if}
							-->
							<button
								class="contacts-toggle-tab"
								type="button"
								onclick={() => (isContactsOpen = !isContactsOpen)}
								title={isContactsOpen ? 'Hide contacts' : 'Show contacts'}
								aria-label={isContactsOpen ? 'Hide contacts' : 'Show contacts'}
								aria-expanded={isContactsOpen}
							>
								{isContactsOpen ? '›' : '‹'}
							</button>
							<button
								class="fullscreen-toggle-btn"
								type="button"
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

			{#if data.film}
				<div class="film-info">
					<h2>{data.film.title}</h2>
				</div>
			{/if}
			{#if fullscreenError}
				<p class="watch-error" role="alert">{fullscreenError}</p>
			{/if}
		</section>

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
				{#if groupChannelId}
					<Chat variant="watch-room" {groupChannelId} {roomInviteUrl} />
				{/if}
				<!-- [FACETIME / SIDEBAR LOCK BUTTON]
				{#if isVoiceCallActive}
					<button
						class="speaker-lock-btn"
						class:locked={isSpeakerLocked}
						type="button"
						onclick={() => (isSpeakerLocked = !isSpeakerLocked)}
						title={isSpeakerLocked ? 'Unlock camera' : 'Lock camera'}
						aria-label={isSpeakerLocked ? 'Unlock camera' : 'Lock camera'}
						aria-pressed={isSpeakerLocked}
					>
						{isSpeakerLocked ? '🔒\uFE0E' : '🔓\uFE0E'}
					</button>
				{/if}
				-->
				<button
					class="contacts-toggle-tab"
					type="button"
					onclick={() => (isContactsOpen = !isContactsOpen)}
					title={isContactsOpen ? 'Hide contacts' : 'Show contacts'}
					aria-label={isContactsOpen ? 'Hide contacts' : 'Show contacts'}
					aria-expanded={isContactsOpen}
				>
					{isContactsOpen ? '›' : '‹'}
				</button>
			</div>
		</aside>
	</div>
</main>

<style>
	.back-btn {
		min-height: 44px;
		padding: 0.5rem 0.75rem;
		color: inherit;
		background: #27272a;
		border: 1px solid #52525b;
		border-radius: 6px;
		cursor: pointer;
	}

	.back-btn:hover {
		background: #3f3f46;
	}

	.back-btn:active {
		background: #18181b;
	}

	.back-btn:focus-visible {
		outline: 2px solid #ffffff;
		outline-offset: 2px;
	}

	.watch-error {
		margin: 0.75rem 0;
		color: #fca5a5;
		font-size: 0.9rem;
	}
</style>
