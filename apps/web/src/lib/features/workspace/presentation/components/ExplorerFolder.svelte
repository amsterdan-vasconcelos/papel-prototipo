<script lang="ts">
	import { Folder, FolderOpen } from '@lucide/svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Collapsible from '#lib/components/ui/collapsible/index.js';
	import EntryMenu from './EntryMenu.svelte';
	import ExplorerFolder from './ExplorerFolder.svelte';
	import ExplorerItem from './ExplorerItem.svelte';
	import type { ExplorerEntry, ExplorerFolder as ExplorerFolderData } from '#lib/features/workspace/domain/models';
	import { slugify } from '#lib/features/workspace/domain/slug';
	type Kind = 'folder' | 'table' | 'document';
	let isOpen = $state(true);
	let { folder, folders, tables, documents, workspaceId, workspaceSlug, selected, onCreate, onMove }: {
		folder: ExplorerFolderData; folders: ExplorerFolderData[]; tables: ExplorerEntry[]; documents: ExplorerEntry[];
		workspaceId: number; workspaceSlug: string; selected: string; onCreate: (kind: Kind, folderId: number | null) => void;
		onMove: (event: DragEvent, folderId: number | null) => void;
	} = $props();
	function dragStart(event: DragEvent) { event.dataTransfer?.setData('application/x-fluxo-item', JSON.stringify({ kind: 'folder', id: folder.id })); }
	function allowDrop(event: DragEvent) { event.preventDefault(); }
</script>


<Collapsible.Root bind:open={isOpen} class="group/folder w-full min-w-0" draggable="true" ondragstart={dragStart} ondragover={allowDrop} ondrop={(event) => onMove(event, folder.id)}>
	<div class="group/entry relative flex min-w-0 items-center rounded-md hover:bg-muted/70">
	<Collapsible.Trigger class="min-w-0 flex-1 pr-8">
		{#snippet child({ props })}
			<Button {...props} variant="ghost" size="sm" class="group w-full min-w-0 justify-start gap-0 rounded-md px-2 py-1 font-normal">
				<Folder size={15} class="mr-2 shrink-0 text-zinc-700 dark:text-zinc-300 group-data-[state=open]/folder:hidden" />
				<FolderOpen size={15} class="mr-2 hidden shrink-0 text-zinc-700 dark:text-zinc-300 group-data-[state=open]/folder:block" />
				<span class="min-w-0 flex-1 truncate text-left">{folder.name}</span>
			</Button>
		{/snippet}
	</Collapsible.Trigger>
	<span class="absolute right-1 top-1/2 -translate-y-1/2 opacity-0 group-hover/entry:opacity-100 group-focus-within/entry:opacity-100"><EntryMenu kind="folder" id={folder.id} name={folder.name} {workspaceId} {onCreate} /></span>
	</div>
	<Collapsible.Content>
	<div class="flex min-w-0 flex-col border-l pl-2">
		{#each folders.filter((child) => child.parent_id === folder.id).sort((a, b) => a.position - b.position) as child (child.id)}
			<ExplorerFolder folder={child} {folders} {tables} {documents} {workspaceId} {workspaceSlug} {selected} {onCreate} {onMove} />
		{/each}
		{#each tables.filter((item) => item.folder_id === folder.id).sort((a, b) => a.position - b.position) as item (item.id)}
			<ExplorerItem {item} kind="table" {workspaceId} {workspaceSlug} selected={selected === slugify(item.name)} {onCreate} />
		{/each}
		{#each documents.filter((item) => item.folder_id === folder.id).sort((a, b) => a.position - b.position) as item (item.id)}
			<ExplorerItem {item} kind="document" {workspaceId} {workspaceSlug} selected={selected === slugify(item.name)} {onCreate} />
		{/each}
	</div>
	</Collapsible.Content>
</Collapsible.Root>
