<script lang="ts">
	import MediaCardComponent from '$lib/components/MediaCard.svelte';
	import * as m from '$lib/paraglide/messages.js';
	import type { PageData } from './$types';

	let { data }: { data: PageData } = $props();
</script>

<svelte:head>
	<title>{m.movies_title()} | Dionysus</title>
</svelte:head>

<section class="movies-page" aria-labelledby="movies-title">
	<h1 id="movies-title">{m.movies_title()}</h1>
	{#if data.error}
		<p class="feedback">{m.home_trending_unavailable()}</p>
	{:else if data.items.length === 0}
		<p class="feedback">{m.movies_empty()}</p>
	{:else}
		<ul class="movie-list">
			{#each data.items as item (item.id)}
				<li class="movie-card">
					<MediaCardComponent {item} />
				</li>
			{/each}
		</ul>
	{/if}
</section>

<style>
	.movies-page {
		max-width: 1200px;
		margin: 0 auto;
		padding: 2rem 0;
		color: #fff;
	}

	h1 {
		margin: 0 0 1.5rem;
		color: #ffad5c;
	}

	.feedback {
		color: #fff;
	}

	.movie-list {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(clamp(10rem, 16vw, 13rem), 1fr));
		gap: 1.25rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.movie-card {
		min-width: 0;
	}
</style>
