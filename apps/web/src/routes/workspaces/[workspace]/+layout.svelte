<script lang="ts">
	import { page } from '$app/state';
	import { setContext } from 'svelte';
	import { writable } from 'svelte/store';
	import { Maximize2, Minimize2 } from '@lucide/svelte';
	import type { LayoutProps } from './$types';
	import type { PageData as EntryData } from './[entry]/$types';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Sidebar from '#lib/components/ui/sidebar/index.js';
	import * as Avatar from '#lib/components/ui/avatar/index.js';
	import ExplorerTree from '#lib/features/workspace/presentation/components/ExplorerTree.svelte';
	import ThemeToggle from '#lib/shared/ThemeToggle.svelte';
	import EditModeBar from '#lib/features/workspace/presentation/components/EditModeBar.svelte';
	import ExplorerEditingSync from '#lib/features/workspace/presentation/components/ExplorerEditingSync.svelte';
	import { EDIT_MODE_CONTEXT, EDITING_LEASES_CONTEXT, leaseKey } from '#lib/features/workspace/presentation/edit-mode-context';
	let { data, children }: LayoutProps = $props();
	let selected = $derived(page.params.entry ?? '');
	let entry = $derived(page.data as Partial<EntryData>);
	let focusMode = $state(false);
	$effect(() => { if (!selected) focusMode = false; });
	const editable = writable(false);
	const leases = writable<Record<string, number>>({});
	setContext(EDIT_MODE_CONTEXT, editable);
	setContext(EDITING_LEASES_CONTEXT, leases);
	function updateEditable(kind: 'table' | 'document', id: number, enabled: boolean, expiresAt?: number | null) {
		editable.set(enabled);
		leases.update((current) => { const next = { ...current }; const key = leaseKey(kind, id); if (enabled && expiresAt) next[key] = expiresAt * 1000; else delete next[key]; return next; });
	}
</script>

<svelte:head><meta name="theme-color" content="#ffffff" /></svelte:head>

<main class="flex h-[100svh] flex-col overflow-hidden bg-background">
	<ExplorerEditingSync workspaceId={data.overview.workspace.id} />
	<Sidebar.Provider class={`relative mx-auto flex min-h-0 w-full flex-1 flex-col overflow-hidden ${focusMode ? 'max-w-none' : 'max-w-[1600px]'}`} style="--sidebar-top-offset: 3.5rem;">
		{#if !focusMode}
		<header class="z-10 flex h-14 w-full shrink-0 items-center justify-between border-b bg-background px-4">
			<div class="flex items-center gap-3">
				<a href="/workspaces" class="flex items-center gap-3 font-semibold tracking-[0.14em]"><span class="grid size-8 place-items-center rounded-lg bg-primary text-primary-foreground">F</span>FLUXO</a>
				<Button href="/workspaces" variant="ghost" size="sm">Workspaces</Button>
			</div>
			<ThemeToggle />
		</header>
		{/if}
		<div class="flex min-h-0 flex-1 overflow-hidden">
			<div style:display={focusMode ? 'none' : 'contents'}>
			<ExplorerTree overview={data.overview} workspaces={data.workspaces} workspaceSlug={data.workspaceSlug} user={data.user} {selected} />
			</div>
			<Sidebar.Inset class="min-h-0 w-full min-w-0 overflow-y-auto">
				<div class="sticky top-0 z-20 flex min-h-9 shrink-0 items-center gap-2 border-b bg-background/95 px-2 py-1 backdrop-blur">
					{#if !focusMode}
					<Sidebar.Trigger aria-label="Recolher ou mostrar explorer" title="Recolher ou mostrar explorer" />
					{/if}
					{#if selected && entry.kind && entry.item && entry.editing}
						{#key `${entry.kind}-${entry.item.id}`}<EditModeBar state={entry.editing} kind={entry.kind} id={entry.item.id} isOwner={entry.isOwner ?? false} canEdit={entry.canEdit ?? false} userId={data.user?.id ?? ''} onEditableChange={(value, expiresAt, kind, id) => updateEditable(kind, id, value, expiresAt)} />{/key}
						<Button type="button" variant="ghost" size="icon-sm" aria-label={focusMode ? 'Sair do modo de foco' : 'Expandir conteúdo'} title={focusMode ? 'Sair do modo de foco' : 'Expandir conteúdo'} aria-pressed={focusMode} onclick={() => focusMode = !focusMode}>{#if focusMode}<Minimize2 size={16} />{:else}<Maximize2 size={16} />{/if}</Button>
					{/if}
				</div>
				{@render children()}
			</Sidebar.Inset>
		</div>
	</Sidebar.Provider>
</main>
