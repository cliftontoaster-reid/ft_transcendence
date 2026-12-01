import { serveProfileImage } from '$lib/server/profile-image';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = ({ params }) =>
	serveProfileImage('banner', params.userId, params.filename);
