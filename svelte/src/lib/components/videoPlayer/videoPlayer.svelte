<script lang="ts">
	import { onMount } from 'svelte';

	let {
		src = '',
		poster = '',
		title = '',
		onPlay = () => {}
	}: {
		src?: string;
		poster?: string;
		title?: string;
		onPlay?: () => void;
	} = $props();
	let videoRef = $state<HTMLVideoElement | null>(null);
	let isPlaying = $state(false);

	onMount(() => {
		if (!videoRef) return;
		videoRef.src = src;
		videoRef.poster = poster;

		return () => {
			videoRef.src = '';
		};
	});

	// --- LES FONCTIONS ---
	function togglePlay() {
		if (!videoRef) return;

		if (videoRef.paused) {
			void videoRef.play().catch(() => {
				isPlaying = false;
			});
		} else {
			videoRef.pause();
		}
	}

	function handlePlay() {
		isPlaying = true;
		onPlay();
	}

	function handlePause() {
		isPlaying = false;
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Enter' || event.key === ' ') {
			event.preventDefault();
			togglePlay();
		}
	}
</script>

<!-- --- LA STRUCTURE HTML --- -->
<div class="player-container">
	<!-- Balise vidéo HTML5 standard -->
	<video
		bind:this={videoRef}
		{poster}
		width="1280"
		height="720"
		tabindex="0"
		aria-label={title ? `Play ${title}` : 'Video player'}
		onclick={togglePlay}
		onkeydown={handleKeydown}
		onplay={handlePlay}
		onpause={handlePause}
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
			aria-label={isPlaying ? 'Pause' : 'Play'}
			onclick={togglePlay}
		>
			{isPlaying ? '❚❚' : '▶'}
		</button>
	</div>
</div>

<!-- --- LE STYLE CSS --- -->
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

	video:focus-visible {
		outline: 2px solid #ffad5c;
		outline-offset: -4px;
	}

	.play-btn:hover,
	.play-btn:focus-visible {
		transform: scale(1.1);
	}

	.play-btn:focus-visible {
		outline: 2px solid #ffad5c;
		outline-offset: 3px;
	}

	.play-btn:active {
		transform: scale(0.96);
	}

	@media (prefers-reduced-motion: reduce) {
		.play-btn {
			transition: none;
		}

		.play-btn:hover,
		.play-btn:focus-visible,
		.play-btn:active {
			transform: none;
		}
	}
</style>
