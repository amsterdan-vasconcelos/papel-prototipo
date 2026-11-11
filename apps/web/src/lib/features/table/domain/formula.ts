import { parseCurrency, parseNumber } from './numbers';
import type { ColumnFormulaToken, TableColumn, TableRow } from '#lib/features/workspace/domain/models';

export function formulaCell(columns: TableColumn[], row: TableRow, id: number, visiting = new Set<number>()): [number, boolean] | null {
	if (visiting.has(id)) return null;
	const column = columns.find((item) => item.id === id);
	if (!column) return null;
	const kind = typeof column.kind === 'string' ? column.kind : Object.keys(column.kind)[0];
	if (kind === 'Number') { const n = parseNumber(row.values[String(id)] ?? ''); return n === null ? null : [n, false]; }
	if (kind === 'Currency') { const n = parseCurrency(row.values[String(id)] ?? ''); return n === null ? null : [n, true]; }
	if (kind !== 'Formula') return null;
	const expression = (column.kind as { Formula: { expression: ColumnFormulaToken[] } }).Formula.expression;
	if (expression.length < 3 || expression.length % 2 === 0) return null;
	visiting.add(id);
	const operands = expression.filter((_, index) => index % 2 === 0).map((token) => 'Column' in token ? formulaCell(columns, row, token.Column, visiting) : null);
	const operators = expression.filter((_, index) => index % 2 === 1).map((token) => 'Operator' in token ? token.Operator : null);
	const result = reduce(operands, operators);
	visiting.delete(id);
	return result;
}

export function reduce(values: Array<[number, boolean] | null>, operators: Array<string | null>, currencyRule: 'any' | 'all' = 'any'): [number, boolean] | null {
	if (!values.length || values.some((value) => value === null) || operators.some((operator) => operator === null)) return null;
	const reduced: [number, boolean][] = [[...values[0]!] as [number, boolean]];
	const low: string[] = [];
	for (let index = 0; index < operators.length; index++) {
		const operator = operators[index]!; const right = values[index + 1]!; const left = reduced.at(-1)!;
		if (operator === 'Multiply' || operator === 'Divide') {
			if (operator === 'Divide' && right[0] === 0) return null;
			left[0] = operator === 'Multiply' ? left[0] * right[0] : left[0] / right[0]; left[1] = currencyRule === 'any' ? left[1] || right[1] : false;
		} else { low.push(operator); reduced.push([...right] as [number, boolean]); }
	}
	let result: [number, boolean] = [...reduced[0]];
	for (let index = 0; index < low.length; index++) {
		const right = reduced[index + 1]; result[0] = low[index] === 'Add' ? result[0] + right[0] : result[0] - right[0];
		result[1] = currencyRule === 'any' ? result[1] || right[1] : result[1] && right[1];
	}
	return Number.isFinite(result[0]) ? result : null;
}
