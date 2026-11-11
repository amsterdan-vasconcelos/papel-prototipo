import { redirect } from '@sveltejs/kit';
import type { Handle } from '@sveltejs/kit/hooks';
import { apiRequest } from '#lib/server/api';

export const handle: Handle = async ({ event, resolve }) => {
	const protectedRoute = event.url.pathname === '/workspaces' || event.url.pathname.startsWith('/workspaces/');
	if (!protectedRoute) return resolve(event);

	const token = event.cookies.get('fluxo_session');
	if (!token) redirect(303, `/login?returnTo=${encodeURIComponent(event.url.pathname)}`);
	const response = await apiRequest(event.fetch, '/api/v1/auth/me', token, 'get', {}).catch(() => null);
	if (!response?.response.ok) {
		event.cookies.delete('fluxo_session', { path: '/' });
		redirect(303, `/login?returnTo=${encodeURIComponent(event.url.pathname)}`);
	}
	event.locals.user = response.data;
	return resolve(event);
};
