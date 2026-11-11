import { error } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';
import { apiRequest, errorMessage } from '#lib/server/api';
import { slugify } from '#lib/features/workspace/domain/slug';
import { mutateWorkspace } from '#lib/server/workspace-actions';
import { editingAction, saveDocumentAction } from '#lib/server/editing-actions';
import type { TableColumn } from '#lib/features/workspace/domain/models';
import { markdownToHtml } from '#lib/features/document/domain/markdown';

function parseFilters(params: URLSearchParams, columns: TableColumn[]): Record<string, string> {
	const result: Record<string, string> = {};
	const names = params.getAll('filter');
	const values = params.getAll('option');
	for (const [index, name] of names.entries()) {
		const [columnName, legacyValue] = name.split(/:(.*)/s, 2);
		const requestedName = values[index] === undefined ? columnName : name;
		const column = columns.find((item) => item.name.toLowerCase() === requestedName.toLowerCase());
		const value = values[index] ?? legacyValue;
		if (column && value !== undefined) result[String(column.id)] = value;
	}
	return result;
}

export const load: PageServerLoad = async ({ fetch, parent, params, cookies, url }) => {
	const { overview, user } = await parent();
	if (!overview) error(404, 'Workspace não encontrado.');
	const table = overview.tables.find((item) => slugify(item.name) === params.entry);
	const document = overview.documents.find((item) => slugify(item.name) === params.entry);
	const token = cookies.get('fluxo_session')!;
	const isOwner = overview.workspace.owner_id === user?.id;
	const members = isOwner ? null : await apiRequest(fetch, '/api/v1/workspaces/{workspace_id}/members', token, 'get', { params: { path: { workspace_id: overview.workspace.id } } });
	const canEdit = Boolean(isOwner || members?.data?.some((member) => member.user.id === user?.id && member.role === 'editor'));
	if (table) {
		const editing = await apiRequest(fetch, '/api/v1/editing/{kind}/{id}', token, 'get', { params: { path: { kind: 'table', id: table.id } } });
		if (!editing.response.ok || !editing.data) error(502, 'Não foi possível consultar o modo de edição.');
		const response = await apiRequest(fetch, '/api/v1/tables/{table_id}', token, 'get', {
			params: { path: { table_id: table.id }, query: {
				sort: url.searchParams.get('sort') ?? undefined,
				direction: url.searchParams.get('direction') ?? undefined,
				filter: url.searchParams.getAll('filter'), option: url.searchParams.getAll('option')
			} }
		});
		if (!response.response.ok || !response.data) error(response.response.status === 400 ? 400 : 502, await errorMessage(response, 'Não foi possível carregar a tabela.'));
		const direction = url.searchParams.get('direction');
		const sortDirection: 'asc' | 'desc' | null = direction === 'asc' || direction === 'desc' ? direction : null;
		const snapshot = response.data;
		const sortName = url.searchParams.get('sort');
		const sortColumnId = snapshot.columns.find((column) => column.name.toLowerCase() === sortName?.toLowerCase())?.id ?? null;
		return { kind: 'table' as const, item: table, snapshot, editing: editing.data, isOwner, canEdit, view: { sortColumnId, sortDirection, filters: parseFilters(url.searchParams, snapshot.columns) } };
	}
	if (document) {
		const editing = await apiRequest(fetch, '/api/v1/editing/{kind}/{id}', token, 'get', { params: { path: { kind: 'document', id: document.id } } });
		if (!editing.response.ok || !editing.data) error(502, 'Não foi possível consultar o modo de edição.');
		const response = await apiRequest(fetch, '/api/v1/documents/{id}', token, 'get', { params: { path: { id: document.id } } });
		if (!response.response.ok || !response.data) error(502, 'Não foi possível carregar o documento.');
		return { kind: 'document' as const, item: { ...response.data, content: editing.data.is_current_user_editing ? response.data.content : '' }, hasContent: Boolean(response.data.content), html: markdownToHtml(response.data.content), editing: editing.data, isOwner, canEdit };
	}
	error(404, 'Item não encontrado neste workspace.');
};

export const actions: Actions = { mutate: mutateWorkspace, editMode: editingAction, saveDocument: saveDocumentAction };
