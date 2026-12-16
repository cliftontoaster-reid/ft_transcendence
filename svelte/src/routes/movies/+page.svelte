<script lang="ts">
	import { resolve } from '$app/paths';
	import type { Pathname } from '$app/types';
	import { films } from '$lib/film';
	import { localizeHref } from '$lib/paraglide/runtime.js';
	import * as m from '$lib/paraglide/messages.js';

	const watchHref = (slug: string) =>
		`${resolve(localizeHref('/watch_room') as Pathname)}?film=${encodeURIComponent(slug)}`;
</script>

<svelte:head>
	<title>{m.movies_title()} | Dionysus</title>
</svelte:head>

<section class="movies-page" aria-labelledby="movies-title">
	<h1 id="movies-title">{m.movies_title()}</h1>
	<ul class="movie-list">
		{#each films as film (film.slug)}
			<li class="movie-card">
				<img src={film.poster} alt="" loading="lazy" />
				<div class="movie-details">
					<h2>{film.title}</h2>
					<a class="watch-link" href={watchHref(film.slug)}>{m.movies_watch()}</a>
				</div>
			</li>
		{/each}
	</ul>
</section>

<style>
	.movies-page {
		max-width: 1100px;
		margin: 0 auto;
		padding: 2rem 0;
		color: #fff;
	}

	h1 {
		margin: 0 0 1.5rem;
		color: #ffad5c;
	}

	.movie-list {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 300px), 1fr));
		gap: 1.25rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.movie-card {
		overflow: hidden;
		border: 1px solid rgb(255 173 92 / 30%);
		border-radius: 12px;
		background: #18181b;
	}

	.movie-card img {
		display: block;
		width: 100%;
		aspect-ratio: 16 / 9;
		object-fit: cover;
	}

	.movie-details {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		padding: 1rem;
	}

	h2 {
		margin: 0;
		font-size: 1rem;
	}

	.watch-link {
		flex: 0 0 auto;
		padding: 0.55rem 0.8rem;
		border-radius: 7px;
		background: #ff8a1d;
		color: #170e08;
		font-weight: 700;
		text-decoration: none;
	}

	.watch-link:hover,
	.watch-link:focus-visible {
		background: #ffad5c;
	}
</style>
