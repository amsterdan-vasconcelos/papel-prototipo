<script lang="ts">
	import { FileText, Table2 } from '@lucide/svelte';
	import { getContext } from 'svelte';
	import type { Writable } from 'svelte/store';
	import { EDITING_LEASES_CONTEXT, leaseKey } from '../edit-mode-context';
	import EntryMenu from './EntryMenu.svelte';
	import type { ExplorerEntry } from '#lib/features/workspace/domain/models';
	import { slugify } from '#lib/features/workspace/domain/slug';
	type Kind = 'table' | 'document';
	let { item, kind, workspaceId, workspaceSlug, selected, onCreate }: {
		item: ExplorerEntry; kind: Kind; workspaceId: number; workspaceSlug: string; selected: boolean;
		onCreate: (kind: 'folder' | 'table' | 'document', folderId: number | null) => void;
	} = $props();
	const leases = getContext<Writable<Record<string, number>>>(EDITING_LEASES_CONTEXT);
	let editing = $derived(($leases[leaseKey(kind, item.id)] ?? 0) > Date.now());
	function dragStart(event: DragEvent) { event.dataTransfer?.setData('application/x-fluxo-item', JSON.stringify({ kind, id: item.id })); }
</script>

<div role="listitem" class={`group flex min-w-0 items-center rounded-md pr-1 text-sm ${editing ? 'bg-amber-100 text-amber-950 dark:bg-amber-950/60 dark:text-amber-100' : selected ? 'bg-blue-100 text-blue-950 dark:bg-blue-950 dark:text-blue-100' : 'text-foreground hover:bg-muted/70'} ${selected && editing ? 'ring-1 ring-inset ring-amber-600 dark:ring-amber-400' : ''}`} draggable="true" ondragstart={dragStart}>
	<a class={`flex min-w-0 flex-1 items-center gap-2 px-2 py-1.5 ${selected ? 'font-semibold' : ''}`} aria-current={selected ? 'page' : undefined} href={`/workspaces/${workspaceSlug}/${slugify(item.name)}`}>
		{#if kind === 'table'}<Table2 size={15} class="shrink-0 text-emerald-700 dark:text-emerald-400" />{:else}<FileText size={15} class="shrink-0 text-blue-700 dark:text-blue-400" />{/if}
		<span class="truncate">{item.name}</span>
		{#if editing}<span class="ml-auto size-2 shrink-0 rounded-full bg-amber-600 motion-safe:animate-pulse dark:bg-amber-400" aria-hidden="true"></span><span class="sr-only">Em edição por você</span>{/if}
	</a>
	<span class="opacity-0 group-hover:opacity-100 group-focus-within:opacity-100"><EntryMenu {kind} id={item.id} name={item.name} {workspaceId} {onCreate} /></span>
</div>
