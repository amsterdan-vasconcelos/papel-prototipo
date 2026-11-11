import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = ({ cookies }) => ({ theme: cookies.get('fluxo-theme') === 'dark' ? 'dark' : 'light' });
