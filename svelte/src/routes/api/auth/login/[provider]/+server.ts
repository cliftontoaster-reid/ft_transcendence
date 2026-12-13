import { env } from '$env/dynamic/public';
import type { RequestHandler } from './$types';

const providers = new Set(['discord', 'google']);
const loginFailure = new URL('/login?authError=failed', 'http://localhost');

export const GET: RequestHandler = async ({ params }) => {
	if (!providers.has(params.provider)) {
		return new Response('Not found', { status: 404 });
	}

	const authBase = (env.PUBLIC_API_URL ?? 'http://localhost:8000').replace(/\/$/, '');
	const authUrl = new URL(`${authBase}/auth/login/${params.provider}`);
	authUrl.searchParams.set(
		'redirect_uri',
		env.PUBLIC_AUTH_CALLBACK_URL ?? 'http://localhost:8000/auth/callback'
	);

	try {
		const response = await fetch(authUrl, { redirect: 'manual' });
		const location = response.headers.get('location');
		if (response.status >= 300 && response.status < 400 && location) {
			return new Response(null, { status: 303, headers: { location } });
		}

		console.error('OIDC login initiation failed', {
			provider: params.provider,
			status: response.status
		});
	} catch (cause) {
		console.error('OIDC login service is unavailable', {
			provider: params.provider,
			cause
		});
	}

	return new Response(null, {
		status: 303,
		headers: { location: `${loginFailure.pathname}${loginFailure.search}` }
	});
};
