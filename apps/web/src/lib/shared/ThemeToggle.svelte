<script lang="ts">
	import { page } from '$app/state';
	import { getContext } from 'svelte';
	import type { Writable } from 'svelte/store';
	import { Moon, Sun } from '@lucide/svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { THEME_CONTEXT, type Theme } from './theme-context';
	const theme = getContext<Writable<Theme>>(THEME_CONTEXT);
	let pending = $state(false);
	let error = $state(false);
	async function toggle(event: SubmitEvent) {
		event.preventDefault();
		if (pending) return;
		pending = true; error = false;
		try {
			const form = event.currentTarget as HTMLFormElement;
			const response = await fetch(form.action, { method: 'POST', body: new FormData(form), headers: { accept: 'application/json' } });
			if (!response.ok) throw new Error('Falha ao alterar tema');
			const result: { theme: Theme } = await response.json(); theme.set(result.theme);
		} catch { error = true; } finally { pending = false; }
	}
</script>

<form method="POST" action="/theme" onsubmit={toggle}>
	<input type="hidden" name="return_to" value={`${page.url.pathname}${page.url.search}`} />
	<Button type="submit" variant="outline" size="icon-sm" aria-label="Alternar tema" disabled={pending}>
		{#if $theme === 'dark'}<Sun size={16} />{:else}<Moon size={16} />{/if}
	</Button>
	{#if error}<span role="alert" class="sr-only">Não foi possível alterar o tema.</span>{/if}
</form>
