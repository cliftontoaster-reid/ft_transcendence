<!--
  +layout.svelte - svelte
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
	import { setContext } from 'svelte';
	import type { Pathname } from '$app/types';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import SearchBar from '$lib/SearchBar.svelte';
	import { SEARCH_QUERY_CONTEXT, type SearchQueryState } from '$lib/search-context';
	import { locales, localizeHref, setLocale, toLocale, getLocale } from '$lib/paraglide/runtime.js';
	import * as m from '$lib/paraglide/messages.js';
	import './layout.scss';
	import favicon from '$lib/assets/favicon.svg';
	import '@fontsource/hanken-grotesk/600.css';

	// Importation librarie for icons
	import { Home, Movie, LiveTv, Person, Settings } from '@material-symbols-svg/svelte/rounded';
	import { Menu, Close } from '@material-symbols-svg/svelte/rounded';

	let { children, data } = $props();
	const localeNames: Record<(typeof locales)[number], string> = {
		en: 'English',
		es: 'Español',
		fr: 'Français'
	};
	const searchQuery: SearchQueryState = $state({ value: '' });
	setContext(SEARCH_QUERY_CONTEXT, searchQuery);

	let menuOpen = $state(false);
	let mobileMenuOpen = $state(false);
	let menuRef: HTMLDivElement | undefined = $state();
	let activeLocale = $state(getLocale());

	function localeFromPathname(pathname: string) {
		const firstSegment = pathname.split('/').filter(Boolean)[0];
		return toLocale(firstSegment) ?? getLocale();
	}

	$effect(() => {
		activeLocale = localeFromPathname(page.url.pathname);
	});

	function handleWindowClick(e: MouseEvent) {
		if (menuOpen && menuRef && !menuRef.contains(e.target as Node)) {
			menuOpen = false;
		}
	}

	function handleKeydown(e: KeyboardEvent) {
	if (e.key === 'Escape') {
		menuOpen = false;
		mobileMenuOpen = false;
		}
	}

	function closeMobileMenu() {
	mobileMenuOpen = false;
	}

</script>

<svelte:window onclick={handleWindowClick} onkeydown={handleKeydown} />

<svelte:head>
	<link rel="icon" href={favicon} />
</svelte:head>


<!-- Navbar -->
<header class="site-header">
	<nav class="nav-container" aria-label={m.nav_main_label({}, { locale: activeLocale })}>
		<a
			href={resolve(localizeHref('/') as Pathname)}
			class="logo"
			data-sveltekit-reload
			onclick={closeMobileMenu}
		>
			Dyonisus
		</a>

		<div class="nav-search">
			<SearchBar bind:searchQuery={searchQuery.value} />
		</div>

		<!-- Navigation desktop -->
		<div class="nav-links desktop-nav">
			<a href={resolve(localizeHref('/') as Pathname)} class="nav-item" data-sveltekit-reload title={m.nav_home({}, { locale: activeLocale })}>
				<Home class="icon" />
			</a>
			<a href={resolve(localizeHref('/movies') as Pathname)} class="nav-item" title={m.nav_movies({}, { locale: activeLocale })}>
				<Movie class="icon" />
			</a>
			<a href={resolve(localizeHref('/watch_room') as Pathname)} class="nav-item" title={m.nav_watch_room({}, { locale: activeLocale })}>
				<LiveTv class="icon" />
			</a>
			<a href={resolve(localizeHref('/profile') as Pathname)} class="nav-item" title={m.nav_profile({}, { locale: activeLocale })}>
				<Person class="icon" />
			</a>
			<div class="settings-menu" bind:this={menuRef}>
				<button
					type="button"
					class="nav-item settings-btn"
					title={m.nav_settings({}, { locale: activeLocale })}
					aria-label={m.nav_settings({}, { locale: activeLocale })}
					aria-expanded={menuOpen}
					aria-haspopup="menu"
					onclick={() => (menuOpen = !menuOpen)}
				>
					<Settings class="icon" />
				</button>

				{#if menuOpen}
					<div class="settings-dropdown" role="menu" aria-label={m.nav_language({}, { locale: activeLocale })}>
						<span class="dropdown-title">{m.nav_language({}, { locale: activeLocale })}</span>
						{#each locales as locale (locale)}
							<a
								href={resolve(localizeHref(page.url.pathname, { locale }) as Pathname)}
								role="menuitem"
								class="dropdown-item"
								class:active={activeLocale === locale}
								onclick={(event) => {
									event.preventDefault();
									activeLocale = locale;
									setLocale(locale, { reload: false });
									menuOpen = false;
									goto(resolve(localizeHref(page.url.pathname, { locale }) as Pathname));
								}}
							>
								{localeNames[locale]}
							</a>
						{/each}
					</div>
				{/if}
			</div>
			<a href={resolve(localizeHref('/login') as Pathname)} class="login-link">
				{m.nav_login({}, { locale: activeLocale })}
			</a>
		</div>

		<!-- Bouton menu burger (mobile) -->
		<button
			type="button"
			class="mobile-menu-btn"
			aria-label={mobileMenuOpen
				? m.nav_close_mobile_menu({}, { locale: activeLocale })
				: m.nav_open_mobile_menu({}, { locale: activeLocale })}
			aria-expanded={mobileMenuOpen}
			aria-controls="mobile-nav-drawer"
			onclick={() => (mobileMenuOpen = !mobileMenuOpen)}
		>
			{#if mobileMenuOpen}
				<Close class="icon" />
			{:else}
				<Menu class="icon" />
			{/if}
		</button>
	</nav>

	<!-- Panneau de navigation mobile -->
	{#if mobileMenuOpen}
		<div id="mobile-nav-drawer" class="mobile-drawer">
			<a
				href={resolve(localizeHref('/') as Pathname)}
				class="mobile-link"
				data-sveltekit-reload
				onclick={closeMobileMenu}
			>
				<Home class="icon" />
				<span>{m.nav_home({}, { locale: activeLocale })}</span>
			</a>
			<a
				href={resolve(localizeHref('/movies') as Pathname)}
				class="mobile-link"
				onclick={closeMobileMenu}
			>
				<Movie class="icon" />
				<span>{m.nav_movies({}, { locale: activeLocale })}</span>
			</a>
			<a
				href={resolve(localizeHref('/watch_room') as Pathname)}
				class="mobile-link"
				onclick={closeMobileMenu}
			>
				<LiveTv class="icon" />
				<span>{m.nav_watch_room({}, { locale: activeLocale })}</span>
			</a>
			<a
				href={resolve(localizeHref('/profile') as Pathname)}
				class="mobile-link"
				onclick={closeMobileMenu}
			>
				<Person class="icon" />
				<span>{m.nav_profile({}, { locale: activeLocale })}</span>
			</a>

			<div class="mobile-lang-section">
				<span class="dropdown-title">{m.nav_language({}, { locale: activeLocale })}</span>
				<div class="mobile-lang-list">
					{#each locales as locale (locale)}
						<a
							href={resolve(localizeHref(page.url.pathname, { locale }) as Pathname)}
							class="mobile-lang-btn"
							class:active={activeLocale === locale}
							onclick={(event) => {
								event.preventDefault();
								activeLocale = locale;
								setLocale(locale, { reload: false });
								mobileMenuOpen = false;
								goto(resolve(localizeHref(page.url.pathname, { locale }) as Pathname));
							}}
						>
							{localeNames[locale]}
						</a>
					{/each}
				</div>
			</div>

			<a
				href={resolve(localizeHref('/login') as Pathname)}
				class="mobile-login-btn"
				onclick={closeMobileMenu}
			>
				{m.nav_login({}, { locale: activeLocale })}
			</a>
		</div>
	{/if}
</header>


<main class="site-main">
	{#key activeLocale}
		{@render children()}
	{/key}
</main>

<footer class="site-footer">
	<nav class="footer-legal" aria-label={m.legal_nav_label({}, { locale: activeLocale })}>
		<a href={resolve(localizeHref('/privacy') as Pathname)}>
			{m.legal_privacy_title({}, { locale: activeLocale })}
		</a>
		<span aria-hidden="true">·</span>
		<a href={resolve(localizeHref('/terms') as Pathname)}>
			{m.legal_terms_title({}, { locale: activeLocale })}
		</a>
	</nav>
	<p>{m.footer_rights({}, { locale: activeLocale })}</p>
</footer>

<div style="display:none">
	{#each locales as locale (locale)}
		<a href={resolve(localizeHref(page.url.pathname, { locale }) as Pathname)}>{locale}</a>
	{/each}
</div>

<style>
	.site-header {
		position: relative;
		top: 0;
		left: 0;
		width: 100%;
		z-index: 1000;
		background: linear-gradient(to bottom, rgba(0, 0, 0, 0.85));
		padding: 1.2rem 2rem;
		box-sizing: border-box;
	}

	.site-header::after {
		content: '';
		position: absolute;
		right: 0;
		bottom: 0;
		left: 0;
		height: 2px;
		background: linear-gradient(
			90deg,
			transparent,
			#ff7a1a 15%,
			#ffad5c 50%,
			#ff7a1a 85%,
			transparent
		);
		box-shadow:
			0 0 8px 2px rgb(255 122 26 / 65%),
			0 0 24px 6px rgb(255 122 26 / 30%);
		opacity: 0.3;
		transition: opacity 0.25s ease;
		pointer-events: none;
	}

	.site-header:hover::after,
	.site-header:focus-within::after {
		opacity: 1;
	}

	.nav-container {
		display: flex;
		align-items: center;
		gap: 1.5rem;
		max-width: 1400px;
		margin: 0 auto;
	}

	.nav-search {
		flex: 1;
		min-width: 0;
		max-width: 400px;
		margin: 0 auto;
	}

	.nav-search :global(.search-container) {
		max-width: none;
		margin: 0;
	}

	.logo {
		display: inline-block;
		flex-shrink: 0;
		font-weight: 800;
		font-size: 1.5rem;
		letter-spacing: 0.03em;
		background: linear-gradient(110deg, #fab183 0%, #ff7a1a 38%, #d45e14 78%, #ffbb5c 100%);
		background-clip: text;
		-webkit-text-fill-color: transparent;
		filter: drop-shadow(0 0 6px rgb(255 122 26 / 25%));
		text-decoration: none;
		transition:
			filter 0.25s ease,
			letter-spacing 0.25s ease;
	}

	.logo:hover,
	.logo:focus-visible {
		filter: drop-shadow(0 0 5px rgb(255 173 92 / 75%)) drop-shadow(0 0 14px rgb(212 20 122 / 55%));
		letter-spacing: 0.06em;
	}

	.nav-links {
		display: flex;
		gap: 1.5rem;
		align-items: center;
		flex-shrink: 0;
	}

	.nav-links a {
		color: #ffad5c;
		text-decoration: none;
		transition:
			color 0.2s,
			filter 0.2s;
	}

	.nav-item {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		padding: 0.5rem;
	}

	.nav-links a:hover,
	.nav-links a:focus-visible {
		color: #ff7a1a;
		filter: drop-shadow(0 0 5px rgb(255 173 92 / 75%)) drop-shadow(0 0 14px rgb(255 122 26 / 55%));
	}

	.login-link {
		padding: 0.5rem 0.8rem;
		border: 1px solid rgb(255 173 92 / 50%);
		border-radius: 999px;
		font-weight: 700;
		white-space: nowrap;
	}

	:global(.icon) {
		width: 26px;
		height: 26px;
		fill: currentColor;
	}

	.settings-menu {
		position: relative;
		display: inline-flex;
		align-items: center;
	}

	.settings-btn {
		background: transparent;
		border: none;
		color: #ffad5c;
		cursor: pointer;
		transition:
			color 0.2s,
			filter 0.2s;
	}

	.settings-btn:hover,
	.settings-btn:focus-visible {
		color: #ff7a1a;
		filter: drop-shadow(0 0 5px rgb(255 173 92 / 75%)) drop-shadow(0 0 14px rgb(255 122 26 / 55%));
	}

	.settings-dropdown {
		position: absolute;
		top: calc(100% + 0.5rem);
		right: 0;
		min-width: 130px;
		max-width: 170px;
		padding: 0.5rem;
		border-radius: 0.75rem;
		background: #141416;
		border: 1px solid rgb(255 173 92 / 35%);
		box-shadow: 0 10px 28px rgb(0 0 0 / 65%);
		display: flex;
		flex-direction: column;
		gap: 0.3rem;
		z-index: 1100;
		font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
	}

	.dropdown-title {
		padding: 0.35rem 0.6rem 0.45rem;
		font-size: 0.85rem;
		font-weight: 700;
		letter-spacing: 0.06em;
		color: #a1a1aa;
		font-family: 'Hanken Grotesk', sans-serif;
		text-align: center;
	}

	.dropdown-item {
		display: flex;
		align-items: center;
		justify-content: center;
		min-height: 2.4rem;
		padding: 0.45rem 0.6rem;
		border-radius: 0.4rem;
		font-size: 0.9rem;
		color: #ffad5c;
		font-family: 'Hanken Grotesk', sans-serif;
		text-align: center;
		transition: background-color 0.2s ease, color 0.2s ease;
	}

	.dropdown-item:hover,
	.dropdown-item:focus-visible {
		background: rgb(255 122 26 / 14%);
	}

	.dropdown-item.active {
		background: rgb(255 122 26 / 22%);
		color: #ffffff;
		font-weight: 600;
	}

	/* Caché sur desktop */
	.mobile-menu-btn,
	.mobile-drawer {
		display: none;
	}

	.site-main {
		min-height: 100vh;
		max-width: 1600px;
		margin: 0 auto;
		padding: 0 1.5rem 2rem;
		box-sizing: border-box;
	}

	.site-footer {
		text-align: center;
		max-width: 1400px;
		margin: 0 auto;
		padding: 2rem;
		color: #71717a;
		font-size: 0.85rem;
		box-sizing: border-box;
	}

	@media (max-width: 768px) {
		.site-header {
			padding: 0.75rem 1rem;
		}

		.nav-container {
			flex-wrap: wrap;
			justify-content: space-between;
			gap: 0.65rem;
		}

		.desktop-nav {
			display: none;
		}

		.mobile-menu-btn {
			display: inline-flex;
			align-items: center;
			justify-content: center;
			padding: 0.4rem;
			background: transparent;
			border: 1px solid rgb(255 173 92 / 35%);
			border-radius: 0.5rem;
			color: #ffad5c;
			cursor: pointer;
		}

		.mobile-menu-btn:hover,
		.mobile-menu-btn:focus-visible {
			color: #ff7a1a;
			border-color: #ff7a1a;
		}

		.nav-search {
			order: 2;
			flex-basis: 100%;
			max-width: none;
		}

		.mobile-drawer {
			display: flex;
			flex-direction: column;
			gap: 0.35rem;
			max-width: 1400px;
			margin: 0.75rem auto 0;
			padding: 0.75rem;
			border-radius: 0.75rem;
			background: #141416;
			border: 1px solid rgb(255 173 92 / 30%);
			box-shadow: 0 14px 32px rgb(0 0 0 / 75%);
		}

		.mobile-link {
			display: flex;
			align-items: center;
			gap: 0.75rem;
			padding: 0.65rem 0.75rem;
			border-radius: 0.5rem;
			color: #ffad5c;
			text-decoration: none;
			font-weight: 600;
		}

		.mobile-link :global(.icon) {
			width: 22px;
			height: 22px;
		}

		.mobile-link:hover,
		.mobile-link:focus-visible {
			background: rgb(255 122 26 / 14%);
			color: #ff7a1a;
		}

		.mobile-lang-section {
			margin-top: 0.35rem;
			padding-top: 0.6rem;
			border-top: 1px solid rgb(255 255 255 / 10%);
		}

		.mobile-lang-list {
			display: flex;
			flex-wrap: wrap;
			justify-content: center;
			gap: 0.4rem;
			padding: 0.25rem 0.6rem 0.4rem;
		}

		.mobile-lang-btn {
			display: inline-flex;
			align-items: center;
			justify-content: center;
			min-width: 6rem;
			padding: 0.35rem 0.7rem;
			border-radius: 0.45rem;
			border: 1px solid rgb(255 173 92 / 35%);
			color: #ffad5c;
			text-decoration: none;
			font-size: 0.85rem;
			font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
			text-align: center;
		}

		.mobile-lang-btn.active {
			background: rgb(255 122 26 / 22%);
			border-color: #ff7a1a;
			color: #ffffff;
		}

		.mobile-login-btn {
			margin-top: 0.35rem;
			text-align: center;
			padding: 0.65rem 1rem;
			border-radius: 999px;
			border: 1px solid rgb(255 173 92 / 55%);
			color: #ffad5c;
			text-decoration: none;
			font-weight: 700;
		}

		.mobile-login-btn:hover,
		.mobile-login-btn:focus-visible {
			background: rgb(255 122 26 / 16%);
			color: #ff7a1a;
		}

		.footer-legal {
		display: flex;
		justify-content: center;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 0.6rem;
	}

	.footer-legal a {
		color: #ffad5c;
		text-decoration: none;
		transition: color 0.2s ease;
	}

	.footer-legal a:hover,
	.footer-legal a:focus-visible {
		color: #ff7a1a;
		text-decoration: underline;
	}
	}
</style>