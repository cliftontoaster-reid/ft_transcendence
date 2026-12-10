import { error, json } from '@sveltejs/kit';
import { Code, ConnectError } from '@connectrpc/connect';
import { recommendationClient } from '$lib/server/grpc';
import { isUuid, uuidToBytes } from '$lib/uuid';
import type { RequestHandler } from './$types';

type WatchBody = {
	mediaId?: unknown;
	positionMs?: unknown;
	durationMs?: unknown;
};

function nonnegativeInteger(value: unknown): number | null {
	if (typeof value !== 'number' || !Number.isFinite(value) || value < 0) return null;
	return Math.floor(Math.min(value, Number.MAX_SAFE_INTEGER));
}

/** POST /api/watch, recorded only after the video emits a real play event. */
export const POST: RequestHandler = async ({ locals, request }) => {
	if (!locals.userId) error(401, 'Not authenticated');

	const body = (await request.json().catch(() => null)) as WatchBody | null;
	if (!body || typeof body.mediaId !== 'string' || !isUuid(body.mediaId)) {
		return json({ message: 'mediaId must be a UUID' }, { status: 400 });
	}

	const positionMs = nonnegativeInteger(body.positionMs ?? 0);
	const durationMs = nonnegativeInteger(body.durationMs ?? 0);
	if (positionMs === null || durationMs === null) {
		return json({ message: 'positions and durations must be non-negative numbers' }, { status: 400 });
	}

	try {
		await recommendationClient.recordWatch({
			userId: { value: uuidToBytes(locals.userId) },
			profileId: locals.profileId ? { value: uuidToBytes(locals.profileId) } : undefined,
			mediaId: { value: uuidToBytes(body.mediaId) },
			positionMs: BigInt(positionMs),
			durationMs: BigInt(durationMs)
		});
		return json({ ok: true });
	} catch (cause) {
		if (cause instanceof ConnectError) {
			if (cause.code === Code.InvalidArgument) {
				return json({ message: cause.rawMessage }, { status: 400 });
			}
			if (cause.code === Code.PermissionDenied) {
				error(403, 'Profile does not belong to this user');
			}
			if (cause.code === Code.NotFound) {
				error(404, 'Viewer profile not found');
			}
			console.error('RecommendationService.RecordWatch failed', cause);
			error(502, 'Recommendation service unavailable');
		}
		throw cause;
	}
};
