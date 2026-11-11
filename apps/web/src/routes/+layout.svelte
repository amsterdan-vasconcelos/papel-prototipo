<script lang="ts">
	import favicon from '#lib/assets/favicon.svg';
	import './layout.css';
	import { setContext, untrack } from 'svelte';
	import { writable } from 'svelte/store';
	import { THEME_CONTEXT, type Theme } from '#lib/shared/theme-context';
	import type { LayoutProps } from './$types';
	import type { LayoutServerData } from './$types';
	let { children, data }: LayoutProps & { data: LayoutServerData } = $props();
	const theme = writable<Theme>(untrack(() => data.theme === 'dark' ? 'dark' : 'light'));
	setContext(THEME_CONTEXT, theme);
	$effect(() => { theme.set(data.theme === 'dark' ? 'dark' : 'light'); });
	$effect(() => { document.documentElement.classList.toggle('dark', $theme === 'dark'); });
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<meta name="theme-color" content="#f4f6f2" />
</svelte:head>

<div class="min-h-screen bg-background text-foreground" class:dark={$theme === 'dark'}>{@render children()}</div>
