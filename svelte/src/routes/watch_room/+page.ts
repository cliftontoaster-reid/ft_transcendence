import { error } from '@sveltejs/kit';
import { isUuid } from '$lib/uuid';
import type { PageLoad } from './$types';

export type WatchMedia = {
	id: string;
	title: string;
	src: string;
	poster: string;
};

export const load: PageLoad = async ({ url, fetch }) => {
	const mediaId = url.searchParams.get('media');
	if (!mediaId) {
		// No media selected: keep page usable but show nothing to play.
		return { film: null as WatchMedia | null };
	}
	if (!isUuid(mediaId)) error(400, 'Invalid media id');

	const res = await fetch(`/api/media/${encodeURIComponent(mediaId)}`);
	if (res.status === 404) error(404, 'Media not found');
	if (!res.ok) error(502, 'Failed to load media');

	const film = (await res.json()) as WatchMedia;
	return { film };
};
