import type { Actions } from './$types';
import { mutateWorkspace } from '#lib/server/workspace-actions';

export const actions: Actions = { mutate: mutateWorkspace };
