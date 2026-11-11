import type { RequestHandler } from './$types';

export const POST: RequestHandler = async ({ cookies, request, url }) => {
	const form = await request.formData();
	const current = cookies.get('fluxo-theme') === 'dark' ? 'dark' : 'light';
	const theme = current === 'dark' ? 'light' : 'dark';
	cookies.set('fluxo-theme', theme, { path: '/', maxAge: 31_536_000, sameSite: 'lax', httpOnly: true, secure: url.protocol === 'https:' });
	if (request.headers.get('accept')?.includes('application/json')) return Response.json({ theme });
	const target = String(form.get('return_to') || '/');
	const path = target.startsWith('/') && !target.startsWith('//') ? target : '/';
	return new Response(null, { status: 303, headers: { location: path } });
};
