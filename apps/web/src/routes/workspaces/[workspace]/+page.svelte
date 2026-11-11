<script lang="ts">
	import type { PageProps } from './$types';
	import * as Card from '#lib/components/ui/card/index.js';
	let { data, form }: PageProps = $props();
</script>

<section class="mx-auto max-w-5xl px-4 pb-6 pt-2 lg:px-6 lg:pb-8">
	{#if form?.message}<p role="alert" class="mb-5 rounded-lg bg-destructive/10 p-3 text-sm text-destructive">{form.message}</p>{/if}
	<p class="text-xs font-semibold uppercase tracking-[0.18em] text-primary">Workspace</p>
	<h1 class="mt-3 text-4xl font-semibold tracking-tight">{data.overview.workspace.name}</h1>
	<p class="mt-3 text-muted-foreground">Escolha uma tabela ou documento no explorer, ou crie um novo.</p>
	<Card.Root class="mt-10 max-w-xl"><Card.Content class="py-8 text-sm text-muted-foreground">Os itens deste espaço aparecem no explorer à esquerda.</Card.Content></Card.Root>
</section>
