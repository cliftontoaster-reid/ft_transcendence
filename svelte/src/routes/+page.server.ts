import { getLocale } from '$lib/paraglide/runtime.js';
import { getCatalogMedia, listCatalogMedia, searchCatalogMedia } from '$lib/server/media-catalog';
import { recommendationClient } from '$lib/server/grpc';
import { toSuggestion } from '$lib/recommendations';
import { uuidToBytes } from '$lib/uuid';
import type { PageServerLoad } from './$types';
import type { MediaCard } from '$lib/server/media';

const LIMIT = 24;

async function resolveSuggestions(
	items: { id: string; title: string; reason: string }[],
	locale: string
): Promise<MediaCard[]> {
	const cards = await Promise.all(
		items.map(async (item) => {
			try {
				const media = await getCatalogMedia(locale, uuidToBytes(item.id));
				if (media) return media;
			} catch {
				// fall back to a minimal card
			}
			return {
				id: item.id,
				title: item.title,
				releaseYear: null,
				kind: 'movie',
				posterUrl: null,
				durationMs: null
			} satisfies MediaCard;
		})
	);
	// de-dupe by id while preserving order
	const seen = new Set<string>();
	return cards.filter((c) => {
		if (!c.id || seen.has(c.id)) return false;
		seen.add(c.id);
		return true;
	});
}

export const load: PageServerLoad = async ({ locals, url }) => {
	const q = (url.searchParams.get('q') ?? '').trim();
	const locale = getLocale();

	const trendingPromise = recommendationClient
		.getTrending({ limit: LIMIT })
		.then((response) => response.items.map(toSuggestion))
		.catch((error) => {
			console.error('RecommendationService.GetTrending failed', error);
			return null;
		});

	const forYouPromise = locals.userId
		? recommendationClient
				.getForUser({
					userId: { value: uuidToBytes(locals.userId) },
					limit: LIMIT
				})
				.then((response) => response.items.map(toSuggestion))
				.catch((error) => {
					console.error('RecommendationService.GetForUser failed', error);
					return null;
				})
		: Promise.resolve([]);

	const libraryPromise = q
		? searchCatalogMedia(locale, q, LIMIT).catch((error) => {
				console.error('MediaCatalogService.SearchMedia failed', error);
				return null;
			})
		: listCatalogMedia(locale, LIMIT, 0).catch((error) => {
				console.error('MediaCatalogService.ListMedia failed', error);
				return null;
			});

	const library = await libraryPromise;

	// Recommendations must never block the library. Cap wait so the page stays responsive.
	const withTimeout = async <T>(p: Promise<T>, ms: number): Promise<T | null> => {
		let t: ReturnType<typeof setTimeout>;
		return await Promise.race([
			p,
			new Promise<null>((resolve) => {
				t = setTimeout(() => resolve(null), ms);
			})
		]).finally(() => clearTimeout(t));
	};

	const [trendingRaw, forYouRaw] = await Promise.all([
		withTimeout(trendingPromise, 2500),
		withTimeout(forYouPromise, 2500)
	]);

	const [trending, forYou] = await Promise.all([
		trendingRaw ? resolveSuggestions(trendingRaw, locale).catch(() => null) : Promise.resolve(null),
		forYouRaw ? resolveSuggestions(forYouRaw, locale).catch(() => null) : Promise.resolve(null)
	]);

	return {
		q,
		library: library ?? [],
		libraryError: library === null,
		trending: trending ?? [],
		forYou: forYou ?? [],
		trendingError: trending === null,
		forYouError: forYou === null
	};
};
