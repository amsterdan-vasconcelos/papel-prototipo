import type { PageServerLoad } from './$types';
import { fail, redirect, type Actions } from '@sveltejs/kit';
import { apiRequest } from '#lib/server/api';
import { slugify } from '#lib/features/workspace/domain/slug';
import type { Invitation } from '#lib/features/workspace/domain/models';
import { setError, superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { createWorkspaceSchema } from '#lib/features/workspace/domain/forms';

const createAdapter = zod4(createWorkspaceSchema);

export const load: PageServerLoad = async ({ cookies, fetch }) => {
	const token = cookies.get('fluxo_session')!;
	const response = await apiRequest(fetch, '/api/v1/workspaces', token, 'get', {}).catch(() => null);
	const workspaces = response?.data ?? [];
	const invites = await apiRequest(fetch, '/api/v1/auth/invitations', token, 'get', {}).catch(() => null);
	const invitations = invites?.data ?? ([] as Invitation[]);
	return { workspaces, invitations, unavailable: !response?.response.ok, createForm: await superValidate(createAdapter) };
};

export const actions: Actions = {
	create: async ({ request, fetch, cookies }) => {
		const form = await superValidate(request, createAdapter);
		if (!form.valid) return fail(400, { createForm: form });
		const response = await apiRequest(fetch, '/api/v1/workspaces', cookies.get('fluxo_session'), 'post', { body: form.data }).catch(() => null);
		if (!response?.response.ok) return fail(response ? 400 : 503, { createForm: setError(form, '', response ? 'Já existe um workspace com esse nome.' : 'A API não está disponível.', { status: response ? 400 : 503 }).data.form });
		redirect(303, `/workspaces/${slugify(form.data.name)}`);
	},
	accept: async (event) => respondInvitation(event, true),
	decline: async (event) => respondInvitation(event, false)
};

async function respondInvitation(event: Parameters<Actions['accept']>[0], accept: boolean) {
	const form = await event.request.formData();
	const id = String(form.get('invitation_id') || '');
	if (!id) return fail(400, { message: 'Convite inválido.' });
	const path = accept ? '/api/v1/auth/invitations/{id}/accept' : '/api/v1/auth/invitations/{id}/decline';
	const response = await apiRequest(event.fetch, path, event.cookies.get('fluxo_session'), 'post', { params: { path: { id } } }).catch(() => null);
	if (!response?.response.ok) return fail(400, { message: response ? 'Não foi possível responder ao convite.' : 'A API não está disponível.' });
	redirect(303, '/workspaces');
}
