<script lang="ts">
	import { get } from 'svelte/store';
	import { useEditor } from 'prosekit/svelte';
	import { TextSelection } from 'prosekit/pm/state';
	import type { Editor } from 'prosekit/core';
	import type { Readable } from 'svelte/store';
	import type { DocumentExtension } from '#lib/features/document/app/editor-extension';
	import { Link2 } from '@lucide/svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	const editor = useEditor() as Readable<Editor<DocumentExtension>>;
	let open = $state(false), href = $state(''), existing = $state(false), error = $state('');
	let from = 0, to = 0;
	function start() {
		const state = get(editor).view.state;
		({ from, to } = state.selection);
		const marks = state.doc.nodeAt(from)?.marks ?? state.selection.$from.marks();
		const link = marks.find((mark) => mark.type === state.schema.marks.link);
		href = link?.attrs.href ?? ''; existing = Boolean(link); error = ''; open = true;
	}
	function restore() {
		const view = get(editor).view;
		view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, from, to)));
	}
	function save(event: SubmitEvent) {
		event.preventDefault();
		try {
			const url = new URL(href.trim());
			if (!['http:', 'https:', 'mailto:'].includes(url.protocol)) throw new Error();
		} catch { error = 'Informe um endereço válido com https://, http:// ou mailto:.'; return; }
		restore(); get(editor).commands.addLink({ href: href.trim() }); open = false;
	}
	function remove() { restore(); get(editor).commands.removeLink(); open = false; }
</script>

<Button type="button" variant="ghost" size="icon-xs" aria-label="Adicionar ou editar link" title="Adicionar ou editar link" onmousedown={(event) => event.preventDefault()} onclick={start}><Link2 size={16} /></Button>
<Dialog.Root bind:open>
	<Dialog.Content onCloseAutoFocus={(event) => { event.preventDefault(); get(editor).view.focus(); }}>
		<Dialog.Header><Dialog.Title>{existing ? 'Editar link' : 'Adicionar link'}</Dialog.Title><Dialog.Description>Informe o endereço para o texto selecionado.</Dialog.Description></Dialog.Header>
		<form onsubmit={save} class="space-y-4">
			<div class="space-y-2"><Label for="document-link">Endereço</Label><Input id="document-link" type="text" inputmode="url" bind:value={href} placeholder="https://exemplo.com" required aria-invalid={!!error} />{#if error}<p role="alert" class="text-sm text-destructive">{error}</p>{/if}</div>
			<Dialog.Footer>{#if existing}<Button type="button" variant="outline" onclick={remove}>Remover link</Button>{/if}<Button type="submit">Salvar link</Button></Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
