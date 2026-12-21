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
	let isChatAnchored = $state(false);
	let isTypingInChat = $state(false);
	let showPlayerControls = $state(true);
	let isPlaying = $state(false);

	let currentTime = $state(0);
	let duration = $state(0);
	const progressPercent = $derived(
		duration > 0 ? Math.min(100, Math.max(0, (currentTime / duration) * 100)) : 0
	);

	let mouseX = $state(0);
	let mouseY = $state(0);
	let chatMouseX = $state(0);
	let chatMouseY = $state(0);
	let isCursorVisible = $state(false);

	let mouseTimer: ReturnType<typeof setTimeout> | undefined;
	let cursorIdleTimer: ReturnType<typeof setTimeout> | undefined;

	function formatTimecode(seconds: number): string {
		if (!Number.isFinite(seconds) || seconds < 0) return '00:00';
		const total = Math.floor(seconds);
		const hrs = Math.floor(total / 3600);
		const mins = Math.floor((total % 3600) / 60);
		const secs = total % 60;
		const mm = String(mins).padStart(2, '0');
		const ss = String(secs).padStart(2, '0');
		return hrs > 0 ? `${hrs}:${mm}:${ss}` : `${mm}:${ss}`;
	}

	function syncVideoMetrics() {
		const videoEl = playerContainer?.querySelector('video');
		if (!videoEl) return;
		if (Number.isFinite(videoEl.duration) && videoEl.duration > 0) {
			duration = videoEl.duration;
		}
		currentTime = videoEl.currentTime || 0;
		isPlaying = !videoEl.paused;
	}

	function togglePlayPause() {
		const videoEl = playerContainer?.querySelector('video');
		if (!videoEl) return;
		if (videoEl.paused) {
			void videoEl.play();
		} else {
			videoEl.pause();
		}
	}

	function handleSeek(event: Event) {
		const target = event.currentTarget as HTMLInputElement;
		const nextTime = Number(target.value);
		currentTime = nextTime;

		const videoEl = playerContainer?.querySelector('video');
		if (videoEl) {
			videoEl.currentTime = nextTime;
		}
		if (groupChannelId) {
			chatStore.updatePlayback(groupChannelId, nextTime, isPlaying);
		}
	}

	function clearTimers() {
		clearTimeout(mouseTimer);
		clearTimeout(cursorIdleTimer);
	}

	function scheduleControlsHide() {
		clearTimeout(mouseTimer);
		if (!isPlaying || isTypingInChat) {
			showPlayerControls = true;
			if (isTypingInChat && isFullscreen) {
				showOverlayChat = true;
			}
			return;
		}
		mouseTimer = setTimeout(() => {
			if (isTypingInChat) return;
			showOverlayChat = false;
			showPlayerControls = false;
		}, 2500);
	}

	function isChatInputTarget(target: EventTarget | null): boolean {
		if (!(target instanceof HTMLElement)) return false;
		if (
			target.tagName === 'INPUT' ||
			target.tagName === 'TEXTAREA' ||
			target.isContentEditable
		) {
			return true;
		}
		return Boolean(
			target.closest('.chat-container, .fullscreen-chat-overlay, .chat-sidebar, .message-composer')
		);
	}

	function triggerChatSubmit(target: EventTarget | null) {
		if (!(target instanceof HTMLElement)) return;
		const form = target.closest('form');
		if (form instanceof HTMLFormElement) {
			form.requestSubmit();
			return;
		}
		const composer = target.closest('.chat-container, .fullscreen-chat-overlay, .chat-sidebar');
		const submitBtn = composer?.querySelector('button[type="submit"]');
		if (submitBtn instanceof HTMLButtonElement) {
			submitBtn.click();
		}
	}

	function handleChatFocusIn(event: FocusEvent) {
		if (!isChatInputTarget(event.target)) return;
		isTypingInChat = true;
		clearTimeout(mouseTimer);
		showPlayerControls = true;
		if (isFullscreen) {
			showOverlayChat = true;
			isChatAnchored = true;
		}
	}

	function handleChatFocusOut(event: FocusEvent) {
		const nextTarget = event.relatedTarget;
		if (isChatInputTarget(nextTarget)) return;
		isTypingInChat = false;
		scheduleControlsHide();
	}

	function handleWindowKeyDown(event: KeyboardEvent) {
		if (event.key === 'Enter' && isChatInputTarget(event.target)) {
			if (event.shiftKey) {
				event.preventDefault();
				triggerChatSubmit(event.target);
				isTypingInChat = false;
				if (document.activeElement instanceof HTMLElement) {
					document.activeElement.blur();
				}
				if (isFullscreen) {
					showOverlayChat = false;
				}
				scheduleControlsHide();
			} else {
				isTypingInChat = true;
				clearTimeout(mouseTimer);
				showPlayerControls = true;
				if (isFullscreen) {
					showOverlayChat = true;
					isChatAnchored = true;
				}
			}
			return;
		}

		if (event.code === 'Space' || event.key === ' ') {
			if (isChatInputTarget(event.target)) return;
			event.preventDefault();
			togglePlayPause();
		}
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

		const pollInterval = setInterval(syncVideoMetrics, 250);
		return () => clearInterval(pollInterval);
	});

	onDestroy(() => {
		clearTimers();
	});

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
			showOverlayChat = true;
			isChatAnchored = true;
			showPlayerControls = true;
			scheduleControlsHide();
		} else {
			isContactsOpen = true;
			showOverlayChat = false;
			isChatAnchored = false;
			isTypingInChat = false;
			isCursorVisible = false;
			showPlayerControls = true;
			clearTimeout(mouseTimer);
			clearTimeout(cursorIdleTimer);
		}
	}

	function handleMouseMove(event: MouseEvent) {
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

		showPlayerControls = true;
		if (isFullscreen) {
			showOverlayChat = true;
			isChatAnchored = true;
			isCursorVisible = true;
			clearTimeout(cursorIdleTimer);
			cursorIdleTimer = setTimeout(() => {
				isCursorVisible = false;
			}, 1200);
		}

		scheduleControlsHide();
	}

	function handleMouseLeave() {
		if (!isPlaying || isTypingInChat) return;
		showPlayerControls = false;
	}
</script>

<svelte:head>
	<title>{data.film ? `${data.film.title} - Watch Room` : 'Watch Room'}</title>
</svelte:head>

<svelte:window onkeydown={handleWindowKeyDown} />
<svelte:document onfullscreenchange={handleFullscreenChange} />

<main class="watch-page">
	<div class="watch-layout" class:contacts-hidden={!isContactsOpen}>
		<section class="video-section">
			<div class="player-stage">
				<!-- svelte-ignore a11y_no_static_element_interactions -->
				<div
					class="player-wrapper"
					class:fullscreen-active={isFullscreen}
					class:controls-visible={showPlayerControls}
					class:chat-anchored={isChatAnchored}
					bind:this={playerContainer}
					onmousemove={handleMouseMove}
					onmouseleave={handleMouseLeave}
				>
					{#if data.film}
						<VideoPlayer
							videoUrl={data.film.src}
							poster={data.film.poster}
							title={data.film.title}
							playbackState={groupChannelId ? chatStore.playbackStates[groupChannelId] : undefined}
							onPlaybackChange={(positionSeconds, playing) => {
								isPlaying = playing;
								currentTime = positionSeconds;
								syncVideoMetrics();
								if (!playing) {
									showPlayerControls = true;
									clearTimeout(mouseTimer);
								} else {
									scheduleControlsHide();
								}
								if (groupChannelId) {
									chatStore.updatePlayback(groupChannelId, positionSeconds, playing);
								}
							}}
						/>
					{:else}
						<div class="empty-watch" role="status">{m.home_library_empty()}</div>
					{/if}

					{#if isFullscreen}
						<div class="transport-dock fullscreen" aria-label="Playback controls">
							<button
								class="transport-play-btn"
								type="button"
								onclick={togglePlayPause}
								title={isPlaying ? 'Pause' : 'Play'}
								aria-label={isPlaying ? 'Pause' : 'Play'}
							>
								{isPlaying ? '❚❚' : '▶'}
							</button>
							<div class="timecode-bar" aria-label="Playback timeline">
								<div class="timecode-track">
									<div class="timecode-fill" style="width: {progressPercent}%;"></div>
									<div class="timecode-thumb" style="left: {progressPercent}%;"></div>
									<input
										class="timecode-range"
										type="range"
										min="0"
										max={duration || 100}
										step="0.1"
										value={currentTime}
										aria-label="Seek video position"
										oninput={handleSeek}
									/>
								</div>
								<span class="timecode-readout">
									{formatTimecode(currentTime)} / {formatTimecode(duration)}
								</span>
							</div>
						</div>
					{/if}

					<button
						class="fullscreen-btn"
						class:visible={!isFullscreen && showPlayerControls}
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

						<!-- svelte-ignore a11y_no_static_element_interactions -->
						<div
							class="fullscreen-chat-overlay"
							class:visible={showOverlayChat}
							class:contacts-hidden={!isContactsOpen}
							bind:this={chatOverlay}
							style="--mouse-x: {chatMouseX}px; --mouse-y: {chatMouseY}px;"
							onfocusin={handleChatFocusIn}
							onfocusout={handleChatFocusOut}
						>
							<div class="chat-wrapper-inner">
								{#if groupChannelId}
									<Chat variant="watch-room" {groupChannelId} {roomInviteUrl} />
								{/if}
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

				{#if !isFullscreen && data.film}
					<div class="transport-dock docked" aria-label="Player controls">
						<button
							class="transport-play-btn"
							type="button"
							onclick={togglePlayPause}
							title={isPlaying ? 'Pause' : 'Play'}
							aria-label={isPlaying ? 'Pause' : 'Play'}
						>
							{isPlaying ? '❚❚' : '▶'}
						</button>
						<div class="timecode-bar" aria-label="Playback timeline">
							<div class="timecode-track">
								<div class="timecode-fill" style="width: {progressPercent}%;"></div>
								<div class="timecode-thumb" style="left: {progressPercent}%;"></div>
								<input
									class="timecode-range"
									type="range"
									min="0"
									max={duration || 100}
									step="0.1"
									value={currentTime}
									aria-label="Seek video position"
									oninput={handleSeek}
								/>
							</div>
							<span class="timecode-readout">
								{formatTimecode(currentTime)} / {formatTimecode(duration)}
							</span>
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

		<!-- svelte-ignore a11y_no_static_element_interactions -->
		<aside
			class="chat-sidebar"
			aria-label="Watch room chat"
			onfocusin={handleChatFocusIn}
			onfocusout={handleChatFocusOut}
		>
			<div class="chat-wrapper-inner">
				{#if groupChannelId}
					<Chat variant="watch-room" {groupChannelId} {roomInviteUrl} />
				{/if}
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
	.watch-error {
		margin: 0.75rem 0;
		color: #fca5a5;
		font-size: 0.9rem;
	}
</style>
