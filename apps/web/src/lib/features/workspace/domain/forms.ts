import { z } from 'zod';

export const createWorkspaceSchema = z.object({
	name: z.string().trim().min(1, 'Informe um nome para o workspace.').max(64, 'Use até 64 caracteres.')
});

export const invitationSchema = z.object({
	email: z.string().trim().email('Informe um email válido.').max(254, 'Email muito longo.')
});
