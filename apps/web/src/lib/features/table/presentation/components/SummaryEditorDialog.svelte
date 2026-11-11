<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import SelectField from '#lib/shared/SelectField.svelte';
	import ExpressionBuilder, { type ExpressionStep } from './ExpressionBuilder.svelte';
	import type { SummarySource, TableColumn, TableSnapshot } from '#lib/features/workspace/domain/models';
	let { open = $bindable(false), snapshot, onSave }: { open?: boolean; snapshot: TableSnapshot; onSave: (title: string, source: SummarySource) => void } = $props();
	let title = $state(''); let sourceKind = $state('table'); let operation = $state('Sum');
	let valueColumn = $state<number | null>(null); let filterColumn = $state<number | null>(null); let filterValue = $state('');
	let firstSummary = $state<number | null>(null); let steps = $state<ExpressionStep[]>([]); let message = $state('');
	let valueColumns = $derived(snapshot.columns.filter((column) => operation === 'Count' || ['Number', 'Currency'].includes(kindName(column))));
	let filter = $derived(snapshot.columns.find((column) => column.id === filterColumn));
	$effect(() => { if (open) reset(); });
	function reset() { title = ''; sourceKind = 'table'; operation = 'Sum'; valueColumn = null; filterColumn = null; filterValue = ''; firstSummary = snapshot.summaries[0]?.id ?? null; steps = []; message = ''; }
	function kindName(column: TableColumn) { return typeof column.kind === 'string' ? column.kind : Object.keys(column.kind)[0] ?? 'Text'; }
	function expression(): SummarySource | null {
		if (sourceKind === 'formula') {
			if (!firstSummary || !steps.length || steps.some((step) => !step.valueId)) return null;
			return { Formula: { expression: [{ Summary: firstSummary }, ...steps.flatMap((step) => [{ Operator: step.operator }, { Summary: step.valueId! }])] } };
		}
		if (!valueColumn || (filterColumn && !filterValue)) return null;
		return { Table: { operation, value_column_id: valueColumn, filter_column_id: filterColumn, filter_value: filterValue } } as SummarySource;
	}
	async function save() {
		const source = expression();
		if (!title.trim() || title.length > 48) { message = 'Informe um título de até 48 caracteres.'; return; }
		if (!source) { message = sourceKind === 'formula' ? 'Escolha um resumo inicial e complete ao menos uma operação.' : 'Escolha a coluna e complete o filtro.'; return; }
		onSave(title.trim(), source);
		open = false;
	}
</script>

<Dialog.Root bind:open><Dialog.Content>
	<Dialog.Header><Dialog.Title>Criar resumo</Dialog.Title><Dialog.Description>Monte um cartão a partir dos valores da tabela ou de outros resumos.</Dialog.Description></Dialog.Header>
	<form class="max-h-[70vh] space-y-4 overflow-y-auto pr-1" onsubmit={(event) => { event.preventDefault(); save(); }}>
		<div class="space-y-2"><Label for="summary-title">Título do cartão</Label><Input id="summary-title" bind:value={title} maxlength={48} placeholder="Ex.: Total de entradas" required /></div>
		<div class="space-y-2"><Label for="summary-source">Calcular usando</Label><SelectField id="summary-source" bind:value={sourceKind} options={[{ value: 'table', label: 'Dados da tabela' }, { value: 'formula', label: 'Outros resumos' }]} /></div>
		{#if sourceKind === 'table'}
			<div class="space-y-2"><Label for="summary-operation">Operação</Label><SelectField id="summary-operation" bind:value={operation} options={[{ value: 'Sum', label: 'Soma' }, { value: 'Count', label: 'Contagem' }, { value: 'Average', label: 'Média' }, { value: 'Minimum', label: 'Mínimo' }, { value: 'Maximum', label: 'Máximo' }]} /></div>
			<div class="space-y-2"><Label for="summary-column">Coluna</Label><SelectField id="summary-column" value={valueColumn?.toString() ?? ''} placeholder="Escolha uma coluna" options={valueColumns.map((column) => ({ value: String(column.id), label: column.name }))} onValueChange={(value) => valueColumn = Number(value) || null} /></div>
			<div class="space-y-2"><Label for="summary-filter">Filtrar registros (opcional)</Label><SelectField id="summary-filter" value={filterColumn?.toString() ?? ''} placeholder="Sem filtro" options={[{ value: '__none__', label: 'Sem filtro' }, ...snapshot.columns.map((column) => ({ value: String(column.id), label: column.name }))]} onValueChange={(value) => filterColumn = value === '__none__' ? null : Number(value) || null} /></div>
			{#if filterColumn && filter}<div class="space-y-2"><Label for="summary-filter-value">Valor do filtro</Label>{#if typeof filter.kind === 'object' && 'Select' in filter.kind}<SelectField id="summary-filter-value" value={filterValue} placeholder="Escolha um valor" options={[{ value: '__none__', label: 'Escolha um valor' }, ...filter.kind.Select.options.map((option) => ({ value: option, label: option }))]} onValueChange={(value) => filterValue = value === '__none__' ? '' : value} />{:else}<Input id="summary-filter-value" bind:value={filterValue} placeholder="Valor exato" />{/if}</div>{/if}
		{:else}
			<ExpressionBuilder choices={snapshot.summaries.map((item) => ({ id: item.id, name: item.title }))} bind:firstId={firstSummary} bind:steps firstLabel="Primeiro resumo" itemLabel="resumo" />
			{#if !snapshot.summaries.length}<p class="text-xs text-muted-foreground">Crie primeiro um resumo usando dados da tabela.</p>{/if}
		{/if}
		{#if message}<p role="alert" class="text-sm text-destructive">{message}</p>{/if}
		<Button type="submit" class="w-full">Criar resumo</Button>
	</form>
</Dialog.Content></Dialog.Root>
