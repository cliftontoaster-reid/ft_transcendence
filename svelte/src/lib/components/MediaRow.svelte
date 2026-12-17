<!--
  MediaRow.svelte - svelte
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
	import MediaCardComponent from '$lib/components/MediaCard.svelte';
	import type { MediaCard } from '$lib/media';

	let {
		title,
		items,
		emptyMessage,
		errorMessage
	}: {
		title: string;
		items: MediaCard[];
		emptyMessage: string;
		errorMessage?: string;
	} = $props();
</script>

<section class="media-row" aria-label={title}>
	<h2 class="row-title">{title}</h2>

	{#if errorMessage}
		<p class="empty error" role="alert">{errorMessage}</p>
	{:else if items.length === 0}
		<p class="empty">{emptyMessage}</p>
	{:else}
		<ul class="cards">
			{#each items as item (item.id)}
				<li class="card">
					<MediaCardComponent {item} />
				</li>
			{/each}
		</ul>
	{/if}
</section>

<style>
	.media-row {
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
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(clamp(9rem, 14vw, 12rem), 1fr));
		gap: 1rem;
		margin: 0.85rem 0 0;
		padding: 0;
		list-style: none;
	}

	.card {
		min-width: 0;
	}
</style>
