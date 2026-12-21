import { Code, ConnectError } from '@connectrpc/connect';
import { error, json } from '@sveltejs/kit';
import { userClient } from '$lib/server/grpc';
import { toProfile } from '$lib/server/profile';
import { isUuid, uuidToBytes } from '$lib/uuid';
import type { RequestHandler } from './$types';

function handleServiceError(operation: string, cause: unknown): never {
	if (cause instanceof ConnectError) {
		if (cause.code === Code.NotFound) error(404, 'User not found');
		if (cause.code === Code.AlreadyExists) error(409, cause.rawMessage);
		if (cause.code === Code.InvalidArgument) error(400, cause.rawMessage);
		if (cause.code === Code.PermissionDenied) error(403, 'Not allowed');
		console.error(`UserService.${operation} failed`, cause);
		error(502, 'User service unavailable');
	}
	throw cause;
}

export const GET: RequestHandler = async ({ locals }) => {
	if (!locals.userId) error(401, 'Not authenticated');

	try {
		const { friends, incomingRequests, outgoingRequests } = await userClient.getFriendList(
			{ userId: { value: { value: uuidToBytes(locals.userId) } } },
			{ headers: { 'user-id': locals.userId } }
		);
		return json({
			friends: friends.map(toProfile),
			incomingRequests: incomingRequests.map(toProfile),
			outgoingRequests: outgoingRequests.map(toProfile)
		});
	} catch (cause) {
		handleServiceError('GetFriendList', cause);
	}
};

export const POST: RequestHandler = async ({ request, locals }) => {
	if (!locals.userId) error(401, 'Not authenticated');

	const body: unknown = await request.json().catch(() => undefined);
	if (
		typeof body !== 'object' ||
		body === null ||
		!('username' in body) ||
		typeof body.username !== 'string'
	) {
		error(400, 'A username is required');
	}
	const username = body.username.trim();
	if (!username || username.length > 64) error(400, 'A valid username is required');

	try {
		const { friend } = await userClient.addFriend(
			{ username },
			{ headers: { 'user-id': locals.userId } }
		);
		if (!friend) error(502, 'User service returned no friend profile');
		return json({ friend: toProfile(friend) }, { status: 201 });
	} catch (cause) {
		handleServiceError('AddFriend', cause);
	}
};

export const DELETE: RequestHandler = async ({ request, locals }) => {
	if (!locals.userId) error(401, 'Not authenticated');

	const body: unknown = await request.json().catch(() => undefined);
	if (
		typeof body !== 'object' ||
		body === null ||
		!('friendId' in body) ||
		typeof body.friendId !== 'string' ||
		!isUuid(body.friendId)
	) {
		error(400, 'A valid friendId is required');
	}

	try {
		await userClient.removeFriend(
			{ friendId: { value: { value: uuidToBytes(body.friendId) } } },
			{ headers: { 'user-id': locals.userId } }
		);
		return new Response(null, { status: 204 });
	} catch (cause) {
		handleServiceError('RemoveFriend', cause);
	}
};
