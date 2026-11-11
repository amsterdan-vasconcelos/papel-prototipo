<script lang="ts">
	import { untrack } from 'svelte';
	import { superForm } from 'sveltekit-superforms/client';
	import { zodClient as zod4Client } from 'sveltekit-superforms/adapters/zod4';
	import { invitationSchema } from '#lib/features/workspace/domain/forms';
	import type { PageProps } from './$types';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import MemberRow from '#lib/features/workspace/presentation/components/MemberRow.svelte';
	let { data, form }: PageProps = $props();
	const isOwner = $derived(data.overview.workspace.owner_id === data.viewerId);
	const { form: inviteForm, errors, enhance, submitting, message } = superForm(untrack(() => form?.inviteForm ?? data.inviteForm), { validators: zod4Client(invitationSchema), resetForm: false });
</script>

<svelte:head><title>Membros · {data.overview.workspace.name} · Fluxo</title></svelte:head>
<section class="mx-auto max-w-4xl space-y-6 px-3 pb-5 pt-2 lg:px-5 lg:pb-5">
	<header><p class="text-xs font-semibold uppercase tracking-[0.18em] text-primary">Workspace</p><h1 class="mt-2 text-3xl font-semibold">Membros e acesso</h1><p class="mt-2 text-muted-foreground">{data.overview.workspace.name} · O conteúdo pertence ao workspace.</p></header>
	{#if form?.message}<p role={form.success ? 'status' : 'alert'} class={`rounded-md p-3 text-sm ${form.success ? 'bg-primary/10' : 'bg-destructive/10'}`}>{form.message}</p>{/if}
	{#if data.error}<p role="alert" class="text-sm text-destructive">{data.error}</p>{/if}
	{#if isOwner}<Card.Root><Card.Header><Card.Title>Convidar pessoa</Card.Title><Card.Description>O convite será enviado com acesso de visualização. Você pode mudar o papel depois que a pessoa aceitar.</Card.Description></Card.Header><Card.Content><form method="POST" action="?/invite" class="flex flex-wrap items-end gap-3" use:enhance>{#if $errors._errors?.[0]}<p role="alert" class="w-full text-sm text-destructive">{$errors._errors[0]}</p>{/if}{#if $message}<p role="status" class="w-full text-sm text-primary">{$message}</p>{/if}<div class="min-w-64 flex-1 space-y-2"><Label for="invite-email">Email</Label><Input id="invite-email" name="email" type="email" placeholder="pessoa@exemplo.com" required bind:value={$inviteForm.email} aria-invalid={$errors.email ? 'true' : undefined} />{#if $errors.email}<p class="text-sm text-destructive">{$errors.email[0]}</p>{/if}</div><Button type="submit" disabled={$submitting}>{$submitting ? 'Enviando…' : 'Enviar convite'}</Button></form></Card.Content></Card.Root>{/if}
	<div class="space-y-3"><h2 class="text-lg font-medium">Pessoas neste workspace</h2>{#each data.members as member (member.user.id)}<MemberRow {member} canManage={isOwner} />{/each}</div>
</section>
