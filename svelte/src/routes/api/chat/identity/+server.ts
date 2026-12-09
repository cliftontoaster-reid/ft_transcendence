import { Code, ConnectError } from '@connectrpc/connect';
import { error, json } from '@sveltejs/kit';
import { userClient } from '$lib/server/grpc';
import { uuidToBytes } from '$lib/uuid';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals }) => {
	if (!locals.userId) error(401, 'Not authenticated');

	try {
		const { user } = await userClient.getProfile({
			userId: { value: { value: uuidToBytes(locals.userId) } }
		});
		if (!user) error(404, 'User not found');
		return json({
			userId: locals.userId,
			displayName: user.displayName,
			username: user.username
		});
	} catch (cause) {
		if (cause instanceof ConnectError) {
			if (cause.code === Code.NotFound) error(404, 'User not found');
			console.error('UserService.GetProfile for chat identity failed', cause);
			error(502, 'User service unavailable');
		}
		throw cause;
	}
};
