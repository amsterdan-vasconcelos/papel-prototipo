<script lang="ts">
	import type { PageProps } from './$types';
	import { Check, CircleAlert } from '@lucide/svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import ThemeToggle from '#lib/shared/ThemeToggle.svelte';
	let { data }: PageProps = $props();
</script>

<svelte:head><title>Confirmação de email · Fluxo</title></svelte:head>


<main class="relative grid min-h-screen place-items-center bg-muted/40 px-5 py-12"><div class="absolute right-5 top-5"><ThemeToggle /></div>
	<Card.Root class="w-full max-w-md shadow-lg shadow-black/5">
		<Card.Header>
			{#if data.verified}<Check class="mb-3 text-primary" size={24} />{:else}<CircleAlert class="mb-3 text-destructive" size={24} />{/if}
			<Card.Title>{data.verified ? 'Email confirmado' : 'Não foi possível confirmar'}</Card.Title>
			<Card.Description>{data.message}</Card.Description>
		</Card.Header>
		<Card.Content><Button href="/login" class="w-full">Ir para entrar</Button></Card.Content>
	</Card.Root>
</main>
