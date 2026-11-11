<script lang="ts">
	import { onDestroy } from 'svelte';
	import { goto } from '$app/navigation';
	import { Plus } from '@lucide/svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import type { TableColumn, TableSnapshot, TableView } from '#lib/features/workspace/domain/models';
	import type { ColumnKind } from '#lib/features/workspace/domain/models';
	import type { SummarySource } from '#lib/features/workspace/domain/models';
	import { createTableState } from '#lib/features/table/app/table-state.svelte';
	import ColumnEditorDialog from './ColumnEditorDialog.svelte';
	import DataTable from './DataTable.svelte';
	import SummaryEditorDialog from './SummaryEditorDialog.svelte';
	import SummaryCard from './SummaryCard.svelte';
	let { tableId, snapshot, view, editable = false }: { tableId: number; snapshot: TableSnapshot; view: TableView; editable?: boolean } = $props();
	let columnDialog = $state(false);
	let summaryDialog = $state(false);
	let editingColumn = $state<TableColumn | null>(null);
	let columnPosition = $state(0);
	const editor = createTableState(() => tableId, () => snapshot);
	onDestroy(() => { void editor.flushNow(); });
	let currentSnapshot = $derived(editor.currentSnapshot);
	let status = $derived(editor.status);
	let activeView = $derived(Boolean(view.sortColumnId || Object.keys(view.filters).length));
	function addColumn(position: number) { editingColumn = null; columnPosition = position; columnDialog = true; }
	function editColumn(column: TableColumn) { editingColumn = column; columnPosition = snapshot.columns.findIndex((item) => item.id === column.id); columnDialog = true; }
	function saveColumn(value: { id: number | null; position: number; name: string; kind: ColumnKind }) { if (value.id === null) editor.addColumn(value.position, value.name, value.kind); else editor.updateColumn({ id: value.id, name: value.name, kind: value.kind }); }
	function saveSummary(title: string, source: SummarySource) { editor.addSummary(title, source); }
	function changeView(next: TableView) {
		const url = new URL(window.location.href);
		url.searchParams.delete('sort_column_id');
		url.searchParams.delete('sort_direction');
		url.searchParams.delete('sort');
		url.searchParams.delete('direction');
		if (next.sortColumnId && next.sortDirection) {
			const column = snapshot.columns.find((item) => item.id === next.sortColumnId);
			if (column) { url.searchParams.set('sort', column.name.toLowerCase()); url.searchParams.set('direction', next.sortDirection); }
		}
		url.searchParams.delete('filters');
		url.searchParams.delete('filter');
		url.searchParams.delete('option');
		for (const [id, value] of Object.entries(next.filters)) {
			const column = snapshot.columns.find((item) => String(item.id) === id);
			if (column) {
				url.searchParams.append('filter', column.name.toLowerCase());
				url.searchParams.append('option', value);
			}
		}
		void goto(url, { replace: true, reset: false });
	}
</script>

<section class="flex min-h-full flex-col px-3 pb-3 pt-1 lg:px-5 lg:pb-5">
	<section class="mb-8">
		<div class="mb-3 flex items-center justify-between gap-3"><h1 class="text-lg font-medium">SUMÁRIO</h1>{#if editable}<Button variant="outline" size="sm" class="gap-2" onclick={() => summaryDialog = true}><Plus size={15} /> Criar resumo</Button>{/if}</div>
		{#if snapshot.summaries.length}
			<div class="grid gap-3 md:grid-cols-2 xl:grid-cols-3">{#each currentSnapshot.summaries as summary (summary.id)}<SummaryCard {summary} snapshot={currentSnapshot} onDelete={editor.deleteSummary} {editable} />{/each}</div>
		{:else}<p class="rounded-lg border border-dashed px-4 py-5 text-sm text-muted-foreground">Crie cartões de resumo a partir dos dados da tabela.</p>{/if}
	</section>
	<div class="mb-3 flex flex-wrap items-center justify-between gap-4"><h2 class="text-lg font-medium">Tabela</h2><p class="text-xs text-muted-foreground" aria-live="polite">{status}</p></div>
	{#if editable && snapshot.total_rows === 0 && !Object.keys(view.filters).length && !view.sortColumnId}<div class="mb-4 flex justify-end"><Button variant="outline" size="sm" class="gap-2" onclick={() => editor.addRow(0)}><Plus size={15} /> Adicionar primeira linha</Button></div>{/if}
	<DataTable snapshot={currentSnapshot} {view} {editable} onViewChange={changeView} onAddRow={(position) => editor.addRow(activeView ? snapshot.total_rows : position)} onAddColumn={addColumn} onEditColumn={editColumn} onDeleteRow={editor.deleteRow} onDeleteColumn={editor.deleteColumn} cellValue={editor.cellValue} onChange={editor.change} />
	{#if editable}<ColumnEditorDialog bind:open={columnDialog} position={columnPosition} columns={currentSnapshot.columns} column={editingColumn} onSave={saveColumn} />
	<SummaryEditorDialog bind:open={summaryDialog} {snapshot} onSave={saveSummary} />{/if}
</section>
