import { Code, ConnectError } from '@connectrpc/connect';
import { error, json } from '@sveltejs/kit';
import { userClient } from '$lib/server/grpc';
import { isUuid, uuidToBytes } from '$lib/uuid';
import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ request, locals }) => {
	if (!locals.userId) error(401, 'Not authenticated');

	const body: unknown = await request.json().catch(() => undefined);
	if (
		typeof body !== 'object' ||
		body === null ||
		!('requesterId' in body) ||
		typeof body.requesterId !== 'string' ||
		!isUuid(body.requesterId) ||
		!('accept' in body) ||
		typeof body.accept !== 'boolean'
	) {
		error(400, 'A valid requesterId and accept value are required');
	}

	try {
		await userClient.respondFriendRequest(
			{
				requesterId: { value: { value: uuidToBytes(body.requesterId) } },
				accept: body.accept
			},
			{ headers: { 'user-id': locals.userId } }
		);
		return json({ success: true });
	} catch (cause) {
		if (cause instanceof ConnectError) {
			if (cause.code === Code.NotFound) error(404, 'Friend request not found');
			if (cause.code === Code.InvalidArgument) error(400, cause.rawMessage);
			if (cause.code === Code.PermissionDenied) error(403, 'Not allowed');
			console.error('UserService.RespondFriendRequest failed', cause);
			error(502, 'User service unavailable');
		}
		throw cause;
	}
};
