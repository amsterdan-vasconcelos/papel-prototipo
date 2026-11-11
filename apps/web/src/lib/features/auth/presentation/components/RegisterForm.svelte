<script lang="ts">
	import { untrack } from 'svelte';
	import { superForm, type Infer, type SuperValidated } from 'sveltekit-superforms/client';
	import { zodClient as zod4Client } from 'sveltekit-superforms/adapters/zod4';
	import { registerSchema } from '#lib/features/auth/domain/forms';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	let { initialForm }: { initialForm: SuperValidated<Infer<typeof registerSchema>> } = $props();
	const { form, errors, enhance, submitting, message } = superForm(untrack(() => initialForm), { validators: zod4Client(registerSchema), resetForm: false });
</script>

<form method="POST" action="?/register" class="space-y-4" use:enhance>
	{#if $errors._errors?.[0]}<p role="alert" class="rounded-md bg-destructive/10 p-3 text-sm text-destructive">{$errors._errors[0]}</p>{/if}
	{#if $message}<p role="status" class="rounded-md bg-primary/10 p-3 text-sm">{$message}</p>{/if}
	<div class="space-y-2"><Label for="register-name">Nome</Label><Input id="register-name" name="name" autocomplete="name" required bind:value={$form.name} aria-invalid={$errors.name ? 'true' : undefined} />{#if $errors.name}<p class="text-sm text-destructive">{$errors.name[0]}</p>{/if}</div>
	<div class="space-y-2"><Label for="register-email">Email</Label><Input id="register-email" name="email" type="email" autocomplete="email" required bind:value={$form.email} aria-invalid={$errors.email ? 'true' : undefined} />{#if $errors.email}<p class="text-sm text-destructive">{$errors.email[0]}</p>{/if}</div>
	<div class="space-y-2"><Label for="register-password">Senha</Label><Input id="register-password" name="password" type="password" autocomplete="new-password" required bind:value={$form.password} aria-invalid={$errors.password ? 'true' : undefined} />{#if $errors.password}<p class="text-sm text-destructive">{$errors.password[0]}</p>{/if}</div>
	<div class="space-y-2"><Label for="register-confirm">Confirmar senha</Label><Input id="register-confirm" name="password_confirm" type="password" autocomplete="new-password" required bind:value={$form.password_confirm} aria-invalid={$errors.password_confirm ? 'true' : undefined} />{#if $errors.password_confirm}<p class="text-sm text-destructive">{$errors.password_confirm[0]}</p>{/if}</div>
	<Button type="submit" class="w-full" disabled={$submitting}>{$submitting ? 'Criando conta…' : 'Criar conta'}</Button>
	<p class="text-xs text-muted-foreground">Enviaremos um email para confirmar sua conta.</p>
	<a href="/auth/resend" class="block text-center text-sm text-muted-foreground underline-offset-4 hover:underline">Reenviar confirmação de email</a>
</form>
