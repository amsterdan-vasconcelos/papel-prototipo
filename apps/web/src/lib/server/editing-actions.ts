import { fail, type Action } from '@sveltejs/kit';
import { apiRequest, errorMessage } from './api';
import { slugify } from '#lib/features/workspace/domain/slug';

async function entry(fetch: typeof globalThis.fetch, token: string, workspaceSlug?: string, entrySlug?: string) {
	const list = await apiRequest(fetch, '/api/v1/workspaces', token, 'get', {});
	const workspace = list.data?.find((item) => slugify(item.name) === workspaceSlug);
	if (!workspace) return null;
	const result = await apiRequest(fetch, '/api/v1/workspaces/{workspace_id}', token, 'get', { params: { path: { workspace_id: workspace.id } } });
	const overview = result.data;
	const table = overview?.tables.find((item) => slugify(item.name) === entrySlug);
	const doc = overview?.documents.find((item) => slugify(item.name) === entrySlug);
	return table ? { kind: 'table' as const, id: table.id, name: table.name } : doc ? { kind: 'document' as const, id: doc.id, name: doc.name } : null;
}

export const editingAction: Action = async ({ fetch, cookies, params, request }) => {
	const token = cookies.get('fluxo_session') ?? '';
	const target = await entry(fetch, token, params.workspace, params.entry);
	if (!target) return fail(404, { editError: 'Arquivo não encontrado.' });
	const { kind, id } = target;
	const operation = String((await request.formData()).get('operation') ?? '');
	const path = { path: { kind, id } };
	const result = operation === 'renew'
		? await apiRequest(fetch, '/api/v1/editing/{kind}/{id}/renew', token, 'post', { params: path })
		: operation === 'interrupt'
			? await apiRequest(fetch, '/api/v1/editing/{kind}/{id}/interrupt', token, 'post', { params: path })
			: operation === 'release'
				? await apiRequest(fetch, '/api/v1/editing/{kind}/{id}', token, 'delete', { params: path })
				: await apiRequest(fetch, '/api/v1/editing/{kind}/{id}', token, 'post', { params: path });
	if (!result.response.ok) return fail(result.response.status, { editError: await errorMessage(result.response, 'Não foi possível alterar o modo de edição.') });
	return { editSuccess: operation };
};

export const saveDocumentAction: Action = async ({ fetch, cookies, params, request }) => {
	const target = await entry(fetch, cookies.get('fluxo_session') ?? '', params.workspace, params.entry);
	if (!target || target.kind !== 'document') return fail(404, { editError: 'Documento não encontrado.' });
	const content = String((await request.formData()).get('content') ?? '');
	const result = await apiRequest(fetch, '/api/v1/documents/{id}', cookies.get('fluxo_session'), 'put', { params: { path: { id: target.id } }, body: { name: target.name, content } });
	if (!result.response.ok) return fail(result.response.status, { editError: await errorMessage(result.response, 'Não foi possível salvar o documento.') });
	return { saveSuccess: true };
};
