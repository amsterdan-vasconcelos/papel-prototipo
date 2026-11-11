import { fail, type Actions } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
import { message, setError, superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { apiRequest, errorMessage } from '#lib/server/api';
import { resendVerificationSchema } from '#lib/features/auth/domain/forms';

const adapter = zod4(resendVerificationSchema);

export const load: PageServerLoad = async () => ({ form: await superValidate(adapter) });

export const actions: Actions = {
	resend: async ({ request, fetch }) => {
		const form = await superValidate(request, adapter);
		if (!form.valid) return fail(400, { form });
		const result = await apiRequest(fetch, '/api/v1/auth/resend-verification', undefined, 'post', { body: form.data }).catch(() => null);
		if (!result?.response.ok) return setError(form, '', result ? await errorMessage(result, 'Não foi possível enviar o email.') : 'A API não está disponível.');
		return message(form, 'Se a conta precisar de confirmação, enviaremos um novo link.');
	}
};
