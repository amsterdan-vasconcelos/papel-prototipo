<script lang="ts">
	import { X } from '@lucide/svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import type { SummaryDefinition, TableSnapshot } from '#lib/features/workspace/domain/models';
	import { summaryDescription, summaryValue } from '#lib/features/table/domain/summaries';
	let { summary, snapshot, onDelete, editable = false }: { summary: SummaryDefinition; snapshot: TableSnapshot; onDelete: (id: number) => void; editable?: boolean } = $props();
	async function remove() {
		onDelete(summary.id);
	}
</script>

<Card.Root class="relative min-w-0 gap-3">
	<Card.Header class="pb-0"><Card.Title class="pr-8 text-sm font-medium text-muted-foreground">{summary.title}</Card.Title>
		{#if editable}<Button variant="ghost" size="icon-sm" class="absolute right-3 top-3" aria-label={`Excluir resumo ${summary.title}`} onclick={remove}><X size={15} /></Button>{/if}
	</Card.Header>
	<Card.Content><p class="text-2xl font-semibold tracking-tight">{summaryValue(snapshot, summary)}</p><p class="mt-2 text-xs text-muted-foreground">{summaryDescription(summary, snapshot)}</p></Card.Content>
</Card.Root>
