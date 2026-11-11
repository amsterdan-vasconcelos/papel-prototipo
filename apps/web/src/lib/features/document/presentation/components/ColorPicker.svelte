<script lang="ts">
	import { Highlighter, Type, X } from '@lucide/svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Menu from '#lib/components/ui/dropdown-menu/index.js';
	import { backgroundColors, textColors } from '#lib/features/document/domain/colors';
	let { kind, onColor, onClear }: { kind: 'text' | 'background'; onColor: (color: string) => void; onClear: () => void } = $props();
	let colors = $derived(Object.entries(kind === 'text' ? textColors : backgroundColors));
	let label = $derived(kind === 'text' ? 'Cor do texto' : 'Cor de fundo');
</script>

<Menu.Root>
	<Menu.Trigger>
		{#snippet child({ props })}
			<Button {...props} type="button" variant="ghost" size="icon-xs" aria-label={label} title={label} onmousedown={(event) => event.preventDefault()}>
				{#if kind === 'text'}<Type size={16} />{:else}<Highlighter size={16} />{/if}
			</Button>
		{/snippet}
	</Menu.Trigger>
	<Menu.Content align="center" portalProps={{ disabled: true }} class="grid w-auto min-w-0 grid-cols-5 gap-1 p-2" onCloseAutoFocus={(event) => event.preventDefault()}>
		{#each colors as [color, name]}
			<Menu.Item class="flex size-8 items-center justify-center p-1" aria-label={`${label}: ${color}`} onSelect={() => onColor(color)}>
				<span class="size-5 rounded border border-foreground/20" style={`background-color: var(--doc-${kind}-${name})`}></span>
			</Menu.Item>
		{/each}
		<Menu.Item class="flex size-8 items-center justify-center p-1" aria-label={`Remover ${label.toLowerCase()}`} onSelect={onClear}><X size={16} /></Menu.Item>
	</Menu.Content>
</Menu.Root>
