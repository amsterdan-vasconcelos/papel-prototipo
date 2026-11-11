import { error } from '@sveltejs/kit';
import type { LayoutServerLoad } from './$types';
import { apiRequest } from '#lib/server/api';
import { slugify } from '#lib/features/workspace/domain/slug';

export const load: LayoutServerLoad = async ({ cookies, fetch, params, locals }) => {
	if (!locals.user) error(401, 'Entre na sua conta.');
	const token = cookies.get('fluxo_session')!;
	const list = await apiRequest(fetch, '/api/v1/workspaces', token, 'get', {});
	if (!list.response.ok || !list.data) error(502, 'Não foi possível carregar seus workspaces.');
	const workspaces = list.data ?? [];
	const workspace = workspaces.find((item) => slugify(item.name) === params.workspace);
	if (!workspace) error(404, 'Workspace não encontrado.');
	const response = await apiRequest(fetch, '/api/v1/workspaces/{workspace_id}', token, 'get', { params: { path: { workspace_id: workspace.id } } });
	if (!response.response.ok || !response.data) error(502, 'Não foi possível abrir este workspace.');
	return { overview: response.data, workspaces, workspaceSlug: params.workspace, user: locals.user };
};
