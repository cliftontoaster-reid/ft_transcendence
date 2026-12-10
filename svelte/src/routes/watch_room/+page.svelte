<script lang="ts">
	import Chat from '$lib/components/chat/Chat.svelte';
	import VideoPlayer from '$lib/components/videoPlayer/videoPlayer.svelte';
	import '$lib/components/chat/css/watch-room.scss';
	import type { PageData } from './$types';

	let { data }: { data: PageData } = $props();
	const playback = $derived(data.playback);
	const title = $derived(playback?.title || 'Watch room');
	let watchRecorded = false;
	let watchStatus = $state<'idle' | 'saving' | 'saved' | 'error'>('idle');

	function handleBack() {
		// Permet de retourner à la page précédente
		history.back();
	}

	async function handlePlay() {
		if (!playback || watchRecorded) return;
		watchStatus = 'saving';

		try {
			const response = await fetch('/api/watch', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({
					mediaId: playback.mediaId,
					positionMs: 0,
					durationMs: playback.durationMs
				})
			});
			if (!response.ok) throw new Error(`watch request failed: ${response.status}`);
			watchRecorded = true;
			watchStatus = 'saved';
		} catch (cause) {
			console.error('Could not record watch history', cause);
			watchStatus = 'error';
		}
	}
</script>

<svelte:head>
	<title>{title} - Lecture</title>
</svelte:head>

<main class="watch-page">
	<!-- Bouton de retour en haut de page -->
	<button class="back-btn" onclick={handleBack}> ← Retour au catalogue </button>

	<div class="watch-content">
		<div class="player-wrapper">
			{#if playback}
				{#key playback.mediaId}
					<VideoPlayer
						src={playback.fileUrl}
						poster={playback.posterUrl}
						{title}
						onPlay={handlePlay}
					/>
				{/key}
				<p class="watch-status" aria-live="polite">
					{watchStatus === 'saved'
						? 'Added to watch history.'
						: watchStatus === 'error'
							? 'Could not save watch history. Play again to retry.'
							: ''}
				</p>
			{:else}
				<div class="empty-room">
					<p>Aucun film sélectionné.</p>
					<a href="/">Parcourir le catalogue</a>
				</div>
			{/if}
		</div>

		<aside class="chat-sidebar" aria-label="Chat de la watch room">
			<Chat variant="watch-room" />
		</aside>
	</div>
</main>

<style>
	.watch-status {
		min-height: 1.2rem;
		margin: 0.4rem 0 0;
		color: #ffffff;
		font-size: 0.85rem;
	}

	.empty-room {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.75rem;
		min-height: 24rem;
		color: #ffffff;
	}
	.empty-room a {
		color: #ffad5c;
	}
</style>
