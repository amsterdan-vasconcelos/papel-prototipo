<script lang="ts">
	import { onMount } from 'svelte';
	import 'prosekit/basic/style.css';
	import 'prosekit/basic/typography.css';
	import 'prosekit/extensions/placeholder/style.css';
	import { createEditor, jsonFromHTML, type Editor } from 'prosekit/core';
	import { ProseKit } from 'prosekit/svelte';
	import type { DocumentExtension } from '#lib/features/document/app/editor-extension';
	import { createDocumentExtension } from '#lib/features/document/app/editor-extension';
	import { markdownToEditorHtml } from '#lib/features/document/domain/markdown';
	import EditorChangeHandler from './EditorChangeHandler.svelte';
	import InlineFormatMenu from './InlineFormatMenu.svelte';
	import SlashCommandMenu from './SlashCommandMenu.svelte';
	let { markdown, onMarkdownChange }: { markdown: string; onMarkdownChange: (value: string) => void } = $props();
	let editor = $state<Editor<DocumentExtension> | null>(null);
	onMount(() => {
		const extension = createDocumentExtension();
		const content = jsonFromHTML(markdownToEditorHtml(markdown), { schema: extension.schema! });
		editor = createEditor({ extension, defaultContent: content });
	});
</script>

{#if editor}
	<ProseKit {editor}><div class="relative min-h-[70vh]">
		<div class="ProseMirror min-h-[60vh] w-full outline-none" {@attach editor.mount}></div>
		<EditorChangeHandler {onMarkdownChange} /><InlineFormatMenu /><SlashCommandMenu />
	</div></ProseKit>
{:else}<div class="min-h-[70vh] text-sm text-muted-foreground">Carregando editor…</div>{/if}

<style>
	:global(.ProseMirror h1) { font-size: 2rem; font-weight: 650; line-height: 1.2; margin: .75rem 0 .25rem; }
	:global(.ProseMirror h2) { font-size: 1.5rem; font-weight: 600; line-height: 1.3; margin: .65rem 0 .25rem; }
	:global(.ProseMirror h3) { font-size: 1.2rem; font-weight: 600; line-height: 1.3; margin: .5rem 0 .25rem; }
	:global(.ProseMirror p) { margin: .25rem 0; line-height: 1.5; }
	:global(.ProseMirror blockquote) { border-left: 3px solid var(--border); margin: 1rem 0; padding-left: 1rem; color: var(--muted-foreground); }
	:global(.ProseMirror pre) { overflow-x: auto; border-radius: .5rem; background: var(--muted); padding: 1rem; }
	:global(.ProseMirror ul) { list-style: disc; padding-left: 1.5rem; }
	:global(.ProseMirror ol) { list-style: decimal; padding-left: 1.5rem; }
	:global(.ProseMirror a) { color: var(--primary); text-decoration: underline; text-underline-offset: 3px; }
</style>
