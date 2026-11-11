<script lang="ts">
	import { tick } from 'svelte';
	import { ChevronDown, ChevronUp, Ellipsis, FilePlus2, FolderPlus, LogOut, Table2, UserRound, UsersRound } from '@lucide/svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Menu from '#lib/components/ui/dropdown-menu/index.js';
	import * as Sidebar from '#lib/components/ui/sidebar/index.js';
	import * as Avatar from '#lib/components/ui/avatar/index.js';
	import type { Workspace, WorkspaceOverview } from '#lib/features/workspace/domain/models';
	import { slugify } from '#lib/features/workspace/domain/slug';
	import CreateItemDialog from './CreateItemDialog.svelte';
	import ExplorerFolder from './ExplorerFolder.svelte';
	import ExplorerItem from './ExplorerItem.svelte';
	type Kind = 'folder' | 'table' | 'document';
	let { overview, workspaces, workspaceSlug, user, selected = '' }: {
		overview: WorkspaceOverview; workspaces: Workspace[]; workspaceSlug: string; user: { name: string; email: string; image_url?: string | null }; selected?: string;
	} = $props();
	let dialogOpen = $state(false);
	let createKind = $state<Kind>('folder');
	let folderId = $state<number | null>(null);
	let moveForm: HTMLFormElement;
	let moveOperation = $state('');
	let entryId = $state(0);
	let targetFolder = $state<number | null>(null);
	let targetParent = $state<number | null>(null);
	let logoutForm: HTMLFormElement;
	function create(kind: Kind, folder: number | null) { createKind = kind; folderId = folder; dialogOpen = true; }
	function allowDrop(event: DragEvent) { event.preventDefault(); }
	async function move(event: DragEvent, folder: number | null) {
		event.preventDefault();
		event.stopPropagation();
		try {
			const item = JSON.parse(event.dataTransfer?.getData('application/x-fluxo-item') || '') as { kind: Kind; id: number };
			if (!['folder', 'table', 'document'].includes(item.kind) || !item.id) return;
			moveOperation = `move_${item.kind}`; entryId = item.id; targetFolder = folder; targetParent = folder;
			await tick(); moveForm.requestSubmit();
		} catch { /* ignore drops without a Fluxo item payload */ }
	}
</script>

<Sidebar.Root collapsible="offcanvas" class="border-r">
	<Sidebar.Header class="h-14 shrink-0 flex-row items-center justify-between border-b px-3 py-0">
		<Menu.Root>
			<Menu.Trigger>{#snippet child({ props })}<Button {...props} variant="ghost" class="max-w-52 justify-between gap-2 px-2 font-semibold"><span class="truncate">{overview.workspace.name}</span><ChevronDown size={15} /></Button>{/snippet}</Menu.Trigger>
			<Menu.Content align="start" class="w-60">
				{#each workspaces as workspace (workspace.id)}
					<Menu.Item><a class="block w-full" href={`/workspaces/${slugify(workspace.name)}`}>{workspace.name}</a></Menu.Item>
				{/each}
				<Menu.Separator />
				<Menu.Item><a class="block w-full" href="/workspaces">Mudar ou criar workspace</a></Menu.Item>
			</Menu.Content>
		</Menu.Root>
		<Menu.Root>
			<Menu.Trigger>{#snippet child({ props })}<Button {...props} variant="ghost" size="icon-sm" aria-label="Criar item"><Ellipsis size={17} /></Button>{/snippet}</Menu.Trigger>
			<Menu.Content align="end">
				<Menu.Item onSelect={() => create('folder', null)}><FolderPlus size={15} /> Criar pasta</Menu.Item>
				<Menu.Item onSelect={() => create('table', null)}><Table2 size={15} /> Criar tabela</Menu.Item>
				<Menu.Item onSelect={() => create('document', null)}><FilePlus2 size={15} /> Criar documento</Menu.Item>
			</Menu.Content>
		</Menu.Root>
	</Sidebar.Header>
	<Sidebar.Content>
		<Sidebar.Group class="flex-1 p-2">
		<Sidebar.GroupLabel class="mb-2 px-2 py-1 text-[11px] font-semibold uppercase tracking-[0.14em]">Explorer</Sidebar.GroupLabel>
		<div role="list" class="min-h-0 flex-1" ondragover={allowDrop} ondrop={(event) => move(event, null)}>
		{#each overview.folders.filter((folder) => folder.parent_id === null).sort((a, b) => a.position - b.position) as folder (folder.id)}
			<ExplorerFolder {folder} folders={overview.folders} tables={overview.tables} documents={overview.documents} workspaceId={overview.workspace.id} {workspaceSlug} {selected} onCreate={create} onMove={move} />
		{/each}
		{#each overview.tables.filter((item) => item.folder_id === null).sort((a, b) => a.position - b.position) as item (item.id)}
			<ExplorerItem {item} kind="table" workspaceId={overview.workspace.id} {workspaceSlug} selected={selected === slugify(item.name)} onCreate={create} />
		{/each}
		{#each overview.documents.filter((item) => item.folder_id === null).sort((a, b) => a.position - b.position) as item (item.id)}
			<ExplorerItem {item} kind="document" workspaceId={overview.workspace.id} {workspaceSlug} selected={selected === slugify(item.name)} onCreate={create} />
		{/each}
		</div>
		</Sidebar.Group>
	</Sidebar.Content>
	<Sidebar.Footer class="border-t p-2">
		<a href={`/workspaces/${workspaceSlug}/members`} class="flex h-9 items-center gap-2 rounded-md px-2 text-sm text-sidebar-foreground hover:bg-sidebar-accent hover:text-sidebar-accent-foreground"><UsersRound size={16} />Membros e acesso</a>
		<Menu.Root>
			<Menu.Trigger>{#snippet child({ props })}<Button {...props} variant="ghost" class="h-auto w-full justify-start gap-3 px-2 py-2 text-left">
				<Avatar.Root class="size-8"><Avatar.Image src={user.image_url ?? undefined} alt={user.name} /><Avatar.Fallback><UserRound size={16} /></Avatar.Fallback></Avatar.Root>
				<span class="min-w-0 flex-1"><span class="block truncate text-sm font-medium">{user.name}</span><span class="block truncate text-xs text-muted-foreground">{user.email}</span></span><ChevronUp size={15} />
			</Button>{/snippet}</Menu.Trigger>
			<Menu.Content side="top" align="start" class="w-64">
				<Menu.Label>{user.name}<span class="block truncate text-xs font-normal text-muted-foreground">{user.email}</span></Menu.Label>
				<Menu.Separator />
				<Menu.Item variant="destructive" onSelect={() => logoutForm.requestSubmit()}><LogOut size={15} />Sair</Menu.Item>
			</Menu.Content>
		</Menu.Root>
		<form bind:this={logoutForm} method="POST" action="/logout" hidden></form>
	</Sidebar.Footer>
	<CreateItemDialog bind:open={dialogOpen} kind={createKind} workspaceId={overview.workspace.id} folderId={folderId} />
	<form bind:this={moveForm} method="POST" action="?/mutate" hidden>
		<input type="hidden" name="operation" value={moveOperation} /><input type="hidden" name="workspace_id" value={overview.workspace.id} />
		<input type="hidden" name="entry_id" value={entryId} /><input type="hidden" name="folder_id" value={targetFolder ?? ''} />
		<input type="hidden" name="parent_id" value={targetParent ?? ''} />
	</form>
</Sidebar.Root>
