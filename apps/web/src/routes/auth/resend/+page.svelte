<script lang="ts">
	import { untrack } from 'svelte';
	import { superForm } from 'sveltekit-superforms/client';
	import { zodClient as zod4Client } from 'sveltekit-superforms/adapters/zod4';
	import { resendVerificationSchema } from '#lib/features/auth/domain/forms';
	import type { PageProps } from './$types';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import ThemeToggle from '#lib/shared/ThemeToggle.svelte';
	let { data, form: actionForm }: PageProps = $props();
	const { form, errors, enhance, submitting, message } = superForm(untrack(() => actionForm?.form ?? data.form), { validators: zod4Client(resendVerificationSchema), resetForm: false });
</script>

<svelte:head><title>Reenviar confirmação · Fluxo</title></svelte:head>
<main class="relative grid min-h-screen place-items-center bg-muted/40 px-5 py-12"><div class="absolute right-5 top-5"><ThemeToggle /></div><Card.Root class="w-full max-w-md">
	<Card.Header><Card.Title>Reenviar confirmação</Card.Title><Card.Description>Informe o email usado no cadastro para receber outro link.</Card.Description></Card.Header>
	<Card.Content><form method="POST" action="?/resend" class="space-y-4" use:enhance>
		{#if $errors._errors?.[0]}<p role="alert" class="text-sm text-destructive">{$errors._errors[0]}</p>{/if}
		{#if $message}<p role="status" class="rounded-md bg-primary/10 p-3 text-sm">{$message}</p>{/if}
		<div class="space-y-2"><Label for="resend-email">Email</Label><Input id="resend-email" name="email" type="email" required bind:value={$form.email} aria-invalid={$errors.email ? 'true' : undefined} />{#if $errors.email}<p class="text-sm text-destructive">{$errors.email[0]}</p>{/if}</div>
		<Button type="submit" class="w-full" disabled={$submitting}>{$submitting ? 'Enviando…' : 'Enviar novo link'}</Button><Button href="/login" variant="ghost" class="w-full">Voltar ao login</Button>
	</form></Card.Content>
</Card.Root></main>
