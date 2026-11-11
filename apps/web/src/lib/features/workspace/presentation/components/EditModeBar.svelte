<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { enhance } from '$app/forms';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	type State = { editor?: { id: string; name: string; email: string } | null; expires_at?: number | null; is_current_user_editing: boolean };
	let { state: initialState, kind, id, isOwner, canEdit, userId, onEditableChange }: { state: State; kind: 'table' | 'document'; id: number; isOwner: boolean; canEdit: boolean; userId: string; onEditableChange: (enabled: boolean, expiresAt: number | null | undefined, kind: 'table' | 'document', id: number) => void } = $props();
	let current = $state<State>({ editor: null, expires_at: null, is_current_user_editing: false });
	let enabled = $derived(Boolean(current.is_current_user_editing && current.expires_at && current.expires_at * 1000 > Date.now()));
	let renewForm = $state<HTMLFormElement>();
	let confirmOpen = $state(false);
	let timer: ReturnType<typeof setTimeout>;
	$effect(() => { current = initialState; });
	$effect(() => { onEditableChange(enabled, current.expires_at, kind, id); });
	function expire() { onEditableChange(false, null, kind, id); confirmOpen = true; }
	onMount(() => {
		const check = async () => { try { const response = await fetch(`/api/editing/${kind}/${id}`); if (!response.ok) return; const previous = current; current = await response.json(); const expired = previous.is_current_user_editing && previous.expires_at && previous.expires_at * 1000 <= Date.now(); if (expired && !confirmOpen) expire(); } catch { /* Próxima consulta tentará novamente. */ } };
		const interval = setInterval(check, 10000);
		return () => clearInterval(interval);
	});
	$effect(() => { clearTimeout(timer); if (enabled && current.expires_at) timer = setTimeout(expire, Math.max(0, current.expires_at * 1000 - Date.now())); });
	onDestroy(() => clearTimeout(timer));
</script>

<div class="flex min-w-0 flex-1 flex-wrap items-center justify-between gap-2 text-sm">
	{#if enabled}<span>Você está editando este arquivo.</span>
	{:else if !canEdit}<span>Você tem acesso somente para visualização.</span>
	{:else if current.editor}<span><strong>{current.editor.name}</strong> está editando este arquivo. Você pode visualizar.</span>
	{:else}<span>Modo de visualização</span>{/if}
	<div class="flex items-center gap-2">
		{#if enabled}<form method="POST" action="?/editMode" use:enhance><input type="hidden" name="operation" value="release" /><Button type="submit" variant="outline" size="sm">Mudar para visualização</Button></form>
		{:else if canEdit && !current.editor}<form method="POST" action="?/editMode" use:enhance><input type="hidden" name="operation" value="acquire" /><Button type="submit" size="sm">Editar</Button></form>{/if}
		{#if isOwner && current.editor && current.editor.id !== userId}<form method="POST" action="?/editMode" use:enhance><input type="hidden" name="operation" value="interrupt" /><Button type="submit" variant="destructive" size="sm">Interromper edição</Button></form>{/if}
	</div>
</div>
<Dialog.Root bind:open={confirmOpen}><Dialog.Content><Dialog.Header><Dialog.Title>Continuar editando?</Dialog.Title><Dialog.Description>Sua hora de edição terminou. Se continuar, você terá mais uma hora. Enquanto isso, o arquivo está em modo de visualização.</Dialog.Description></Dialog.Header><Dialog.Footer><form method="POST" action="?/editMode" use:enhance><input type="hidden" name="operation" value="release" /><Button type="submit" variant="outline" onclick={() => confirmOpen = false}>Encerrar edição</Button></form><form method="POST" action="?/editMode" bind:this={renewForm} use:enhance><input type="hidden" name="operation" value="renew" /><Button type="submit" onclick={() => confirmOpen = false}>Continuar editando</Button></form></Dialog.Footer></Dialog.Content></Dialog.Root>
