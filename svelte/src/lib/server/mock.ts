import { env } from '$env/dynamic/private';
import type { MediaCard } from '$lib/server/media';
import type { Suggestion } from '$lib/recommendations';

export const MOCK_MEDIA: MediaCard[] = [
	{
		id: '00000000-0000-0000-0000-000000000001',
		title: 'The Example Movie',
		releaseYear: 2024,
		kind: 'movie',
		posterUrl: null,
		durationMs: 7_200_000
	},
	{
		id: '00000000-0000-0000-0000-000000000002',
		title: 'Another Example',
		releaseYear: 2023,
		kind: 'movie',
		posterUrl: null,
		durationMs: 6_000_000
	}
];

export const MOCK_SUGGESTIONS: Suggestion[] = MOCK_MEDIA.map((item) => ({
	id: item.id,
	title: item.title,
	reason: 'trending'
}));

export function shouldMockBackends(): boolean {
	const flag = env.MOCK_BACKENDS ?? env.MOCK_MEDIA_CATALOG ?? '';
	return flag === '1' || flag === 'true';
}
