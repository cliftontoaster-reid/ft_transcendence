<script lang="ts">
	import * as m from '$lib/paraglide/messages.js';
	import type { VideoPlayerProps } from './types';

	let {
		videoUrl,
		poster = '',
		title = '',
		playbackState,
		onPlaybackChange
	}: VideoPlayerProps = $props();

	// --- LES ÉTATS INTERNES (Variables réactives du composant) ---
	// $state() indique à Svelte que ces variables vont changer au clic/action.
	let videoRef = $state<HTMLVideoElement | null>(null);
	let isPlaying = $state(false);
	let playbackError = $state('');
	let appliedPlaybackRevision = -1n;

	function applyPlaybackState() {
		if (!videoRef || !playbackState || videoRef.readyState < 1) return;
		if (playbackState.revision <= appliedPlaybackRevision) return;

		const elapsedSeconds = playbackState.isPlaying
			? Math.max(0, Date.now() - Number(playbackState.updatedAtUnixMs)) / 1000
			: 0;
		const targetPosition = playbackState.positionSeconds + elapsedSeconds;
		if (Math.abs(videoRef.currentTime - targetPosition) > 0.75) {
			videoRef.currentTime = targetPosition;
		}
		appliedPlaybackRevision = playbackState.revision;

		if (playbackState.isPlaying) {
			videoRef.play().catch((error: unknown) => {
				console.error('Synchronized video playback failed', error);
				playbackError = m.watchroom_video_error();
			});
		} else {
			videoRef.pause();
		}
	}

	$effect(() => {
		if (playbackState) applyPlaybackState();
	});

	// --- LES FONCTIONS ---
	async function togglePlay() {
		if (!videoRef) return;

		if (!videoRef.paused) {
			videoRef.pause();
			onPlaybackChange?.(videoRef.currentTime, false);
			return;
		}

		playbackError = '';
		try {
			await videoRef.play();
			onPlaybackChange?.(videoRef.currentTime, true);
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
	<!-- Balise vidéo HTML5 standard -->
	<video
		bind:this={videoRef}
		src={videoUrl}
		{poster}
		onclick={togglePlay}
		onplay={() => (isPlaying = true)}
		onpause={() => (isPlaying = false)}
		onloadedmetadata={applyPlaybackState}
		onerror={handleVideoError}
	>
		<track kind="captions" />
	</video>

	<!-- Overlay (Commandes au-dessus de la vidéo) -->
	<div class="overlay">
		{#if title}
			<h3 class="video-title">{title}</h3>
		{/if}

		<!-- Bouton central Play/Pause -->
		<button
			type="button"
			class="play-btn"
			aria-label={isPlaying ? 'Pause video' : 'Play video'}
			onclick={togglePlay}
		>
			{isPlaying ? '❚❚' : '▶'}
		</button>
		{#if playbackError}
			<p class="playback-error" role="alert">{playbackError}</p>
		{/if}
	</div>
</div>

<!-- --- Styles --- -->
<style>
	/* 1. Le conteneur s'adapte à 100% du parent qui l'accueille */
	.player-container {
		position: relative;
		width: 100%;
		height: 100%;
		min-height: 200px;
		background-color: #000;
		border-radius: 8px;
		overflow: hidden; /* Empêche les éléments de dépasser des coins arrondis */
		display: flex;
		align-items: center;
		justify-content: center;
	}

	/* 2. La vidéo remplit tout l'espace disponible */
	video {
		width: 100%;
		height: 100%;
		object-fit: contain; /* Conserve le ratio de la vidéo sans la déformer */
		cursor: pointer;
	}

	/* 3. L'overlay se superpose à la vidéo grâce au positionnement 'absolute' */
	.overlay {
		position: absolute;
		inset: 0; /* Équivalent à top:0; left:0; right:0; bottom:0; */
		display: flex;
		flex-direction: column;
		justify-content: space-between;
		align-items: center;
		padding: 16px;
		box-sizing: border-box;
		background: linear-gradient(to bottom, rgba(0, 0, 0, 0.6), transparent 40%, rgba(0, 0, 0, 0.6));
		pointer-events: none; /* Laisse les clics traverser l'overlay vers la vidéo */
	}

	/* Réactiver les clics sur les boutons interactifs */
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
