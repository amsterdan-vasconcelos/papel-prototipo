<script lang="ts">
	let { html }: { html: string } = $props();
</script>

<article class="markdown-content">{@html html}</article>

<style>
	.markdown-content :global(h1) { font-size: 2rem; font-weight: 650; line-height: 1.2; margin: .75rem 0 .25rem; }
	.markdown-content :global(h2) { font-size: 1.5rem; font-weight: 600; line-height: 1.3; margin: .65rem 0 .25rem; }
	.markdown-content :global(h3) { font-size: 1.2rem; font-weight: 600; line-height: 1.3; margin: .5rem 0 .25rem; }
	.markdown-content :global(p) { margin: .25rem 0; line-height: 1.5; }
	.markdown-content :global(blockquote) { border-left: 3px solid var(--border); margin: 1rem 0; padding-left: 1rem; color: var(--muted-foreground); }
	.markdown-content :global(ul) { list-style: disc; padding-left: 1.5rem; }
	.markdown-content :global(ol) { list-style: decimal; padding-left: 1.5rem; }
	.markdown-content :global(ul.contains-task-list) { list-style: none; padding-left: 1.5rem; }
	.markdown-content :global(li.task-list-item > input) { margin-right: .5rem; accent-color: var(--primary); }
	.markdown-content :global(a) { color: var(--primary); text-decoration: underline; text-underline-offset: 3px; }
	.markdown-content :global(pre) { overflow-x: auto; border-radius: .5rem; background: var(--muted); padding: 1rem; }
	.markdown-content :global(code) { border-radius: .25rem; background: var(--muted); padding: .12rem .3rem; font-size: .9em; }
	.markdown-content :global(pre code) { background: transparent; padding: 0; }
</style>
