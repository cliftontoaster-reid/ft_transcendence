import { env } from '$env/dynamic/private';

const mediaServerBase = (env.MEDIA_SERVER_URL ?? env.PUBLIC_MEDIA_URL ?? '').replace(/\/$/, '');

export type { MediaCard } from '$lib/media';

export function mediaPosterUrl(mediaId: string): string {
	const path = `/media/${encodeURIComponent(mediaId)}/poster`;
	return mediaServerBase ? `${mediaServerBase}${path}` : path;
}

export function mediaVideoUrl(mediaId: string): string {
	const path = `/media/${encodeURIComponent(mediaId)}/video`;
	return mediaServerBase ? `${mediaServerBase}${path}` : path;
}
