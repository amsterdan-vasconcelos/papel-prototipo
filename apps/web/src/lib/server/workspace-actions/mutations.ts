import { apiRequest } from '#lib/server/api';

type ApiReply = { response: Response; error?: unknown };
type Fetcher = typeof fetch;

export function applyMutation(
	fetcher: Fetcher, token: string, op: string, workspaceId: number, id: number,
	name: string, folderId: number | null, parentId: number | null, content: string | null
): Promise<ApiReply | null> {
	const pathId = id > 0 ? id : 0;
	switch (op) {
		case 'create_folder': return resolve(apiRequest(fetcher, '/api/v1/workspaces/{workspace_id}/folders', token, 'post', { params: { path: { workspace_id: workspaceId } }, body: { name, parent_id: parentId } }));
		case 'create_table': return resolve(apiRequest(fetcher, '/api/v1/workspaces/{workspace_id}/tables', token, 'post', { params: { path: { workspace_id: workspaceId } }, body: { name, folder_id: folderId } }));
		case 'create_document': return resolve(apiRequest(fetcher, '/api/v1/workspaces/{workspace_id}/documents', token, 'post', { params: { path: { workspace_id: workspaceId } }, body: { name, folder_id: folderId } }));
		case 'rename_folder': return resolve(apiRequest(fetcher, '/api/v1/folders/{id}', token, 'put', { params: { path: { id: pathId } }, body: { name } }));
		case 'delete_folder': return resolve(apiRequest(fetcher, '/api/v1/folders/{id}', token, 'delete', { params: { path: { id: pathId } } }));
		case 'move_folder': return resolve(apiRequest(fetcher, '/api/v1/folders/{id}/move', token, 'put', { params: { path: { id: pathId } }, body: { parent_id: parentId } }));
		case 'rename_table': return resolve(apiRequest(fetcher, '/api/v1/tables/{id}/meta', token, 'put', { params: { path: { id: pathId } }, body: { name } }));
		case 'delete_table': return resolve(apiRequest(fetcher, '/api/v1/tables/{id}/meta', token, 'delete', { params: { path: { id: pathId } } }));
		case 'move_table': return resolve(apiRequest(fetcher, '/api/v1/tables/{id}/move', token, 'put', { params: { path: { id: pathId } }, body: { folder_id: folderId } }));
		case 'rename_document': return resolve(apiRequest(fetcher, '/api/v1/documents/{id}', token, 'put', { params: { path: { id: pathId } }, body: { name, content: content ?? '' } }));
		case 'delete_document': return resolve(apiRequest(fetcher, '/api/v1/documents/{id}', token, 'delete', { params: { path: { id: pathId } } }));
		case 'move_document': return resolve(apiRequest(fetcher, '/api/v1/documents/{id}/move', token, 'put', { params: { path: { id: pathId } }, body: { folder_id: folderId } }));
		case 'delete_workspace': return resolve(apiRequest(fetcher, '/api/v1/workspaces/{workspace_id}', token, 'delete', { params: { path: { workspace_id: workspaceId } } }));
		default: return Promise.resolve(null);
	}
}

async function resolve(request: Promise<ApiReply>): Promise<ApiReply | null> {
	try { return await request; } catch { return null; }
}
