import { formulaCell, reduce } from './formula';
import { formatValue, parseCurrency, parseNumber } from './numbers';
import type { SummaryDefinition, SummaryExpressionToken, TableColumn, TableRow, TableSnapshot } from '#lib/features/workspace/domain/models';

export function evaluateSummary(snapshot: TableSnapshot, id: number, visiting = new Set<number>()): [number, boolean] | null {
	if (visiting.has(id)) return null;
	const definition = snapshot.summaries.find((item) => item.id === id);
	if (!definition) return null;
	visiting.add(id);
	const result = 'Table' in definition.source ? evaluateTable(snapshot, definition.source.Table) : evaluateFormula(snapshot, definition.source.Formula.expression, visiting);
	visiting.delete(id);
	return result;
}

function evaluateTable(snapshot: TableSnapshot, source: { operation: string; value_column_id: number; filter_column_id: number | null; filter_value: string }): [number, boolean] | null {
	const column = snapshot.columns.find((item) => item.id === source.value_column_id);
	if (!column) return null;
	const rows = snapshot.rows.filter((row) => source.filter_column_id === null || row.values[String(source.filter_column_id)] === source.filter_value);
	if (source.operation === 'Count') return [rows.filter((row) => countable(snapshot.columns, column, row)).length, false];
	const numbers = rows.map((row) => columnValue(snapshot.columns, column, row)).filter((item): item is [number, boolean] => item !== null);
	if (!numbers.length && source.operation !== 'Sum') return null;
	const values = numbers.map(([value]) => value);
	const total = source.operation === 'Sum' || source.operation === 'Average' ? values.reduce((sum, value) => sum + value, 0)
		: source.operation === 'Minimum' ? Math.min(...values) : Math.max(...values);
	return [source.operation === 'Average' ? total / values.length : total, numbers.some((item) => item[1])];
}

function columnValue(columns: TableColumn[], column: TableColumn, row: TableRow): [number, boolean] | null {
	const key = String(column.id); const kind = kindName(column);
	if (kind === 'Currency') { const n = parseCurrency(row.values[key] ?? ''); return n === null ? null : [n, true]; }
	if (kind === 'Number') { const n = parseNumber(row.values[key] ?? ''); return n === null ? null : [n, false]; }
	return kind === 'Formula' ? formulaCell(columns, row, column.id) : null;
}

function countable(columns: TableColumn[], column: TableColumn, row: TableRow): boolean {
	return kindName(column) === 'Formula' ? columnValue(columns, column, row) !== null : !!row.values[String(column.id)]?.trim();
}

function evaluateFormula(snapshot: TableSnapshot, expression: SummaryExpressionToken[], visiting: Set<number>): [number, boolean] | null {
	if (expression.length < 3 || expression.length % 2 === 0) return null;
	const values = expression.filter((_, index) => index % 2 === 0).map((token) => 'Summary' in token ? evaluateSummary(snapshot, token.Summary, visiting) : null);
	const operators = expression.filter((_, index) => index % 2 === 1).map((token) => 'Operator' in token ? token.Operator : null);
	return reduce(values, operators, 'all');
}

export function summaryValue(snapshot: TableSnapshot, summary: SummaryDefinition): string {
	const result = evaluateSummary(snapshot, summary.id);
	return result ? formatValue(result[0], result[1]) : '—';
}

export function summaryDescription(summary: SummaryDefinition, snapshot: TableSnapshot): string {
	if ('Formula' in summary.source) return summary.source.Formula.expression.map((token) => 'Summary' in token ? snapshot.summaries.find((item) => item.id === token.Summary)?.title ?? 'Resumo removido' : symbol(token.Operator)).join(' ');
	const columns = snapshot.columns; const source = summary.source.Table; const column = columns.find((item) => item.id === source.value_column_id);
	const names: Record<string, string> = { Sum: 'Soma', Count: 'Contagem', Average: 'Média', Minimum: 'Mínimo', Maximum: 'Máximo' };
	const filter = source.filter_column_id === null ? '' : ` · ${columns.find((item) => item.id === source.filter_column_id)?.name}: ${source.filter_value}`;
	return `${names[source.operation] ?? source.operation} de ${column?.name ?? 'coluna'}${filter}`;
}

export function kindName(column: TableColumn): string { return typeof column.kind === 'string' ? column.kind : Object.keys(column.kind)[0] ?? 'Text'; }
function symbol(operator: string) { return ({ Add: '+', Subtract: '−', Multiply: '×', Divide: '÷' } as Record<string, string>)[operator] ?? '?'; }
