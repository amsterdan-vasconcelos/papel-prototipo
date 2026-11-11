<script lang="ts">
	import { cn } from '#lib/utils.js';
	import * as Select from '#lib/components/ui/select/index.js';
	export type SelectOption = { value: string; label: string };
	let { value = $bindable(''), options, placeholder, id, name, ariaLabel, disabled = false, class: className, onValueChange }: {
		value?: string; options: SelectOption[]; placeholder?: string; id?: string; name?: string; ariaLabel?: string;
		disabled?: boolean; class?: string; onValueChange?: (value: string) => void;
	} = $props();
</script>

<Select.Root type="single" bind:value {name} {disabled} onValueChange={(next) => onValueChange?.(next)}>
	<Select.Trigger {id} aria-label={ariaLabel} class={cn('w-full', className)}>
		<Select.Value {placeholder} />
	</Select.Trigger>
	<Select.Content>
		{#each options as option (option.value)}
			<Select.Item value={option.value} label={option.label}>{option.label}</Select.Item>
		{/each}
	</Select.Content>
</Select.Root>
