import { invalidateAll } from '$app/navigation';
import type { ColumnKind, SummaryDefinition, SummarySource, TableColumn, TableRow, TableSnapshot } from '#lib/features/workspace/domain/models';
import { formulaCell } from '../domain/formula';
import { formatValue } from '../domain/numbers';
import { kindName } from '../domain/summaries';

type PendingColumn = { id: number; name: string; kind: ColumnKind; position: number };
type PendingRow = { id: number; values: Record<string, string>; position: number };
type Cell = { rowId: number; columnId: number; value: string };

export function createTableState(tableId: () => number, source: () => TableSnapshot) {
	let columns = $state<PendingColumn[]>([]); let rows = $state<PendingRow[]>([]); let summaries = $state<SummaryDefinition[]>([]);
	let deletedRows = $state<number[]>([]); let deletedColumns = $state<number[]>([]);
	let deletedSummaries = $state<number[]>([]);
	let cells = $state<Record<string, string>>({}); let writes = $state<Cell[]>([]);
	let edits = $state<Record<number, TableColumn>>({}); let status = $state('Todas as alterações salvas');
	let nextId = -1; let timer: ReturnType<typeof setTimeout>; let flushing = false; let changedDuringFlush = false;
	const rowIds = new Map<number, Promise<number>>(); const columnIds = new Map<number, Promise<number>>();
	const rowResolve = new Map<number, (id: number) => void>(); const columnResolve = new Map<number, (id: number) => void>();
	function schedule() { status = 'Alterações pendentes'; if (flushing) { changedDuringFlush = true; return; } clearTimeout(timer); timer = setTimeout(flush, 2000); }
	function path(resource: string) { return `/api/tables/${tableId()}/${resource}`; }
	async function insert(resource: string, payload: unknown) {
		const response = await fetch(path(resource), { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(payload) });
		if (!response.ok) throw new Error('Não foi possível salvar');
		return Number(((await response.json()) as { id: number }).id);
	}
	async function flush() {
		if (flushing) return; flushing = true; changedDuringFlush = false; status = 'Salvando…'; let changed = false;
		try {
			for (const id of [...deletedSummaries]) { const response = await fetch(path(`summaries/${id}`), { method: 'DELETE' }); if (!response.ok) throw new Error('O resumo é usado por outra fórmula'); deletedSummaries = deletedSummaries.filter((item) => item !== id); changed = true; }
			for (const id of [...deletedRows]) { const response = await fetch(path(`rows/${id}`), { method: 'DELETE' }); if (!response.ok) throw new Error('Não foi possível excluir a linha'); deletedRows = deletedRows.filter((item) => item !== id); writes = writes.filter((item) => item.rowId !== id); changed = true; }
			for (const id of [...deletedColumns]) { const response = await fetch(path(`columns/${id}`), { method: 'DELETE' }); if (!response.ok) throw new Error('A coluna está em uso por uma operação'); deletedColumns = deletedColumns.filter((item) => item !== id); writes = writes.filter((item) => item.columnId !== id); changed = true; }
			for (const column of [...columns]) { const final = edits[column.id] ?? column; const id = await insert('columns', { position: column.position, name: final.name, kind: final.kind }); columnResolve.get(column.id)?.(id); columnIds.set(column.id, Promise.resolve(id)); if (edits[column.id] === final) delete edits[column.id]; columns = columns.filter((item) => item.id !== column.id); changed = true; }
			for (const row of [...rows]) { const id = await insert('rows', { position: row.position }); rowResolve.get(row.id)?.(id); rowIds.set(row.id, Promise.resolve(id)); rows = rows.filter((item) => item.id !== row.id); changed = true; }
			for (const summary of [...summaries]) { await insert('summaries', { title: summary.title, source: summary.source }); summaries = summaries.filter((item) => item.id !== summary.id); changed = true; }
			for (const cell of [...writes]) { const row = await (rowIds.get(cell.rowId) ?? Promise.resolve(cell.rowId)); const column = await (columnIds.get(cell.columnId) ?? Promise.resolve(cell.columnId)); if (row > 0 && column > 0) { const response = await fetch(path('cells'), { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ row_id: row, column_id: column, value: cell.value }) }); if (!response.ok) throw new Error('Não foi possível salvar uma célula'); } writes = writes.filter((item) => key(item.rowId, item.columnId) !== key(cell.rowId, cell.columnId) || item.value !== cell.value); changed = true; }
			for (const [id, column] of Object.entries(edits)) { const actualId = await (columnIds.get(Number(id)) ?? Promise.resolve(Number(id))); const response = await fetch(path('columns'), { method: 'PUT', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ id: actualId, name: column.name, kind: column.kind }) }); if (!response.ok) throw new Error('Não foi possível salvar a coluna'); delete edits[Number(id)]; changed = true; }
			status = 'Todas as alterações salvas'; if (changed) await invalidateAll();
		} catch (error) { status = error instanceof Error ? error.message : 'Não foi possível salvar'; if (changed) await invalidateAll(); }
		finally { flushing = false; if (changedDuringFlush) schedule(); }
	}
	function key(row: number, column: number) { return `${row}:${column}`; }
	async function flushNow() { clearTimeout(timer); while (flushing) await new Promise((resolve) => setTimeout(resolve, 20)); clearTimeout(timer); await flush(); }
	function addRow(position: number) { const id = nextId--; const values = Object.fromEntries(currentSnapshot.columns.map((column) => [String(column.id), ''])); rows = [...rows, { id, values, position }]; rowIds.set(id, new Promise((resolve) => rowResolve.set(id, resolve))); schedule(); }
	function addColumn(position: number, name: string, kind: ColumnKind) { const id = nextId--; columns = [...columns, { id, name, kind, position }]; columnIds.set(id, new Promise((resolve) => columnResolve.set(id, resolve))); schedule(); }
	function addSummary(title: string, source: SummarySource) { summaries = [...summaries, { id: nextId--, title, source }]; schedule(); }
	function deleteSummary(id: number) { const used = currentSnapshot.summaries.some((item) => 'Formula' in item.source && item.source.Formula.expression.some((token) => 'Summary' in token && token.Summary === id)); if (used) { status = 'Este resumo é usado por outra fórmula. Remova primeiro os cartões dependentes.'; return; } if (id < 0) summaries = summaries.filter((item) => item.id !== id); else deletedSummaries = [...deletedSummaries, id]; schedule(); }
	function deleteRow(id: number) { if (id < 0) { rows = rows.filter((item) => item.id !== id); rowResolve.get(id)?.(0); writes = writes.filter((item) => item.rowId !== id); } else deletedRows = [...deletedRows, id]; schedule(); }
	function deleteColumn(id: number) { if (id < 0) { columns = columns.filter((item) => item.id !== id); columnResolve.get(id)?.(0); writes = writes.filter((item) => item.columnId !== id); } else deletedColumns = [...deletedColumns, id]; schedule(); }
	function change(rowId: number, columnId: number, value: string) { cells = { ...cells, [key(rowId, columnId)]: value }; writes = [...writes.filter((item) => key(item.rowId, item.columnId) !== key(rowId, columnId)), { rowId, columnId, value }]; schedule(); }
	function updateColumn(column: TableColumn) { edits = { ...edits, [column.id]: column }; schedule(); }
	function liveRows(base: TableRow[], cols: TableColumn[]) { const result = [...base]; for (const row of [...rows].sort((a, b) => a.position - b.position || b.id - a.id)) result.splice(Math.min(row.position, result.length), 0, { id: row.id, values: row.values }); return result.map((row) => ({ ...row, values: Object.fromEntries(cols.map((col) => [String(col.id), cells[key(row.id, col.id)] ?? row.values[String(col.id)] ?? ''])) })); }
	const currentSnapshot = $derived.by(() => { const base = source(); const cols = base.columns.filter((item) => !deletedColumns.includes(item.id)).map((item) => edits[item.id] ?? item); for (const item of [...columns].sort((a, b) => a.position - b.position || b.id - a.id)) cols.splice(Math.min(item.position, cols.length), 0, edits[item.id] ?? { id: item.id, name: item.name, kind: item.kind }); return { ...base, columns: cols, rows: liveRows(base.rows.filter((item) => !deletedRows.includes(item.id)), cols), summaries: [...base.summaries.filter((item) => !deletedSummaries.includes(item.id)), ...summaries] }; });
	function cellValue(rowId: number, column: TableColumn) { if (kindName(column) === 'Formula') { const row = currentSnapshot.rows.find((item) => item.id === rowId); const value = row && formulaCell(currentSnapshot.columns, row, column.id); return value ? formatValue(value[0], value[1]) : '—'; } return cells[key(rowId, column.id)] ?? currentSnapshot.rows.find((row) => row.id === rowId)?.values[String(column.id)] ?? ''; }
	return { get currentSnapshot() { return currentSnapshot; }, get status() { return status; }, addRow, addColumn, addSummary, deleteSummary, deleteRow, deleteColumn, change, updateColumn, cellValue, flushNow };
}
