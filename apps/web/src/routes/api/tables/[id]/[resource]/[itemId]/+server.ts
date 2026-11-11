import type { RequestHandler } from './$types';
import { apiRequest } from '#lib/server/api';

export const DELETE: RequestHandler = async ({ cookies, fetch, params }) => {
	const token = cookies.get('fluxo_session');
	if (!token) return Response.json({ error: 'Entre na sua conta.' }, { status: 401 });
	const path = params.resource === 'rows' ? '/api/v1/tables/{table_id}/rows/{id}' : params.resource === 'columns' ? '/api/v1/tables/{table_id}/columns/{id}' : null;
	if (!path) return Response.json({ error: 'Endpoint inválido.' }, { status: 404 });
	const response = await apiRequest(fetch, path, token, 'delete', { params: { path: { table_id: Number(params.id), id: Number(params.itemId) } } }).catch(() => null);
	if (!response) return Response.json({ error: 'A API não está disponível.' }, { status: 502 });
	if (!response.response.ok) return Response.json(response.error ?? { error: 'A API não conseguiu concluir a ação.' }, { status: response.response.status });
	return response.data === undefined ? new Response(null, { status: response.response.status }) : Response.json(response.data, { status: response.response.status });
};
