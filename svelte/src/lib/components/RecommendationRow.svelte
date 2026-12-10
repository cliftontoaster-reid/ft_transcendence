<!--
  RecommendationRow.svelte - svelte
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
	import type { Suggestion } from '$lib/recommendations';

	let {
		title,
		items,
		emptyMessage,
		errorMessage
	}: {
		title: string;
		items: Suggestion[];
		emptyMessage: string;
		errorMessage?: string;
	} = $props();

	function initials(value: string): string {
		const words = value.split(/\s+/).filter(Boolean);
		return `${words[0]?.[0] ?? ''}${words[1]?.[0] ?? ''}`.toUpperCase();
	}
</script>

<section class="recommendation-row" aria-label={title}>
	<h2 class="row-title">{title}</h2>

	{#if errorMessage}
		<p class="empty error" role="alert">{errorMessage}</p>
	{:else if items.length === 0}
		<p class="empty">{emptyMessage}</p>
	{:else}
		<ul class="cards">
			{#each items as item (item.id)}
				<li class="card-shell">
					<a class="card" href={`/watch_room?media=${item.id}`} aria-label={`Play ${item.title}`}>
						{#if item.posterUrl}
							<img class="poster" src={item.posterUrl} alt="" width="300" height="450" loading="lazy" />
						{:else}
							<span class="poster-fallback" aria-hidden="true">{initials(item.title)}</span>
						{/if}
						<span class="card-title">{item.title}</span>
					</a>
				</li>
			{/each}
		</ul>
	{/if}
</section>

<style>
	.recommendation-row {
		width: 100%;
		min-width: 0;
		padding: 0 0 2rem;
		box-sizing: border-box;
	}

	.row-title {
		margin: 0;
		color: #ffad5c;
		font-size: clamp(1.05rem, 1.6vw, 1.25rem);
	}

	.empty {
		margin: 0.75rem 0 0;
		color: #ffffff;
		font-size: 0.95rem;
	}

	.error {
		color: #ffad5c;
	}

	.cards {
		display: flex;
		gap: 0.75rem;
		margin: 0.85rem 0 0;
		padding: 0 0 0.5rem;
		list-style: none;
		overflow-x: auto;
		scroll-snap-type: x proximity;
	}

	.card-shell {
		display: flex;
		flex: 0 0 clamp(9rem, 18vw, 11rem);
		scroll-snap-align: start;
	}

	.card {
		position: relative;
		display: block;
		width: 100%;
		aspect-ratio: 2 / 3;
		box-sizing: border-box;
		border: 1px solid rgb(255 173 92 / 30%);
		border-radius: 12px;
		background-color: #3b2943;
		color: #ffffff;
		cursor: pointer;
		overflow: hidden;
		transition: border-color 0.15s ease, transform 0.15s ease;
	}

	.poster,
	.poster-fallback {
		display: block;
		width: 100%;
		height: 100%;
	}

	.poster {
		object-fit: cover;
	}

	.poster-fallback {
		display: flex;
		align-items: center;
		justify-content: center;
		color: #ffad5c;
		font-size: clamp(1.5rem, 6vw, 2.5rem);
		font-weight: 700;
		letter-spacing: 0.08em;
	}

	/* The bottom shade exists only to keep real titles legible over varied posters. */
	.card::after {
		position: absolute;
		inset: 40% 0 0;
		background: linear-gradient(to bottom, transparent, rgb(0 0 0 / 88%));
		content: '';
		pointer-events: none;
	}

	.card-title {
		position: absolute;
		right: 0;
		bottom: 0;
		left: 0;
		padding: 2.5rem 0.75rem 0.75rem;
		box-sizing: border-box;
		font-size: clamp(0.9rem, 1.4vw, 1.05rem);
		line-height: 1.35;
		overflow-wrap: anywhere;
		text-decoration: none;
		z-index: 1;
	}

	.card:hover,
	.card:focus-visible {
		border-color: #ffad5c;
		transform: translateY(-2px);
	}

	.card:active {
		transform: translateY(0);
	}

	.card:focus-visible {
		outline: 2px solid #ffad5c;
		outline-offset: 2px;
	}

	@media (max-width: 700px) {
		.card-shell {
			flex-basis: clamp(8rem, 38vw, 10rem);
		}
	}

	@media (max-width: 420px) {
		.card-shell {
			flex-basis: 42vw;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.card {
			transition: none;
		}

		.card:hover,
		.card:focus-visible {
			transform: none;
		}
	}
</style>
