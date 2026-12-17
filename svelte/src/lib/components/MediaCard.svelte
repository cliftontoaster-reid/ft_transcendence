<!--
  MediaCard.svelte - svelte
  Copyright (C) 2026 Clifton Toaster Reid

  This program is free software: you can redistribute it and/or modify
  it under the terms of the GNU Affero General Public License as
  published by the Free Software Foundation, either version 3 of the
  License, or (at your option) any later version.

  This program is distributed in the hope that it will be useful,
  but WITHOUT ANY WARRANTY; without even the implied warranty of
  MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
  GNU Affero General Public License for more details.

  You should have received a copy of the GNU Affero General Public License
  along with this program. If not, see <https://www.gnu.org/licenses/>.
-->

<script lang="ts">
	import { resolve } from '$app/paths';
	import type { Pathname } from '$app/types';
	import { localizeHref } from '$lib/paraglide/runtime.js';
	import type { MediaCard } from '$lib/media';

	let { item }: { item: MediaCard } = $props();

	const href = $derived(
		`${resolve(localizeHref('/watch_room') as Pathname)}?media=${encodeURIComponent(item.id)}`
	);
	const year = $derived(item.releaseYear ? String(item.releaseYear) : null);
</script>

<a class="media-card" href={href} aria-label={item.title}>
	<div class="poster">
		{#if item.posterUrl}
			<img src={item.posterUrl} alt="" loading="lazy" />
		{:else}
			<div class="poster-fallback" aria-hidden="true">
				<span>{item.title.slice(0, 1).toUpperCase()}</span>
			</div>
		{/if}
	</div>
	<div class="meta">
		<span class="title" title={item.title}>{item.title}</span>
		{#if year}
			<span class="sub">{year}</span>
		{/if}
	</div>
</a>

<style>
	.media-card {
		display: flex;
		flex-direction: column;
		min-width: 0;
		color: inherit;
		text-decoration: none;
	}

	.poster {
		width: 100%;
		aspect-ratio: 2 / 3;
		overflow: hidden;
		border-radius: 10px;
		background: #2a2230;
		border: 1px solid rgb(255 173 92 / 18%);
	}

	.poster img,
	.poster-fallback {
		display: block;
		width: 100%;
		height: 100%;
	}

	.poster img {
		object-fit: cover;
	}

	.poster-fallback {
		display: flex;
		align-items: center;
		justify-content: center;
		background: linear-gradient(160deg, #4a2f3a, #2a2230);
		color: #ffad5c;
		font-size: 2rem;
		font-weight: 700;
	}

	.meta {
		display: flex;
		flex-direction: column;
		gap: 0.15rem;
		padding: 0.55rem 0.1rem 0;
		min-width: 0;
	}

	.title {
		color: #fff;
		font-size: 0.95rem;
		line-height: 1.3;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.sub {
		color: rgb(255 255 255 / 65%);
		font-size: 0.8rem;
	}

	.media-card:hover .poster,
	.media-card:focus-visible .poster {
		border-color: rgb(255 173 92 / 55%);
		box-shadow: 0 0 0 2px rgb(255 173 92 / 18%);
	}
</style>
