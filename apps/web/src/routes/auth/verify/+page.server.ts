import type { PageServerLoad } from './$types';
import { apiRequest, errorMessage } from '#lib/server/api';

export const load: PageServerLoad = async ({ fetch, url }) => {
	const token = url.searchParams.get('token');
	if (!token) return { verified: false, message: 'O link de confirmação está incompleto.' };
	const result = await apiRequest(fetch, '/api/v1/auth/verify-email', undefined, 'post', { body: { token } }).catch(() => null);
	if (result?.response.ok) return { verified: true, message: 'Email confirmado. Agora você pode entrar.' };
	const message = result ? await errorMessage(result, 'Não foi possível confirmar este email.') : 'Não foi possível conectar à API.';
	return { verified: false, message };
};
