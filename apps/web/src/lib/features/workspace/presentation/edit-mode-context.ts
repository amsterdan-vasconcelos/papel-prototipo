export const EDIT_MODE_CONTEXT = Symbol('workspace-edit-mode');
export const EDITING_LEASES_CONTEXT = Symbol('workspace-editing-leases');
export const leaseKey = (kind: string, id: number) => `${kind}:${id}`;
