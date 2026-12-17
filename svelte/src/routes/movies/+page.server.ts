import { getLocale } from '$lib/paraglide/runtime.js';
import { listCatalogMedia } from '$lib/server/media-catalog';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async () => {
	try {
		const items = await listCatalogMedia(getLocale(), 60, 0);
		return { items, error: false };
	} catch (error) {
		console.error('MediaCatalogService.ListMedia failed', error);
		return { items: [], error: true };
	}
};
