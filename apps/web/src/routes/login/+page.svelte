<script lang="ts">
	import { ArrowLeft } from '@lucide/svelte';
	import type { Infer, SuperValidated } from 'sveltekit-superforms';
	import { loginSchema, registerSchema } from '#lib/features/auth/domain/forms';
	import type { PageProps } from './$types';
	import LoginForm from '#lib/features/auth/presentation/components/LoginForm.svelte';
	import RegisterForm from '#lib/features/auth/presentation/components/RegisterForm.svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import ThemeToggle from '#lib/shared/ThemeToggle.svelte';
	let { data, form }: PageProps = $props();
	let activeTab = $state('login');
	$effect(() => { if (form?.activeTab) activeTab = form.activeTab; });
	const loginForm = $derived((form?.loginForm as SuperValidated<Infer<typeof loginSchema>> | undefined) ?? data.loginForm);
	const registerForm = $derived((form?.registerForm as SuperValidated<Infer<typeof registerSchema>> | undefined) ?? data.registerForm);
</script>

<svelte:head><title>Entrar ou criar conta · Fluxo</title></svelte:head>

<main class="grid min-h-screen place-items-center bg-muted/40 px-5 py-12">
	<div class="w-full max-w-md">
		<div class="mb-5 flex items-center justify-between"><Button href="/" variant="ghost" class="gap-2 text-muted-foreground"><ArrowLeft size={16} /> Início</Button><ThemeToggle /></div>
		<Card.Root class="border-border/70 shadow-lg shadow-black/5">
			<Card.Header class="space-y-2 pb-5">
				<p class="text-xs font-semibold uppercase tracking-[0.18em] text-primary">Fluxo</p>
				<Card.Title class="text-2xl">Acesse seu espaço</Card.Title>
				<Card.Description>Entre na sua conta ou crie uma nova.</Card.Description>
			</Card.Header>
			<Card.Content>
				<Tabs.Root bind:value={activeTab}>
					<Tabs.List class="mb-6 grid w-full grid-cols-2">
						<Tabs.Trigger value="login">Entrar</Tabs.Trigger>
						<Tabs.Trigger value="register">Criar conta</Tabs.Trigger>
					</Tabs.List>
					<Tabs.Content value="login"><LoginForm initialForm={loginForm} /></Tabs.Content>
					<Tabs.Content value="register"><RegisterForm initialForm={registerForm} /></Tabs.Content>
				</Tabs.Root>
			</Card.Content>
		</Card.Root>
	</div>
</main>
