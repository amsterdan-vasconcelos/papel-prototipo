import { z } from 'zod';

const email = z.string().trim().email('Informe um email válido.').max(254, 'Email muito longo.');

export const loginSchema = z.object({
	email,
	password: z.string().min(1, 'Informe sua senha.')
});

export const registerSchema = z.object({
	name: z.string().trim().min(1, 'Informe seu nome.').max(80, 'Use até 80 caracteres.'),
	email,
	password: z.string().min(10, 'A senha deve ter pelo menos 10 caracteres.'),
	password_confirm: z.string().min(10, 'Confirme sua senha.')
}).refine((data) => data.password === data.password_confirm, {
	message: 'As senhas não coincidem.', path: ['password_confirm']
});

export const resendVerificationSchema = z.object({ email });
