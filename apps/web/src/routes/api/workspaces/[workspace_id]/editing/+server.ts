import { json } from '@sveltejs/kit';
import type { RequestHandler } from './$types';
import { apiRequest } from '#lib/server/api';

export const GET: RequestHandler = async ({ fetch, cookies, params }) => {
	if (!/^\d+$/.test(params.workspace_id)) return json({ error: 'Workspace inválido.' }, { status: 400 });
	const response = await apiRequest(fetch, '/api/v1/workspaces/{workspace_id}/editing', cookies.get('fluxo_session'), 'get', { params: { path: { workspace_id: Number(params.workspace_id) } } });
	return json(response.data ?? { error: 'Não foi possível consultar os arquivos em edição.' }, { status: response.response.status });
};
