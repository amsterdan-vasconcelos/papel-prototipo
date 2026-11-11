import { fail, redirect, type RequestEvent } from '@sveltejs/kit';
import { apiRequest, errorMessage } from '#lib/server/api';
import { slugify } from '#lib/features/workspace/domain/slug';
import { applyMutation } from './workspace-actions/mutations';

export async function mutateWorkspace(event: RequestEvent) {
	const form = await event.request.formData();
	const token = event.cookies.get('fluxo_session');
	const workspaceId = Number(form.get('workspace_id'));
	const entryId = Number(form.get('entry_id'));
	const name = String(form.get('name') || '').trim();
	const folderId = asId(form.get('folder_id'));
	const parentId = asId(form.get('parent_id'));
	const operation = String(form.get('operation') || '');
	if (!token || !workspaceId) return fail(400, { message: 'Workspace inválido.' });
	const content = await documentContent(event, operation, entryId, token);
	if (content === null && operation === 'rename_document') return fail(400, { message: 'Não foi possível carregar o documento.' });
	const result = await applyMutation(event.fetch, token, operation, workspaceId, entryId, name, folderId, parentId, content);
	if (!result?.response.ok) return fail(400, { message: result ? await errorMessage(result, 'Não foi possível salvar a alteração.') : 'Operação inválida ou API indisponível.' });
	const workspace = event.params.workspace || '';
	const destination = destinationFor(operation, workspace, name, event.url.pathname);
	redirect(303, destination);
}

async function documentContent(event: RequestEvent, operation: string, id: number, token: string) {
	if (operation !== 'rename_document') return '';
	const result = await apiRequest(event.fetch, '/api/v1/documents/{id}', token, 'get', { params: { path: { id } } }).catch(() => null);
	return result?.response.ok && result.data ? result.data.content : null;
}

function destinationFor(operation: string, workspace: string, name: string, current: string) {
	if (operation === 'delete_workspace') return '/workspaces';
	if (['delete_folder', 'delete_table', 'delete_document'].includes(operation)) return `/workspaces/${workspace}`;
	if (['create_table', 'create_document', 'rename_table', 'rename_document'].includes(operation)) return `/workspaces/${workspace}/${slugify(name)}`;
	return current;
}

function asId(value: FormDataEntryValue | null): number | null {
	const parsed = Number(value);
	return value && Number.isInteger(parsed) && parsed > 0 ? parsed : null;
}
