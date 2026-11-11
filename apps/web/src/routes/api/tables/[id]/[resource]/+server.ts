import type { RequestHandler } from './$types';
import { apiRequest } from '#lib/server/api';

type ForwardResult = { response: Response; data?: unknown; error?: unknown };

export const POST: RequestHandler = async ({ cookies, fetch, params, request }) => {
	const token = cookies.get('fluxo_session');
	if (!token) return Response.json({ error: 'Entre na sua conta.' }, { status: 401 });
	const body = await request.json();
	const id = Number(params.id);
	if (!['cells', 'rows', 'columns', 'summaries'].includes(params.resource)) return Response.json({ error: 'Endpoint inválido.' }, { status: 404 });
	const response = await forward(fetch, token, id, params.resource, body);
	return response ? proxy(response) : Response.json({ error: 'A API não está disponível.' }, { status: 502 });
};

export const PUT: RequestHandler = async ({ cookies, fetch, params, request }) => {
	const token = cookies.get('fluxo_session');
	if (!token) return Response.json({ error: 'Entre na sua conta.' }, { status: 401 });
	if (params.resource !== 'columns') return Response.json({ error: 'Endpoint inválido.' }, { status: 404 });
	const body = await request.json();
	const response = await apiRequest(fetch, '/api/v1/tables/{table_id}/columns', token, 'put', { params: { path: { table_id: Number(params.id) } }, body }).catch(() => null);
	return response ? proxy(response) : Response.json({ error: 'A API não está disponível.' }, { status: 502 });
};

function forward(fetcher: typeof fetch, token: string, id: number, resource: string, body: any) {
	const params = { path: { table_id: id } };
	if (resource === 'cells') return apiRequest(fetcher, '/api/v1/tables/{table_id}/cells', token, 'put', { params, body });
	if (resource === 'rows') return apiRequest(fetcher, '/api/v1/tables/{table_id}/rows', token, 'post', { params, body });
	if (resource === 'columns') return apiRequest(fetcher, '/api/v1/tables/{table_id}/columns', token, 'post', { params, body });
	if (resource === 'summaries') return apiRequest(fetcher, '/api/v1/tables/{table_id}/summaries', token, 'post', { params, body });
	return Promise.resolve(null);
}

function proxy(result: ForwardResult): Response {
	if (!result.response.ok) return Response.json(result.error ?? { error: 'A API não conseguiu concluir a ação.' }, { status: result.response.status });
	return result.data === undefined ? new Response(null, { status: result.response.status }) : Response.json(result.data, { status: result.response.status });
}
