<script lang="ts">
	import { getContext, onDestroy } from 'svelte';
	import type { Writable } from 'svelte/store';
	import type { PageProps } from './$types';
	import { enhance } from '$app/forms';
	import type { Component } from 'svelte';
	import TableView from '#lib/features/table/presentation/components/TableView.svelte';
	import * as Card from '#lib/components/ui/card/index.js';
	import { EDIT_MODE_CONTEXT } from '#lib/features/workspace/presentation/edit-mode-context';
	import MarkdownContent from '#lib/features/document/presentation/components/MarkdownContent.svelte';
	let { data, form }: PageProps = $props();
	const editable = getContext<Writable<boolean>>(EDIT_MODE_CONTEXT);
	let DocumentEditor = $state<Component<{ markdown: string; onMarkdownChange: (value: string) => void }> | null>(null);
	let content = $state('');
	let saveForm = $state<HTMLFormElement>();
	let saveTimer: ReturnType<typeof setTimeout>;
	let saveStatus = $state('');
	$effect(() => { if (data.kind === 'document') content = data.item.content; });
	$effect(() => { if ($editable && data.kind === 'document' && !DocumentEditor) void import('#lib/features/document/presentation/components/DocumentEditor.svelte').then((module) => DocumentEditor = module.default); });
	$effect(() => { if (form?.saveSuccess) saveStatus = 'Salvo'; });
	function saveDocument() { clearTimeout(saveTimer); saveStatus = 'Alterações pendentes'; saveTimer = setTimeout(() => { saveStatus = 'Salvando…'; saveForm?.requestSubmit(); }, 2000); }
	onDestroy(() => { if (saveStatus === 'Alterações pendentes') { clearTimeout(saveTimer); saveForm?.requestSubmit(); } });
</script>

{#if form?.message || form?.editError}<p role="alert" class="m-5 rounded-lg bg-destructive/10 p-3 text-sm text-destructive">{form.message ?? form.editError}</p>{/if}
{#if data.kind === 'table'}
	{#key data.item.id}<TableView tableId={data.item.id} snapshot={data.snapshot} view={data.view} editable={$editable} />{/key}
{:else}
	<section class="min-h-full bg-muted/30 px-3 pb-3 pt-1 lg:px-5 lg:pb-5">
		<Card.Root class="mx-auto min-h-[78vh] max-w-4xl border bg-card shadow-sm">
			<Card.Content class="px-6 py-4 text-base leading-6 sm:px-12">
				{#if $editable}<form bind:this={saveForm} method="POST" action="?/saveDocument" use:enhance={() => async ({ result, update }) => { await update({ reset: false, invalidateAll: false }); if (result.type === 'success') saveStatus = 'Salvo'; }}><input type="hidden" name="content" bind:value={content} />{#if DocumentEditor}<DocumentEditor markdown={data.item.content} onMarkdownChange={(value) => { content = value; saveDocument(); }} />{:else}<div class="min-h-[70vh] text-sm text-muted-foreground">Carregando editor…</div>{/if}<p class="pb-4 text-xs text-muted-foreground">{saveStatus}</p></form>
				{:else if data.hasContent}<MarkdownContent html={data.html} />{:else}<span class="text-muted-foreground">Documento vazio</span>{/if}
			</Card.Content>
		</Card.Root>
	</section>
{/if}
