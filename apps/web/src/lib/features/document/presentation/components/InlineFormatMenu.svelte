<script lang="ts">
	import { Bold, Code2, Italic, Quote } from '@lucide/svelte';
	import { useEditor } from 'prosekit/svelte';
	import type { Readable } from 'svelte/store';
	import type { Editor } from 'prosekit/core';
	import type { DocumentExtension } from '#lib/features/document/app/editor-extension';
	import { InlinePopoverPopup, InlinePopoverPositioner, InlinePopoverRoot } from 'prosekit/svelte/inline-popover';
	import { Button } from '#lib/components/ui/button/index.js';
	import ColorPicker from './ColorPicker.svelte';
	import LinkDialog from './LinkDialog.svelte';
	const editor = useEditor() as Readable<Editor<DocumentExtension>>;
	function keepSelection(event: MouseEvent) { event.preventDefault(); }
	function applyColor(command: () => unknown) { command(); $editor.view.focus(); }
</script>

<InlinePopoverRoot defaultOpen>
	<InlinePopoverPositioner class="z-50">
		<InlinePopoverPopup class="flex max-w-[min(92vw,34rem)] flex-wrap items-center gap-1 rounded-lg border bg-popover p-2 text-popover-foreground shadow-lg">
			<Button variant="ghost" size="icon-xs" aria-label="Negrito" title="Negrito" onmousedown={keepSelection} onclick={() => $editor.commands.toggleBold()}><Bold size={16} /></Button>
			<Button variant="ghost" size="icon-xs" aria-label="Itálico" title="Itálico" onmousedown={keepSelection} onclick={() => $editor.commands.toggleItalic()}><Italic size={16} /></Button>
			<Button variant="ghost" size="icon-xs" aria-label="Citação inline" title="Citação inline" onmousedown={keepSelection} onclick={() => $editor.commands.toggleInlineQuote()}><Quote size={16} /></Button>
			<Button variant="ghost" size="icon-xs" aria-label="Código inline" title="Código inline" onmousedown={keepSelection} onclick={() => $editor.commands.toggleCode()}><Code2 size={16} /></Button>
			<LinkDialog />
			<span class="mx-1 h-5 border-l"></span>
			<ColorPicker kind="text" onColor={(color) => applyColor(() => $editor.commands.addTextColor({ color }))} onClear={() => applyColor(() => $editor.commands.removeTextColor())} />
			<ColorPicker kind="background" onColor={(color) => applyColor(() => $editor.commands.addBackgroundColor({ color }))} onClear={() => applyColor(() => $editor.commands.removeBackgroundColor())} />
		</InlinePopoverPopup>
	</InlinePopoverPositioner>
</InlinePopoverRoot>
