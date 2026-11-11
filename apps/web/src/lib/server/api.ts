import createClient, { type FetchOptions, type FetchResponse } from 'openapi-fetch';
import { FLUXO_API_URL } from '$app/env/private';
import type { paths } from '#lib/api/generated';

type ApiMethod = 'get' | 'post' | 'put' | 'delete';
const apiBase = (FLUXO_API_URL || 'http://127.0.0.1:8000').replace(/\/$/, '');

export function apiRequest<
	Path extends keyof paths & string,
	Method extends Extract<keyof NonNullable<paths[Path]>, ApiMethod>,
	Operation extends NonNullable<NonNullable<paths[Path]>[Method]>,
	Options extends FetchOptions<Operation>
>(
	fetcher: typeof fetch,
	path: Path,
	token: string | undefined,
	method: Method,
	options: Options
): Promise<FetchResponse<Operation, Options, 'application/json'>> {
	const headers = token ? { authorization: `Bearer ${token}` } : undefined;
	const client = createClient<paths>({ baseUrl: apiBase, fetch: fetcher, headers });
	const request = client.request as unknown as (method: Method, path: Path, options: Options) => Promise<FetchResponse<Operation, Options, 'application/json'>>;
	return request(method, path, options);
}

export async function errorMessage(
	result: Response | { error?: unknown },
	fallback: string
): Promise<string> {
	try {
		const body = result instanceof Response ? await result.json() : result.error;
		if (body && typeof body === 'object' && 'error' in body && typeof body.error === 'string') {
			return body.error;
		}
	} catch {
		return fallback;
	}
	return fallback;
}
