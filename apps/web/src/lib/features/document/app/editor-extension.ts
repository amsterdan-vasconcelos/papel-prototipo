import { createBasicExtension } from './basic-extension';
import { defineBackgroundColor } from 'prosekit/extensions/background-color';
import { defineTextColor } from 'prosekit/extensions/text-color';
import { definePlaceholder } from 'prosekit/extensions/placeholder';
import { defineCommands, defineMarkSpec, toggleMark, union } from 'prosekit/core';

export function createDocumentExtension() {
	const inlineQuote = union(
		defineMarkSpec({ name: 'inlineQuote', parseDOM: [{ tag: 'q' }], toDOM: () => ['q', 0] }),
		defineCommands({ toggleInlineQuote: () => toggleMark({ type: 'inlineQuote' }) })
	);
	return union(createBasicExtension(), defineTextColor(), defineBackgroundColor(), inlineQuote,
		definePlaceholder({ placeholder: 'Digite / para inserir um bloco', strategy: 'doc' }));
}

export type DocumentExtension = ReturnType<typeof createDocumentExtension>;
