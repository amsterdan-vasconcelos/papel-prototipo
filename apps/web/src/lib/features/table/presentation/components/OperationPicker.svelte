<script lang="ts">
	import { Divide, Minus, Plus, X } from '@lucide/svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Menu from '#lib/components/ui/dropdown-menu/index.js';
	import type { ArithmeticOperator } from '#lib/features/workspace/domain/models';
	let { value = null, onChange, label = 'OPERAÇÃO' }: { value?: ArithmeticOperator | null; onChange: (operator: ArithmeticOperator) => void; label?: string } = $props();
	const options = [
		{ value: 'Add', title: 'Somar', Icon: Plus }, { value: 'Subtract', title: 'Subtrair', Icon: Minus },
		{ value: 'Multiply', title: 'Multiplicar', Icon: X }, { value: 'Divide', title: 'Dividir', Icon: Divide }
	] as const;
	let selected = $derived(options.find((item) => item.value === value));
</script>

<div class="flex flex-col items-center gap-1">
	<span class="text-[10px] font-semibold tracking-[0.12em] text-muted-foreground">{label}</span>
	<Menu.Root>
		<Menu.Trigger>{#snippet child({ props })}<Button {...props} type="button" variant="outline" size="icon" aria-label="Escolher operação">{#if selected}<selected.Icon size={17} />{:else}<Plus size={17} />{/if}</Button>{/snippet}</Menu.Trigger>
		<Menu.Content align="center" class="grid grid-cols-4 gap-1 p-2">
			{#each options as option}<Menu.Item onSelect={() => onChange(option.value)}><span title={option.title} aria-label={option.title}><option.Icon size={17} /></span></Menu.Item>{/each}
		</Menu.Content>
	</Menu.Root>
</div>
