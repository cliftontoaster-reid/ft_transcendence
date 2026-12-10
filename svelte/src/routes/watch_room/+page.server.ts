import { error } from '@sveltejs/kit';
import { Code, ConnectError } from '@connectrpc/connect';
import { playbackClient } from '$lib/server/grpc';
import { isUuid, uuidToBytes } from '$lib/uuid';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ url }) => {
	const mediaId = url.searchParams.get('media');
	if (!mediaId) return { playback: null };
	if (!isUuid(mediaId)) error(404, 'Media not found');

	try {
		const { playback } = await playbackClient.getPlayback({
			mediaId: { value: { value: uuidToBytes(mediaId) } }
		});
		if (!playback) error(404, 'Media not found');

		return {
			playback: {
				mediaId,
				fileUrl: playback.fileUrl,
				title: playback.title,
				posterUrl: playback.posterUrl,
				durationMs: Number(playback.durationMs)
			}
		};
	} catch (e) {
		if (e instanceof ConnectError) {
			if (e.code === Code.NotFound) error(404, 'Media not found');
			if (e.code === Code.InvalidArgument) error(400, 'Invalid media id');
			if (e.code === Code.FailedPrecondition) error(409, 'Media is not playable');
			console.error('PlaybackService.GetPlayback failed', e);
			error(502, 'Playback service unavailable');
		}
		throw e;
	}
};
