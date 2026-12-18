import { env } from '$env/dynamic/private';
import { mediaCatalogClient } from '$lib/server/grpc';
import { mediaPosterUrl, type MediaCard } from '$lib/server/media';
import { bytesToUuid } from '$lib/uuid';

type ProtoCard = {
	id?: { value?: Uint8Array };
	title?: string;
	releaseYear?: number;
	kind?: string;
	posterUrl?: string;
	durationMs?: bigint | number;
};

const MOCK_MEDIA: MediaCard[] = [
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

function useMockMediaCatalog(): boolean {
	return env.MOCK_MEDIA_CATALOG === '1' || env.MOCK_MEDIA_CATALOG === 'true';
}

export function toMediaCard(card: ProtoCard): MediaCard {
	const id = bytesToUuid(card.id?.value ?? new Uint8Array());
	const posterPath = (card.posterUrl ?? '').trim();
	return {
		id,
		title: (card.title ?? '').trim() || 'Untitled',
		releaseYear: card.releaseYear && card.releaseYear > 0 ? card.releaseYear : null,
		kind: card.kind ?? 'movie',
		posterUrl: posterPath ? mediaPosterUrl(id) : null,
		durationMs: card.durationMs ? Number(card.durationMs) : null
	};
}

export async function listCatalogMedia(locale: string, limit = 24, offset = 0): Promise<MediaCard[]> {
	if (useMockMediaCatalog()) return MOCK_MEDIA.slice(offset, offset + limit);
	const res = await mediaCatalogClient.listMedia({ limit, offset, locale });
	return res.items.map(toMediaCard);
}

export async function searchCatalogMedia(
	locale: string,
	query: string,
	limit = 24
): Promise<MediaCard[]> {
	if (useMockMediaCatalog()) {
		const q = query.trim().toLowerCase();
		const items = q ? MOCK_MEDIA.filter((item) => item.title.toLowerCase().includes(q)) : MOCK_MEDIA;
		return items.slice(0, limit);
	}
	const res = await mediaCatalogClient.searchMedia({ query, limit, locale });
	return res.items.map(toMediaCard);
}

export async function getCatalogMedia(locale: string, idBytes: Uint8Array) {
	if (useMockMediaCatalog()) {
		const id = bytesToUuid(idBytes);
		return MOCK_MEDIA.find((item) => item.id === id) ?? null;
	}
	const res = await mediaCatalogClient.getMedia({ id: { value: idBytes }, locale });
	return res.item ? toMediaCard(res.item) : null;
}
