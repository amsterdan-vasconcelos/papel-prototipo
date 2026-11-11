<script lang="ts">
	import { ArrowDown, ArrowUp, ArrowUpDown, Ellipsis } from '@lucide/svelte';
	import { columnFilteringFeature, createTable, rowSortingFeature, tableFeatures } from '@tanstack/svelte-table';
	import type { ColumnDef } from '@tanstack/svelte-table';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import SelectField from '#lib/shared/SelectField.svelte';
	import * as Menu from '#lib/components/ui/dropdown-menu/index.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import type { TableColumn, TableSnapshot, TableView, TableRow } from '#lib/features/workspace/domain/models';
	import { kindName } from '#lib/features/table/domain/summaries';
	let { snapshot, view, editable = false, onViewChange, onAddRow, onAddColumn, onEditColumn, onDeleteRow, onDeleteColumn, cellValue, onChange }: {
		snapshot: TableSnapshot; view: TableView; editable?: boolean; onViewChange: (view: TableView) => void; onAddRow: (position: number) => void; onAddColumn: (position: number) => void;
		onEditColumn: (column: TableColumn) => void; onDeleteRow: (id: number) => void; onDeleteColumn: (id: number) => void;
		cellValue: (rowId: number, column: TableColumn) => string; onChange: (row: number, column: number, value: string) => void;
	} = $props();
	let deletingRows = $state<number[]>([]); let deletingColumns = $state<number[]>([]);
	let hoveredColumnId = $state<number | null>(null);
	const features = tableFeatures({ columnFilteringFeature, rowSortingFeature });
	let columns = $derived(snapshot.columns.map((column) => ({ id: String(column.id), accessorFn: (row: TableRow) => row.values[String(column.id)] ?? '', header: column.name, enableSorting: true, enableColumnFilter: kindName(column) === 'Select' })) as ColumnDef<typeof features, TableRow>[]);
	const table = createTable({ features, get columns() { return columns; }, get data() { return snapshot.rows; }, manualSorting: true, manualFiltering: true });
	let activeView = $derived(Boolean(view.sortColumnId || Object.keys(view.filters).length));
	function removeRow(id: number) { deletingRows = [...deletingRows, id]; setTimeout(() => onDeleteRow(id), 260); }
	function removeColumn(id: number) { deletingColumns = [...deletingColumns, id]; setTimeout(() => onDeleteColumn(id), 260); }
	function options(kind: TableColumn['kind']): string[] { return typeof kind === 'object' && 'Select' in kind ? (kind.Select.options ?? []) : []; }
	function isFormula(kind: TableColumn['kind']) { return typeof kind === 'object' && 'Formula' in kind; }
	let columnWidths = $derived(snapshot.columns.map((column) => {
		const widestCell = snapshot.rows.reduce((widest, row) => Math.max(widest, cellValue(row.id, column).length), 0);
		return `${Math.min(Math.max(widestCell + 2, column.name.length + 4, 10), 40)}ch`;
	}));
	function sortColumn(column: TableColumn) {
		const direction = view.sortColumnId !== column.id ? (['Number', 'Currency', 'Formula'].includes(kindName(column)) ? 'desc' : 'asc') : view.sortDirection === 'asc' ? 'desc' : null;
		table.setSorting(direction ? [{ id: String(column.id), desc: direction === 'desc' }] : []);
		onViewChange({ ...view, sortColumnId: direction ? column.id : null, sortDirection: direction });
	}
	function setFilter(id: number, value: string) {
		const filters = { ...view.filters }; if (value) filters[String(id)] = value; else delete filters[String(id)];
		table.getColumn(String(id))?.setFilterValue(value || undefined); onViewChange({ ...view, filters });
	}
	$effect(() => { table.setSorting(view.sortColumnId && view.sortDirection ? [{ id: String(view.sortColumnId), desc: view.sortDirection === 'desc' }] : []); table.setColumnFilters(Object.entries(view.filters).map(([id, value]) => ({ id, value }))); });
</script>

<div class="min-w-0 flex-1 overflow-auto rounded-xl border bg-card"><Table.Root class="w-max table-auto">
	<Table.Header><Table.Row><Table.Head class="w-10"></Table.Head>{#each snapshot.columns as column, index (column.id)}{@const sort = view.sortColumnId === column.id ? view.sortDirection : null}<Table.Head class={`group relative pt-6 ${deletingColumns.includes(column.id) ? 'deleting' : ''}`} onmouseenter={() => hoveredColumnId = column.id} onmouseleave={() => hoveredColumnId = null}><div class="flex items-start justify-between gap-2"><div class="min-w-0"><button class="flex items-center gap-1 text-left font-semibold" onclick={() => sortColumn(column)}>{column.name}{#if sort === 'asc'}<ArrowUp size={13} />{:else if sort === 'desc'}<ArrowDown size={13} />{:else}<ArrowUpDown size={13} class="opacity-40" />{/if}</button><span class="mt-1 block text-[10px] font-normal lowercase text-muted-foreground">{kindName(column)}</span>{#if kindName(column) === 'Select'}<SelectField class="mt-2 min-w-28" value={view.filters[String(column.id)] ?? ''} ariaLabel={`Filtrar ${column.name}`} placeholder="Todas as opções" options={[{ value: '__all__', label: 'Todas as opções' }, ...options(column.kind).map((option) => ({ value: option, label: option }))]} onValueChange={(value) => setFilter(column.id, value === '__all__' ? '' : value)} />{/if}</div>
		{#if editable}<Menu.Root><Menu.Trigger>{#snippet child({ props })}<Button {...props} variant="ghost" size="icon-xs" class={`column-menu-trigger absolute left-1/2 top-1 -translate-x-1/2 opacity-0 transition-opacity group-hover:opacity-100 focus-visible:opacity-100 ${hoveredColumnId === column.id ? 'column-menu-visible' : ''}`} aria-label={`Opções da coluna ${column.name}`}><Ellipsis size={15} /></Button>{/snippet}</Menu.Trigger><Menu.Content align="end"><Menu.Item onSelect={() => onAddColumn(index)}>Criar coluna à esquerda</Menu.Item><Menu.Item onSelect={() => onAddColumn(index + 1)}>Criar coluna à direita</Menu.Item><Menu.Item onSelect={() => onEditColumn(column)}>Editar coluna</Menu.Item><Menu.Item variant="destructive" onSelect={() => removeColumn(column.id)}>Apagar coluna</Menu.Item></Menu.Content></Menu.Root>{/if}
	</div></Table.Head>{/each}</Table.Row></Table.Header>
	<Table.Body>{#if !table.getRowModel().rows.length}<Table.Row><Table.Cell colspan={snapshot.columns.length + 1} class="py-8 text-center text-muted-foreground">{activeView ? 'Nenhuma linha corresponde aos filtros.' : 'Crie a primeira linha pelo botão acima.'}</Table.Cell></Table.Row>{/if}
	{#each table.getRowModel().rows as tableRow, index (tableRow.original.id)}{@const row = tableRow.original}<Table.Row class={`group ${deletingRows.includes(row.id) ? 'deleting' : ''}`}><Table.Cell class="w-10 px-1">{#if editable}<Menu.Root><Menu.Trigger>{#snippet child({ props })}<Button {...props} variant="ghost" size="icon-xs" class="opacity-0 transition-opacity group-hover:opacity-100 focus-visible:opacity-100" aria-label={`Opções da linha ${index + 1}`}><Ellipsis size={15} /></Button>{/snippet}</Menu.Trigger><Menu.Content align="start">{#if !activeView}<Menu.Item onSelect={() => onAddRow(index)}>Inserir linha acima</Menu.Item><Menu.Item onSelect={() => onAddRow(index + 1)}>Inserir linha abaixo</Menu.Item>{/if}<Menu.Item variant="destructive" onSelect={() => removeRow(row.id)}>Apagar linha</Menu.Item></Menu.Content></Menu.Root>{/if}</Table.Cell>
		{#each snapshot.columns as column, columnIndex (column.id)}{@const cell = cellValue(row.id, column)}<Table.Cell class={deletingColumns.includes(column.id) ? 'deleting' : ''} onmouseenter={() => hoveredColumnId = column.id} onmouseleave={() => hoveredColumnId = null}>{#if kindName(column) === 'Select'}<SelectField value={cell} placeholder="Escolha…" options={[{ value: '__empty__', label: 'Escolha…' }, ...options(column.kind).map((option) => ({ value: option, label: option }))]} disabled={!editable || isFormula(column.kind)} onValueChange={(value) => onChange(row.id, column.id, value === '__empty__' ? '' : value)} />{:else}<Input style={`width: ${columnWidths[columnIndex]}; max-width: 32rem`} value={cell} disabled={!editable || isFormula(column.kind)} inputmode={kindName(column) === 'Currency' ? 'decimal' : undefined} oninput={(event) => onChange(row.id, column.id, event.currentTarget.value)} />{/if}</Table.Cell>{/each}</Table.Row>{/each}
	</Table.Body>
</Table.Root></div>

<style>
	:global(.deleting) { background-color: color-mix(in oklab, var(--destructive) 18%, transparent); opacity: 0.4; transition: background-color 260ms ease, opacity 260ms ease; }
	:global(.column-menu-visible) { opacity: 1; }
</style>
