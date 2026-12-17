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
	import { resolve } from '$app/paths';
	import type { Pathname } from '$app/types';
	import Chat from '$lib/components/chat/Chat.svelte';
	import MediaRow from '$lib/components/MediaRow.svelte';
	import Overview from '$lib/components/Overview.svelte';
	import { localizeHref } from '$lib/paraglide/runtime.js';
	import * as m from '$lib/paraglide/messages.js';
	import type { PageData } from './$types';
	import '$lib/components/chat/css/home.scss';

	let { data }: { data: PageData } = $props();

	let directMessageContact = $state<string | null>(null);
	const featured = $derived(data.library[0] ?? data.trending[0] ?? data.forYou[0] ?? null);
	const featuredHref = $derived(
		featured
			? `${resolve(localizeHref('/watch_room') as Pathname)}?media=${encodeURIComponent(featured.id)}`
			: resolve(localizeHref('/movies') as Pathname)
	);
</script>

<div class="home-layout">
	{#if !data.q}
		<div class="overview-chat-container">
			<div class="home-content">
				<section class="overview-section">
					<Overview
						title={featured?.title ?? m.home_overview_title()}
						description={featured?.releaseYear ? String(featured.releaseYear) : ''}
						imageUrl={featured?.posterUrl ?? '/overview.svg'}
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

		<MediaRow
			title={m.home_for_you()}
			items={data.forYou}
			emptyMessage={m.home_for_you_empty()}
			errorMessage={data.forYouError ? m.home_suggestions_unavailable() : undefined}
		/>
		<MediaRow
			title={m.home_trending_title()}
			items={data.trending}
			emptyMessage={m.home_trending_empty()}
			errorMessage={data.trendingError ? m.home_trending_unavailable() : undefined}
		/>
	{/if}

	<section class="browse-section" aria-label={m.home_browse_colors_label()}>
		<MediaRow
			title={data.q ? m.home_search_results() : m.home_library_title()}
			items={data.library}
			emptyMessage={data.q
				? m.home_search_empty()
				: data.libraryError
					? m.home_trending_unavailable()
					: m.home_library_empty()}
			errorMessage={data.libraryError ? m.home_trending_unavailable() : undefined}
		/>
	</section>
</div>
