<script lang="ts">
	import { onMount } from 'svelte';
	import { get } from 'svelte/store';
	import { AlignLeft, Code2, Heading1, Heading2, Heading3, List, ListChecks, ListOrdered, Minus, Quote } from '@lucide/svelte';
	import { useEditor } from 'prosekit/svelte';
	import type { Readable } from 'svelte/store';
	import type { Editor } from 'prosekit/core';
	import type { DocumentExtension } from '#lib/features/document/app/editor-extension';
	import { AutocompleteItem, AutocompletePopup, AutocompletePositioner, AutocompleteRoot } from 'prosekit/svelte/autocomplete';
	const editor = useEditor() as Readable<Editor<DocumentExtension>>;
	const slash = /(?<!\S)\/(.*)$/u;
	let menuOpen = false;
	function runCommand(command: () => unknown) {
		command();
		get(editor).view.focus();
	}
	onMount(() => {
		const view = get(editor).view.dom;
		const handleKey = (event: KeyboardEvent) => {
			const popup = view.ownerDocument.querySelector<HTMLElement>('.slash-command-popup');
			if (!menuOpen || !popup || !(event.target instanceof Node)) return;
			if (!view.contains(event.target) && !popup.contains(event.target) && event.target !== view.ownerDocument.body) return;
			const items = [...popup.querySelectorAll<HTMLElement>('[role="option"]')].filter((item) => getComputedStyle(item).display !== 'none');
			if (!items.length) return;
			const current = items.findIndex((item) => item.dataset.menuCurrent === 'true');
			const move = (step: number) => {
				event.preventDefault(); event.stopImmediatePropagation();
				const next = current < 0 ? (step > 0 ? 0 : items.length - 1) : (current + step + items.length) % items.length;
				items.forEach((item, index) => { item.dataset.menuCurrent = String(index === next); });
				const list = popup.querySelector<HTMLElement>('.slash-command-list');
				if (!list) return;
				const itemRect = items[next].getBoundingClientRect();
				const listRect = list.getBoundingClientRect();
				if (itemRect.top < listRect.top) list.scrollTop += itemRect.top - listRect.top;
				else if (itemRect.bottom > listRect.bottom) list.scrollTop += itemRect.bottom - listRect.bottom;
			};
			if (event.key === 'ArrowDown' || (event.key === 'Tab' && !event.shiftKey)) move(1);
			else if (event.key === 'ArrowUp' || (event.key === 'Tab' && event.shiftKey)) move(-1);
			else if (event.key === 'Enter' && current >= 0) { event.preventDefault(); event.stopImmediatePropagation(); items[current].click(); }
		};
		view.ownerDocument.addEventListener('keydown', handleKey, true);
		return () => view.ownerDocument.removeEventListener('keydown', handleKey, true);
	});
</script>

<AutocompleteRoot regex={slash} onOpenChange={(event) => { menuOpen = event.detail; }}>
	<AutocompletePositioner class="z-50">
		<AutocompletePopup class="slash-command-popup w-64 rounded-lg text-popover-foreground shadow-lg">
		<div class="slash-command-list">
			<AutocompleteItem value="Título 1" class="slash-command-item" onSelect={() => runCommand(() => $editor.commands.toggleHeading({ level: 1 }))}><Heading1 size={16} /><span>Título 1</span></AutocompleteItem>
			<AutocompleteItem value="Título 2" class="slash-command-item" onSelect={() => runCommand(() => $editor.commands.toggleHeading({ level: 2 }))}><Heading2 size={16} /><span>Título 2</span></AutocompleteItem>
			<AutocompleteItem value="Título 3" class="slash-command-item" onSelect={() => runCommand(() => $editor.commands.toggleHeading({ level: 3 }))}><Heading3 size={16} /><span>Título 3</span></AutocompleteItem>
			<AutocompleteItem value="Parágrafo" class="slash-command-item" onSelect={() => runCommand(() => $editor.commands.setBlockType({ type: 'paragraph' }))}><AlignLeft size={16} /><span>Parágrafo</span></AutocompleteItem>
			<AutocompleteItem value="Citação" class="slash-command-item" onSelect={() => runCommand(() => $editor.commands.toggleBlockquote())}><Quote size={16} /><span>Citação</span></AutocompleteItem>
			<AutocompleteItem value="Lista não ordenada" class="slash-command-item" onSelect={() => runCommand(() => $editor.commands.toggleList({ kind: 'bullet' }))}><List size={16} /><span>Lista não ordenada</span></AutocompleteItem>
			<AutocompleteItem value="Lista ordenada" class="slash-command-item" onSelect={() => runCommand(() => $editor.commands.toggleList({ kind: 'ordered' }))}><ListOrdered size={16} /><span>Lista ordenada</span></AutocompleteItem>
			<AutocompleteItem value="Lista de tarefas" class="slash-command-item" onSelect={() => runCommand(() => $editor.commands.toggleList({ kind: 'task' }))}><ListChecks size={16} /><span>Lista de tarefas</span></AutocompleteItem>
			<AutocompleteItem value="Bloco de código" class="slash-command-item" onSelect={() => runCommand(() => $editor.commands.toggleCodeBlock())}><Code2 size={16} /><span>Bloco de código</span></AutocompleteItem>
			<AutocompleteItem value="Divisor" class="slash-command-item" onSelect={() => runCommand(() => $editor.commands.insertHorizontalRule())}><Minus size={16} /><span>Divisor</span></AutocompleteItem>
		</div>
		</AutocompletePopup>
	</AutocompletePositioner>
</AutocompleteRoot>

