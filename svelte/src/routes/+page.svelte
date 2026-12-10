<!--
  +page.svelte - svelte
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
	import { navigating } from '$app/state';
	import { getContext } from 'svelte';
	import Chat from '$lib/components/chat/Chat.svelte';
	import Overview from '$lib/components/Overview.svelte';
	import RecommendationRow from '$lib/components/RecommendationRow.svelte';
	import type { Suggestion } from '$lib/recommendations';
	import type { PageData } from './$types';
	import { SEARCH_QUERY_CONTEXT, type SearchQueryState } from '$lib/search-context';
	import * as m from '$lib/paraglide/messages.js';
	import '$lib/components/chat/css/home.scss';

	let { data }: { data: PageData } = $props();

	const featured = $derived(data.trending[0] ?? data.recentlyAdded[0] ?? data.forYou[0]);
	const featuredHref = $derived(featured ? `/watch_room?media=${featured.id}` : '');

	const searchQuery = getContext<SearchQueryState>(SEARCH_QUERY_CONTEXT);
	let directMessageContact = $state<string | null>(null);

	const trimmedQuery = $derived(searchQuery.value.trim());
	const isSearching = $derived(trimmedQuery.length > 0);

	const allMedia = $derived.by(() => {
		const seen = new Set<string>();
		const items: Suggestion[] = [];
		for (const item of [...data.recentlyAdded, ...data.trending, ...data.forYou]) {
			if (!seen.has(item.id)) {
				seen.add(item.id);
				items.push(item);
			}
		}
		return items;
	});

	const searchResults = $derived(
		allMedia.filter((item) => item.title.toLowerCase().includes(trimmedQuery.toLowerCase()))
	);
</script>

<div class="home-layout">
	{#if isSearching}
		<RecommendationRow
			title={`Results for "${trimmedQuery}"`}
			items={searchResults}
			emptyMessage="No matching titles in your library."
		/>
	{:else}
		<div class="overview-chat-container">
			<div class="home-content">
				<section class="overview-section">
					<Overview
						title={featured?.title || m.home_overview_title()}
						imageUrl={featured?.posterUrl || '/overview.svg'}
						playHref={featuredHref}
						onPrimaryClick={() => {}}
						onSecondaryClick={() => {}}
					/>
				</section>
			</div>

			<aside class="chat-sidebar">
				<Chat
					variant="home"
					{directMessageContact}
					onBackToGlobalChat={() => (directMessageContact = null)}
					onDirectMessage={(contact) => (directMessageContact = contact)}
				/>
			</aside>
		</div>

		{#if navigating}
			<p class="feedback" role="status">Loading suggestions...</p>
		{:else}
			<RecommendationRow
				title="Recently added"
				items={data.recentlyAdded}
				emptyMessage="No titles have been imported yet."
				errorMessage={data.recentlyAddedError ? 'Recently added is unavailable right now.' : undefined}
			/>
			<RecommendationRow
				title="For you"
				items={data.forYou}
				emptyMessage="Watch a few titles to get suggestions here."
				errorMessage={data.forYouError ? 'Suggestions are unavailable right now.' : undefined}
			/>
			<RecommendationRow
				title="Trending now"
				items={data.trending}
				emptyMessage="No titles have been watched in the last 30 days."
				errorMessage={data.trendingError ? 'Trending is unavailable right now.' : undefined}
			/>
		{/if}
	{/if}
</div>

<style>
	.feedback {
		margin: 1.5rem 0 0;
		color: #ffffff;
		font-size: 0.95rem;
	}
</style>
