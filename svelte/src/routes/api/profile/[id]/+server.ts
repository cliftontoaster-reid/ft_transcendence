import { Code, ConnectError } from '@connectrpc/connect';
import { error, json } from '@sveltejs/kit';
import { toProfile } from '$lib/server/profile';
import { userClient } from '$lib/server/grpc';
import { isUuid, uuidToBytes } from '$lib/uuid';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ locals, params }) => {
	if (!locals.userId) error(401, 'Not authenticated');
	if (!isUuid(params.id)) error(400, 'A valid user id is required');

	try {
		const { user } = await userClient.getProfile({
			userId: { value: { value: uuidToBytes(params.id) } }
		});
		if (!user) error(404, 'User not found');
		return json({ profile: toProfile(user) });
	} catch (cause) {
		if (cause instanceof ConnectError) {
			if (cause.code === Code.NotFound) error(404, 'User not found');
			if (cause.code === Code.InvalidArgument) error(400, 'A valid user id is required');
			console.error('UserService.GetProfile failed', cause);
			error(502, 'User service unavailable');
		}
		throw cause;
	}
};
