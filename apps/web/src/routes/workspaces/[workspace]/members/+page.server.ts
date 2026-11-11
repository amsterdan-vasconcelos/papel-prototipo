import { error, fail, redirect, type Actions } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
import { apiRequest, errorMessage } from '#lib/server/api';
import { slugify } from '#lib/features/workspace/domain/slug';
import type { WorkspaceMember } from '#lib/features/workspace/domain/models';
import { setError, superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { invitationSchema } from '#lib/features/workspace/domain/forms';

const invitationAdapter = zod4(invitationSchema);

export const load: PageServerLoad = async ({ cookies, fetch, parent, locals }) => {
	const { overview } = await parent();
	if (!overview) error(404, 'Workspace não encontrado.');
	const response = await apiRequest(fetch, '/api/v1/workspaces/{workspace_id}/members', cookies.get('fluxo_session'), 'get', { params: { path: { workspace_id: overview.workspace.id } } }).catch(() => null);
	const inviteForm = await superValidate(invitationAdapter);
	if (!response?.response.ok || !response.data) return { overview, members: [] as WorkspaceMember[], error: 'Não foi possível carregar os membros.', inviteForm };
	return { overview, members: response.data, error: '', viewerId: locals.user?.id ?? '', inviteForm };
};

export const actions: Actions = {
	invite: async (event) => invite(event),
	role: async (event) => run(event, 'role'),
	remove: async (event) => run(event, 'remove'),
	transfer: async (event) => run(event, 'transfer')
};

async function invite(event: Parameters<Actions['invite']>[0]) {
	const form = await superValidate(event.request, invitationAdapter);
	if (!form.valid) return fail(400, { inviteForm: form });
	const token = event.cookies.get('fluxo_session');
	const list = await apiRequest(event.fetch, '/api/v1/workspaces', token, 'get', {}).catch(() => null);
	if (!list?.response.ok) return formError(form, 'Não foi possível validar o workspace.');
	const workspaces = list.data ?? [];
	const workspace = workspaces.find((item) => slugify(item.name) === event.params.workspace);
	if (!workspace) return formError(form, 'Workspace não encontrado.');
	const response = await apiRequest(event.fetch, '/api/v1/workspaces/{workspace_id}/invitations', token, 'post', { params: { path: { workspace_id: workspace.id } }, body: { email: form.data.email } }).catch(() => null);
	if (!response?.response.ok) return formError(form, response ? await errorMessage(response, 'Não foi possível enviar o convite.') : 'A API não está disponível.');
	form.message = 'Convite enviado como viewer.';
	return { inviteForm: form };
}

function formError<T extends Record<string, unknown>>(form: Awaited<ReturnType<typeof superValidate<T>>>, text: string) {
	return fail(400, { inviteForm: setError(form, '', text).data.form });
}

async function run(event: Parameters<Actions['invite']>[0], operation: string) {
	const form = await event.request.formData();
	const token = event.cookies.get('fluxo_session');
	const list = await apiRequest(event.fetch, '/api/v1/workspaces', token, 'get', {}).catch(() => null);
	if (!list?.response.ok) return fail(502, { message: 'Não foi possível validar o workspace.' });
	const workspaces = list.data ?? [];
	const workspace = workspaces.find((item) => slugify(item.name) === event.params.workspace);
	if (!workspace) return fail(404, { message: 'Workspace não encontrado.' });
	const workspaceId = workspace.id;
	const userId = String(form.get('user_id') || '');
	const email = String(form.get('email') || '').trim();
	const role = String(form.get('role') || '');
	const valid = operation === 'invite' ? !!email : !!userId;
	if (!valid || (operation === 'role' && !['editor', 'viewer'].includes(role))) return fail(400, { message: 'Confira os dados informados.' });
	const response = await memberMutation(event.fetch, token, operation, workspaceId, userId, role).catch(() => null);
	if (!response?.response.ok) return fail(400, { message: response ? await errorMessage(response, 'Não foi possível salvar a alteração.') : 'A API não está disponível.' });
	if (operation === 'transfer') redirect(303, `/workspaces/${slugify(workspace.name)}`);
	return { success: true, message: operation === 'invite' ? 'Convite enviado como viewer.' : 'Alteração salva.' };
}

function memberMutation(fetcher: typeof fetch, token: string | undefined, operation: string, workspaceId: number, userId: string, role: string) {
	if (operation === 'role') return apiRequest(fetcher, '/api/v1/workspaces/{workspace_id}/members/{user_id}', token, 'put', { params: { path: { workspace_id: workspaceId, user_id: userId } }, body: { role } });
	if (operation === 'remove') return apiRequest(fetcher, '/api/v1/workspaces/{workspace_id}/members/{user_id}', token, 'delete', { params: { path: { workspace_id: workspaceId, user_id: userId } } });
	return apiRequest(fetcher, '/api/v1/workspaces/{workspace_id}/transfer-ownership', token, 'post', { params: { path: { workspace_id: workspaceId } }, body: { user_id: userId } });
}
