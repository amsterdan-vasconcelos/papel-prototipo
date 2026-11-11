<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	type Kind = 'folder' | 'table' | 'document';
	let { open = $bindable(false), kind, workspaceId, folderId }: { open?: boolean; kind: Kind; workspaceId: number; folderId: number | null } = $props();
	const titles = { folder: 'Nova pasta', table: 'Nova tabela', document: 'Novo documento' };
</script>

<Dialog.Root bind:open>
	<Dialog.Content>
		<Dialog.Header><Dialog.Title>{titles[kind]}</Dialog.Title><Dialog.Description>Dê um nome para este item do workspace.</Dialog.Description></Dialog.Header>
		<form method="POST" action="?/mutate" class="space-y-4">
			<input type="hidden" name="operation" value={`create_${kind}`} />
			<input type="hidden" name="workspace_id" value={workspaceId} />
			<input type="hidden" name="folder_id" value={folderId ?? ''} />
			<input type="hidden" name="parent_id" value={folderId ?? ''} />
			<div class="space-y-2"><Label for="new-item-name">Nome</Label><Input id="new-item-name" name="name" maxlength={64} required autofocus /></div>
			<Button type="submit" class="w-full">Criar</Button>
		</form>
	</Dialog.Content>
</Dialog.Root>
