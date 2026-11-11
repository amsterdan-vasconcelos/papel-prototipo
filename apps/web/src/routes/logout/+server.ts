import type { RequestHandler } from './$types';
import { apiRequest } from '#lib/server/api';

export const POST: RequestHandler = async ({ cookies, fetch }) => {
	const token = cookies.get('fluxo_session');
	if (token) await apiRequest(fetch, '/api/v1/auth/logout', token, 'post', {}).catch(() => null);
	cookies.delete('fluxo_session', { path: '/' });
	return new Response(null, { status: 303, headers: { location: '/' } });
};
