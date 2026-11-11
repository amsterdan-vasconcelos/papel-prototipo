<script lang="ts">
	import { untrack } from 'svelte';
	import { superForm } from 'sveltekit-superforms/client';
	import { zodClient as zod4Client } from 'sveltekit-superforms/adapters/zod4';
	import { createWorkspaceSchema } from '#lib/features/workspace/domain/forms';
	import type { PageProps } from './$types';
	import { ArrowRight, Plus } from '@lucide/svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { slugify } from '#lib/features/workspace/domain/slug';
	import ThemeToggle from '#lib/shared/ThemeToggle.svelte';
	import LogoutButton from '#lib/shared/LogoutButton.svelte';
	let { data, form }: PageProps = $props();
	let open = $state(false);
	$effect(() => { if (form?.message || form?.createForm) open = true; });
	const { form: createForm, errors, enhance, submitting } = superForm(untrack(() => form?.createForm ?? data.createForm), { validators: zod4Client(createWorkspaceSchema), resetForm: false });
</script>

<svelte:head><title>Workspaces · Fluxo</title></svelte:head>

<main class="min-h-screen bg-muted/30">
	<header class="border-b bg-background"><div class="mx-auto flex max-w-[1600px] items-center justify-between px-6 py-5 lg:px-12">
		<a href="/" class="flex items-center gap-3 font-semibold tracking-[0.14em]"><span class="grid size-8 place-items-center rounded-lg bg-primary text-primary-foreground">F</span>FLUXO</a>
		<div class="flex items-center gap-3"><span class="text-sm text-muted-foreground">Espaços de trabalho</span><LogoutButton /><ThemeToggle /></div>
	</div></header>
	<section class="mx-auto max-w-[1600px] px-6 py-14 lg:px-12">
		<div class="flex flex-wrap items-end justify-between gap-5">
			<div><p class="text-xs font-semibold uppercase tracking-[0.18em] text-primary">Seu espaço de trabalho</p><h1 class="mt-3 text-4xl font-semibold tracking-tight">Workspaces</h1><p class="mt-2 text-muted-foreground">Abra um espaço ou crie um novo.</p></div>
			<Dialog.Root bind:open>
				<Dialog.Trigger>{#snippet child({ props })}<Button {...props} class="gap-2"><Plus size={17} /> Criar workspace</Button>{/snippet}</Dialog.Trigger>
				<Dialog.Content>
					<Dialog.Header><Dialog.Title>Novo workspace</Dialog.Title><Dialog.Description>Escolha um nome para o espaço de trabalho.</Dialog.Description></Dialog.Header>
					<form method="POST" action="?/create" class="space-y-4" use:enhance>
						{#if $errors._errors?.[0]}<p role="alert" class="text-sm text-destructive">{$errors._errors[0]}</p>{/if}
						<div class="space-y-2"><Label for="workspace-name">Nome</Label><Input id="workspace-name" name="name" maxlength={64} required bind:value={$createForm.name} aria-invalid={$errors.name ? 'true' : undefined} />{#if $errors.name}<p class="text-sm text-destructive">{$errors.name[0]}</p>{/if}</div>
						<Button type="submit" class="w-full" disabled={$submitting}>{$submitting ? 'Criando…' : 'Criar workspace'}</Button>
					</form>
				</Dialog.Content>
			</Dialog.Root>
		</div>
		{#if data.invitations.length}
			<section class="mt-8 space-y-3" aria-labelledby="pending-invites"><h2 id="pending-invites" class="text-lg font-medium">Convites pendentes</h2>
				{#each data.invitations as invite (invite.id)}<Card.Root><Card.Content class="flex flex-wrap items-center justify-between gap-4 py-4"><div><p class="font-medium">{invite.workspace_name}</p><p class="text-sm text-muted-foreground">Convite de {invite.invited_by.name} · acesso de visualização</p></div><div class="flex gap-2"><form method="POST" action="?/accept"><input type="hidden" name="invitation_id" value={invite.id} /><Button type="submit" size="sm">Aceitar</Button></form><form method="POST" action="?/decline"><input type="hidden" name="invitation_id" value={invite.id} /><Button type="submit" variant="outline" size="sm">Recusar</Button></form></div></Card.Content></Card.Root>{/each}
			</section>
		{/if}
		{#if form?.message}<p role="alert" class="mt-5 rounded-lg bg-destructive/10 p-3 text-sm text-destructive">{form.message}</p>{/if}
		{#if data.unavailable}<Card.Root class="mt-8"><Card.Content class="py-8 text-sm text-muted-foreground">Não foi possível carregar seus workspaces.</Card.Content></Card.Root>
		{:else if data.workspaces.length}
			<div class="mt-9 grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
				{#each data.workspaces as workspace (workspace.id)}
					<a href={`/workspaces/${slugify(workspace.name)}`} class="group block rounded-xl outline-none focus-visible:ring-2 focus-visible:ring-ring">
						<Card.Root class="transition-colors group-hover:border-primary/40"><Card.Header><div class="flex items-start justify-between"><div class="grid size-10 place-items-center rounded-lg bg-primary/10 text-primary">W</div><ArrowRight class="text-muted-foreground transition-transform group-hover:translate-x-1" size={18} /></div><Card.Title class="pt-3">{workspace.name}</Card.Title><Card.Description>Abrir workspace</Card.Description></Card.Header></Card.Root>
					</a>
				{/each}
			</div>
		{:else}<Card.Root class="mt-9 max-w-xl"><Card.Content class="py-9 text-sm text-muted-foreground">Você ainda não participa de nenhum workspace. Crie o primeiro para começar.</Card.Content></Card.Root>{/if}
	</section>
</main>
