<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { resolve } from '$app/paths';
	import type { Pathname } from '$app/types';
	import { localizeHref } from '$lib/paraglide/runtime.js';
	import * as m from '$lib/paraglide/messages.js';

	let { searchQuery = $bindable('') }: { searchQuery: string } = $props();

	let timer: ReturnType<typeof setTimeout> | undefined;
	let lastUrlQ = '';

	$effect(() => {
		// keep input in sync with URL (back/forward / SSR), but don't fight typing
		const q = page.url.searchParams.get('q') ?? '';
		if (q !== lastUrlQ) {
			lastUrlQ = q;
			searchQuery = q;
		}
	});

	function navigate(q: string, replaceState: boolean) {
		const target = resolve(localizeHref('/') as Pathname);
		const next = q ? `${target}?q=${encodeURIComponent(q)}` : target;
		lastUrlQ = q;
		goto(next, { replaceState, keepFocus: true, noScroll: true });
	}

	function handleInput(event: Event) {
		const value = (event.currentTarget as HTMLInputElement).value;
		searchQuery = value;
		clearTimeout(timer);
		timer = setTimeout(() => {
			navigate(value.trim(), true);
		}, 300);
	}

	function handleSubmit(event: Event) {
		event.preventDefault();
		clearTimeout(timer);
		navigate(searchQuery.trim(), false);
	}
</script>

<div class="search-container">
	<form class="search-field" role="search" onsubmit={handleSubmit}>
		<input
			type="search"
			name="q"
			placeholder={m.search_placeholder()}
			value={searchQuery}
			oninput={handleInput}
			aria-label={m.search_placeholder()}
		/>
		<svg
			class="search-icon"
			xmlns="http://www.w3.org/2000/svg"
			viewBox="0 0 24 24"
			fill="none"
			stroke="currentColor"
			stroke-width="2"
			stroke-linecap="round"
			stroke-linejoin="round"
			aria-hidden="true"
		>
			<circle cx="11" cy="11" r="7"></circle>
			<path d="m20 20-4-4"></path>
		</svg>
	</form>
</div>

<style>
	.search-container {
		margin: 20px auto;
		max-width: 400px;
		width: 100%;
	}

	.search-field {
		position: relative;
	}

	input {
		width: 100%;
		padding: 12px 44px 12px 16px;
		font-size: 16px;
		background: rgba(255, 255, 255, 0.1);
		border: 1px solid rgba(255, 255, 255, 0.2);
		border-radius: 8px;
		color: white;
		outline: none;
		box-sizing: border-box;
		transition:
			border-color 0.2s ease,
			background 0.2s ease;
	}

	input::placeholder {
		color: rgba(255, 255, 255, 0.5);
	}

	input:focus {
		background: rgba(255, 255, 255, 0.15);
		border-color: rgba(255, 255, 255, 0.5);
	}

	.search-icon {
		position: absolute;
		top: 50%;
		right: 14px;
		width: 18px;
		height: 18px;
		color: rgba(255, 255, 255, 0.65);
		transform: translateY(-50%);
		pointer-events: none;
	}
</style>
