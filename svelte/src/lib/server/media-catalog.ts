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
	const res = await mediaCatalogClient.listMedia({ limit, offset, locale });
	return res.items.map(toMediaCard);
}

export async function searchCatalogMedia(
	locale: string,
	query: string,
	limit = 24
): Promise<MediaCard[]> {
	const res = await mediaCatalogClient.searchMedia({ query, limit, locale });
	return res.items.map(toMediaCard);
}

export async function getCatalogMedia(locale: string, idBytes: Uint8Array) {
	const res = await mediaCatalogClient.getMedia({ id: { value: idBytes }, locale });
	return res.item ? toMediaCard(res.item) : null;
}
