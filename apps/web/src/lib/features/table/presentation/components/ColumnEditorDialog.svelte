<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import SelectField from '#lib/shared/SelectField.svelte';
	import type { ColumnFormulaToken, ColumnKind, TableColumn } from '#lib/features/workspace/domain/models';
	import ExpressionBuilder, { type ExpressionStep } from './ExpressionBuilder.svelte';
	let { open = $bindable(false), position, columns, column = null, onSave }: {
		open?: boolean; position: number; columns: TableColumn[]; column?: TableColumn | null;
		onSave: (value: { id: number | null; position: number; name: string; kind: ColumnKind }) => void;
	} = $props();
	let name = $state(''); let kind = $state('Text'); let options = $state('Entrada\nSaída');
	let firstColumn = $state<number | null>(null); let steps = $state<ExpressionStep[]>([]); let message = $state('');
	let numericColumns = $derived(columns.filter((item) => item.id !== column?.id && ['Number', 'Currency'].includes(kindName(item))));
	$effect(() => { if (open) restore(column); });
	function restore(item: TableColumn | null) {
		name = item?.name ?? ''; kind = item ? kindName(item) : 'Text'; message = '';
		if (!item) { options = 'Entrada\nSaída'; firstColumn = null; steps = []; return; }
		if (typeof item.kind === 'object' && 'Select' in item.kind) options = item.kind.Select.options.join('\n');
		if (typeof item.kind === 'object' && 'Formula' in item.kind) restoreFormula(item.kind.Formula.expression);
	}
	function restoreFormula(expression: ColumnFormulaToken[]) {
		firstColumn = expression[0] && 'Column' in expression[0] ? expression[0].Column : null;
		const result: ExpressionStep[] = [];
		for (let index = 1; index + 1 < expression.length; index += 2) {
			const operator = expression[index]; const column = expression[index + 1];
			if ('Operator' in operator && 'Column' in column) result.push({ operator: operator.Operator, valueId: column.Column });
		}
		steps = result;
	}
	function kindName(item: TableColumn) { return typeof item.kind === 'string' ? item.kind : Object.keys(item.kind)[0] ?? 'Text'; }
	function formulaTokens(): ColumnFormulaToken[] | null {
		if (!firstColumn || !steps.length || steps.some((step) => !step.valueId)) return null;
		return [{ Column: firstColumn }, ...steps.flatMap((step) => [{ Operator: step.operator } as ColumnFormulaToken, { Column: step.valueId! }])];
	}
	async function save() {
		if (!name.trim() || name.trim().length > 48) { message = 'Informe um nome de até 48 caracteres.'; return; }
		let columnKind: ColumnKind = kind;
		if (kind === 'Select') { const items = options.split('\n').map((item) => item.trim()).filter(Boolean); if (!items.length) { message = 'Adicione pelo menos uma opção.'; return; } if (items.some((item, index) => items.slice(0, index).some((existing) => existing.toLowerCase() === item.toLowerCase()))) { message = 'As opções precisam ter nomes únicos.'; return; } columnKind = { Select: { options: items } }; }
		if (kind === 'Formula') { const expression = formulaTokens(); if (!expression) { message = 'Escolha a coluna inicial e complete ao menos uma operação.'; return; } columnKind = { Formula: { expression } }; }
		onSave({ id: column?.id ?? null, position, name: name.trim(), kind: columnKind });
		open = false;
	}
</script>

<Dialog.Root bind:open><Dialog.Content>
	<Dialog.Header><Dialog.Title>{column ? 'Editar coluna' : 'Nova coluna'}</Dialog.Title><Dialog.Description>Configure o nome, o tipo e os valores da coluna.</Dialog.Description></Dialog.Header>
	<form class="max-h-[70vh] space-y-4 overflow-y-auto pr-1" onsubmit={(event) => { event.preventDefault(); save(); }}>
		<div class="space-y-2"><Label for="column-name">Nome</Label><Input id="column-name" bind:value={name} maxlength={48} required /></div>
		<div class="space-y-2"><Label for="column-kind">Tipo</Label><SelectField id="column-kind" bind:value={kind} options={['Text', 'Number', 'Currency', 'Select', 'Formula'].map((value) => ({ value, label: value }))} /></div>
		{#if kind === 'Select'}<div class="space-y-2"><Label for="column-options">Opções (uma por linha)</Label><textarea id="column-options" class="min-h-20 w-full rounded-md border bg-background p-2 text-sm" bind:value={options}></textarea></div>{/if}
		{#if kind === 'Formula'}<ExpressionBuilder choices={numericColumns.map((item) => ({ id: item.id, name: item.name }))} bind:firstId={firstColumn} bind:steps firstLabel="Primeira coluna" itemLabel="coluna" /><p class="text-xs text-muted-foreground">A operação é aplicada aos valores da mesma linha.</p>{/if}
		{#if message}<p role="alert" class="text-sm text-destructive">{message}</p>{/if}
		<Button type="submit" class="w-full">{column ? 'Salvar alteração' : 'Criar coluna'}</Button>
	</form>
</Dialog.Content></Dialog.Root>
