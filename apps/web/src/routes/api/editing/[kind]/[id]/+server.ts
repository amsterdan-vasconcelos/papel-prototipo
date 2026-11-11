import { json } from '@sveltejs/kit';
import type { RequestHandler } from './$types';
import { apiRequest } from '#lib/server/api';

export const GET: RequestHandler = async ({ fetch, cookies, params }) => {
	if (!['table', 'document'].includes(params.kind) || !/^\d+$/.test(params.id)) return json({ error: 'Arquivo inválido.' }, { status: 400 });
	const response = await apiRequest(fetch, '/api/v1/editing/{kind}/{id}', cookies.get('fluxo_session'), 'get', { params: { path: { kind: params.kind, id: Number(params.id) } } });
	return json(response.data ?? { error: 'Não foi possível consultar a edição.' }, { status: response.response.status });
};
