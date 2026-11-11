<script lang="ts">
	import { useDocChange, useEditor } from 'prosekit/svelte';
	import { htmlToMarkdown } from '#lib/features/document/domain/markdown';
	let { onMarkdownChange }: { onMarkdownChange: (markdown: string) => void } = $props();
	const editor = useEditor();
	useDocChange(() => onMarkdownChange(htmlToMarkdown($editor.getDocHTML())));
</script>
