import { json, error } from '@sveltejs/kit';
import { getLocale } from '$lib/paraglide/runtime.js';
import { getCatalogMedia } from '$lib/server/media-catalog';
import { mediaVideoUrl } from '$lib/server/media';
import { isUuid, uuidToBytes } from '$lib/uuid';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ params }) => {
	if (!isUuid(params.id)) error(400, 'Invalid media id');
	try {
		const item = await getCatalogMedia(getLocale(), uuidToBytes(params.id));
		if (!item) error(404, 'Media not found');
		return json({
			id: item.id,
			title: item.title,
			src: mediaVideoUrl(item.id),
			poster: item.posterUrl ?? ''
		});
	} catch (e) {
		if (e && typeof e === 'object' && 'status' in e) throw e;
		console.error('getCatalogMedia failed', e);
		error(502, 'Failed to load media');
	}
};
