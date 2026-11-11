<script lang="ts">
	import { X } from '@lucide/svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import SelectField from '#lib/shared/SelectField.svelte';
	import type { ArithmeticOperator } from '#lib/features/workspace/domain/models';
	import OperationPicker from './OperationPicker.svelte';
	export type ExpressionStep = { operator: ArithmeticOperator; valueId: number | null };
	type Choice = { id: number; name: string };
	let { choices, firstId = $bindable(null), steps = $bindable([]), firstLabel = 'Primeiro item', itemLabel = 'Item' }: {
		choices: Choice[]; firstId?: number | null; steps?: ExpressionStep[]; firstLabel?: string; itemLabel?: string;
	} = $props();
	function append(operator: ArithmeticOperator) { steps = [...steps, { operator, valueId: null }]; }
	function update(id: number, valueId: number | null) { steps = steps.map((step, index) => index === id ? { ...step, valueId } : step); }
	function updateOperator(id: number, operator: ArithmeticOperator) { steps = steps.map((step, index) => index === id ? { ...step, operator } : step); }
</script>

<div class="space-y-3">
	<div class="space-y-1.5"><label class="text-sm font-medium" for="expression-first">{firstLabel}</label><SelectField id="expression-first" value={firstId?.toString() ?? ''} placeholder={`Escolha ${itemLabel.toLowerCase()}`} options={[{ value: '__none__', label: `Escolha ${itemLabel.toLowerCase()}` }, ...choices.map((choice) => ({ value: String(choice.id), label: choice.name }))]} onValueChange={(value) => firstId = Number(value) || null} /></div>
	{#each steps as step, index (index)}
		<div class="flex flex-col items-center gap-2">
			<div class="flex items-end gap-2"><OperationPicker value={step.operator} onChange={(operator) => updateOperator(index, operator)} /><Button type="button" size="icon-sm" variant="ghost" aria-label="Remover operação" onclick={() => steps = steps.filter((_, item) => item !== index)}><X size={14} /></Button></div>
			<SelectField value={step.valueId?.toString() ?? ''} placeholder={`Escolha ${itemLabel.toLowerCase()}`} options={[{ value: '__none__', label: `Escolha ${itemLabel.toLowerCase()}` }, ...choices.map((choice) => ({ value: String(choice.id), label: choice.name }))]} onValueChange={(value) => update(index, Number(value) || null)} />
		</div>
	{/each}
	<OperationPicker onChange={append} />
</div>
