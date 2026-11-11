<script lang="ts">
	import { ArrowRight, Files, Table2, UsersRound } from '@lucide/svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import ThemeToggle from '#lib/shared/ThemeToggle.svelte';
</script>

<svelte:head>
	<title>Fluxo · Organize seu trabalho</title>
	<meta name="description" content="Tabelas e documentos organizados em espaços de trabalho compartilhados." />
</svelte:head>

<main class="min-h-screen overflow-hidden bg-background">
	<header class="mx-auto flex max-w-[1400px] items-center gap-3 px-6 py-7 lg:px-12">
		<span class="grid size-9 place-items-center rounded-xl bg-primary text-lg font-bold text-primary-foreground">F</span>
		<span class="text-sm font-semibold tracking-[0.18em]">FLUXO</span>
		<div class="ml-auto"><ThemeToggle /></div>
	</header>
	<section class="mx-auto grid min-h-[72vh] max-w-[1400px] items-center gap-12 px-6 py-14 lg:grid-cols-[1fr_0.8fr] lg:px-12">
		<div class="max-w-2xl">
			<p class="mb-5 text-xs font-semibold uppercase tracking-[0.2em] text-primary">Seu espaço de trabalho</p>
			<h1 class="text-5xl font-semibold tracking-[-0.06em] sm:text-7xl">Organize seu trabalho. <span class="text-muted-foreground">Do seu jeito.</span></h1>
			<p class="mt-6 max-w-xl text-lg leading-8 text-muted-foreground">Reúna tabelas e documentos em espaços compartilhados, com tudo no lugar e fácil de encontrar.</p>
			<Button href="/workspaces" size="lg" class="mt-9 gap-2">Entrar <ArrowRight size={17} /></Button>
		</div>
		<div class="grid gap-4 rounded-3xl border bg-card p-5 shadow-sm sm:grid-cols-2">
			<div class="rounded-2xl bg-muted/70 p-6 sm:col-span-2"><Table2 class="mb-8 text-primary" size={25} /><p class="font-medium">Tabelas flexíveis</p><p class="mt-1 text-sm text-muted-foreground">Estruture dados e cálculos em um só lugar.</p></div>
			<div class="rounded-2xl bg-muted/70 p-6"><Files class="mb-7 text-primary" size={23} /><p class="font-medium">Documentos</p><p class="mt-1 text-sm text-muted-foreground">Guarde suas notas junto ao trabalho.</p></div>
			<div class="rounded-2xl bg-muted/70 p-6"><UsersRound class="mb-7 text-primary" size={23} /><p class="font-medium">Compartilhamento</p><p class="mt-1 text-sm text-muted-foreground">Trabalhe com outras pessoas.</p></div>
		</div>
	</section>
</main>
