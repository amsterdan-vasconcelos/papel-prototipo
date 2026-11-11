export function parseNumber(value: string): number | null {
	const text = value.trim().replace(/[R$\s]/g, '');
	const normalized = text.includes(',') ? text.replace(/\./g, '').replace(',', '.') : text;
	const number = Number(normalized);
	return Number.isFinite(number) ? number : null;
}

export function parseCurrency(value: string): number | null {
	const amount = parseNumber(value);
	return amount === null ? null : Math.round(amount * 100) / 100;
}

export function formatValue(value: number, currency: boolean): string {
	return new Intl.NumberFormat('pt-BR', currency
		? { style: 'currency', currency: 'BRL' }
		: { minimumFractionDigits: 2, maximumFractionDigits: 2 }).format(value);
}
