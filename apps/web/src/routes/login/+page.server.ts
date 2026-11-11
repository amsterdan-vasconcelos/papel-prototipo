import { fail, redirect, type Actions } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
import { setError, superValidate } from 'sveltekit-superforms';
import { zod as zod4 } from 'sveltekit-superforms/adapters/zod4';
import { apiRequest, errorMessage } from '#lib/server/api';
import { loginSchema, registerSchema } from '#lib/features/auth/domain/forms';

export const load: PageServerLoad = async () => ({
	loginForm: await superValidate(zod4(loginSchema)),
	registerForm: await superValidate(zod4(registerSchema))
});

export const actions: Actions = {
	login: async ({ request, fetch, cookies, url }) => {
		const form = await superValidate(request, zod4(loginSchema));
		if (!form.valid) return fail(400, { loginForm: form, activeTab: 'login' });
		const result = await apiRequest(fetch, '/api/v1/auth/login', undefined, 'post', { body: form.data }).catch(() => null);
		if (!result) return failWithError(form, 'loginForm', 'login', 'Não foi possível conectar à API.', 503);
		if (!result.response.ok || !result.data) return failWithError(form, 'loginForm', 'login', result.response.status === 401 ? 'Email, senha inválidos ou email ainda não confirmado.' : 'Não foi possível concluir o login.', result.response.status === 401 ? 401 : 502);
		const session = result.data;
		cookies.set('fluxo_session', session.token, { httpOnly: true, sameSite: 'lax', secure: url.protocol === 'https:', path: '/', maxAge: Math.max(1, session.expires_at - Math.floor(Date.now() / 1000)) });
		redirect(303, safeReturnTo(url.searchParams.get('returnTo')));
	},
	register: async ({ request, fetch }) => {
		const form = await superValidate(request, zod4(registerSchema));
		if (!form.valid) return fail(400, { registerForm: form, activeTab: 'register' });
		const { name, email, password } = form.data;
		const result = await apiRequest(fetch, '/api/v1/auth/register', undefined, 'post', { body: { name, email, password } }).catch(() => null);
		if (!result?.response.ok) return failWithError(form, 'registerForm', 'register', result ? await errorMessage(result, 'Não foi possível criar a conta.') : 'Não foi possível conectar à API.', result ? 400 : 503);
		form.data.name = ''; form.data.password = ''; form.data.password_confirm = '';
		form.message = 'Cadastro iniciado. Confira seu email para confirmar a conta.';
		return { registerForm: form, activeTab: 'register' };
	}
};

function failWithError<T extends Record<string, unknown>>(form: Awaited<ReturnType<typeof superValidate<T>>>, key: 'loginForm' | 'registerForm', tab: string, text: string, status: number) {
	const failed = setError(form, '', text, { status: status as 400 | 401 | 403 | 404 | 409 | 422 | 429 | 500 | 501 | 502 | 503 | 504 });
	return fail(status, { [key]: failed.data.form, activeTab: tab });
}

function safeReturnTo(value: string | null): string {
	if (!value) return '/workspaces';
	const target = new URL(value, 'https://fluxo.invalid');
	return target.origin === 'https://fluxo.invalid' ? `${target.pathname}${target.search}${target.hash}` : '/workspaces';
}
