<script lang="ts">
	import { untrack } from 'svelte';
	import { superForm, type Infer, type SuperValidated } from 'sveltekit-superforms/client';
	import { zodClient as zod4Client } from 'sveltekit-superforms/adapters/zod4';
	import { loginSchema } from '#lib/features/auth/domain/forms';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	let { initialForm }: { initialForm: SuperValidated<Infer<typeof loginSchema>> } = $props();
	const { form, errors, enhance, submitting } = superForm(untrack(() => initialForm), { validators: zod4Client(loginSchema), resetForm: false });
</script>

<form method="POST" action="?/login" class="space-y-5" use:enhance>
	{#if $errors._errors?.[0]}<p role="alert" class="rounded-md bg-destructive/10 p-3 text-sm text-destructive">{$errors._errors[0]}</p>{/if}
	<div class="space-y-2">
		<Label for="login-email">Email</Label>
		<Input id="login-email" name="email" type="email" autocomplete="email" required bind:value={$form.email} aria-invalid={$errors.email ? 'true' : undefined} />
		{#if $errors.email}<p class="text-sm text-destructive">{$errors.email[0]}</p>{/if}
	</div>
	<div class="space-y-2">
		<Label for="login-password">Senha</Label>
		<Input id="login-password" name="password" type="password" autocomplete="current-password" required bind:value={$form.password} aria-invalid={$errors.password ? 'true' : undefined} />
		{#if $errors.password}<p class="text-sm text-destructive">{$errors.password[0]}</p>{/if}
	</div>
	<Button type="submit" class="w-full" disabled={$submitting}>{$submitting ? 'Entrando…' : 'Entrar'}</Button>
	<a href="/auth/resend" class="block text-center text-sm text-muted-foreground underline-offset-4 hover:underline">Reenviar confirmação de email</a>
</form>
