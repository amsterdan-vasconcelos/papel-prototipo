<script lang="ts">
	import { Ellipsis, FilePlus2, FolderPlus, Table2, Trash2 } from '@lucide/svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as Menu from '#lib/components/ui/dropdown-menu/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	type Kind = 'folder' | 'table' | 'document';
	let { kind, id, name, workspaceId, onCreate }: { kind: Kind; id: number; name: string; workspaceId: number; onCreate?: (kind: Kind, folderId: number | null) => void } = $props();
	let renameOpen = $state(false);
	let value = $state('');
	let deleteForm: HTMLFormElement;
	let renameOperation = $derived(`rename_${kind}`);
	let deleteOperation = $derived(`delete_${kind}`);
</script>

<Menu.Root>
	<Menu.Trigger>{#snippet child({ props })}<Button {...props} variant="ghost" size="icon-sm" aria-label={`Ações: ${name}`}><Ellipsis size={16} /></Button>{/snippet}</Menu.Trigger>
	<Menu.Content align="end">
		{#if kind === 'folder'}
			<Menu.Item onSelect={() => onCreate?.('folder', id)}><FolderPlus size={15} /> Nova pasta</Menu.Item>
			<Menu.Item onSelect={() => onCreate?.('table', id)}><Table2 size={15} /> Nova tabela</Menu.Item>
			<Menu.Item onSelect={() => onCreate?.('document', id)}><FilePlus2 size={15} /> Novo documento</Menu.Item>
			<Menu.Separator />
		{/if}
		<Menu.Item onSelect={() => { value = name; renameOpen = true; }}>Renomear</Menu.Item>
		<Menu.Item variant="destructive" onSelect={() => deleteForm.requestSubmit()}><Trash2 size={15} /> Excluir</Menu.Item>
	</Menu.Content>
</Menu.Root>

<form bind:this={deleteForm} method="POST" action="?/mutate" hidden>
	<input type="hidden" name="operation" value={deleteOperation} />
	<input type="hidden" name="workspace_id" value={workspaceId} />
	<input type="hidden" name="entry_id" value={id} />
</form>

<Dialog.Root bind:open={renameOpen}>
	<Dialog.Content>
		<Dialog.Header><Dialog.Title>Renomear {kind === 'folder' ? 'pasta' : kind === 'table' ? 'tabela' : 'documento'}</Dialog.Title><Dialog.Description>Atualize o nome deste item.</Dialog.Description></Dialog.Header>
		<form method="POST" action="?/mutate" class="space-y-4">
			<input type="hidden" name="operation" value={renameOperation} />
			<input type="hidden" name="workspace_id" value={workspaceId} />
			<input type="hidden" name="entry_id" value={id} />
			<div class="space-y-2"><Label for={`rename-${kind}-${id}`}>Nome</Label><Input id={`rename-${kind}-${id}`} name="name" bind:value maxlength={64} required /></div>
			<Button type="submit" class="w-full">Salvar nome</Button>
		</form>
	</Dialog.Content>
</Dialog.Root>
