import { unified } from 'unified';
import remarkParse from 'remark-parse';
import remarkGfm from 'remark-gfm';
import remarkRehype from 'remark-rehype';
import rehypeRaw from 'rehype-raw';
import rehypeSanitize, { defaultSchema } from 'rehype-sanitize';
import rehypeStringify from 'rehype-stringify';
import rehypeParse from 'rehype-parse';
import rehypeRemark from 'rehype-remark';
import remarkStringify from 'remark-stringify';
import { backgroundColors, textColors } from './colors';

const colorClasses = [...Object.values(textColors).map((name) => `doc-text-${name}`), ...Object.values(backgroundColors).map((name) => `doc-background-${name}`)];
type Node = { type?: string; tagName?: string; properties?: Record<string, unknown>; children?: Node[] };

function canonicalColor(value: string) {
	const match = /^rgb\(\s*(\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})\s*\)$/.exec(value);
	if (!match) return value;
	const components = match.slice(1).map(Number);
	return components.some((n) => n > 255) ? '' : `#${components.map((n) => n.toString(16).padStart(2, '0')).join('')}`;
}

function normalizeColors(view: boolean) { return () => (tree: Node) => visit(tree, (node) => {
	if (node.tagName !== 'span' || !node.properties) return;
	const styles = String(node.properties.style ?? '').split(';').map((entry) => entry.split(':').map((part) => part.trim().toLowerCase()));
	const classes: string[] = []; const safe: string[] = [];
	for (const [property, raw] of styles) {
		const value = canonicalColor(raw ?? '');
		if (property === 'color' && value in textColors) { classes.push(`doc-text-${textColors[value as keyof typeof textColors]}`); safe.push(`color: ${value}`); }
		if (property === 'background-color' && value in backgroundColors) { classes.push(`doc-background-${backgroundColors[value as keyof typeof backgroundColors]}`); safe.push(`background-color: ${value}`); }
	}
	if (view) { node.properties.className = classes; delete node.properties.style; }
	else node.properties.style = safe.join('; ');
}); }

function visit(node: Node, action: (node: Node) => void) { action(node); for (const child of node.children ?? []) visit(child, action); }
function schema(style: boolean): NonNullable<Parameters<typeof rehypeSanitize>[0]> {
	return { ...defaultSchema, tagNames: [...(defaultSchema.tagNames ?? []), 'q'], attributes: { ...defaultSchema.attributes, span: [...(defaultSchema.attributes?.span ?? []), ...(style ? ['style'] : []), ['className', ...colorClasses]] } } as NonNullable<Parameters<typeof rehypeSanitize>[0]>;
}

function renderMarkdown(markdown: string, view: boolean) {
	return String(unified().use(remarkParse).use(remarkGfm).use(remarkRehype, { allowDangerousHtml: true }).use(rehypeRaw).use(normalizeColors(view)).use(rehypeSanitize, schema(!view)).use(rehypeStringify).processSync(markdown));
}

export const markdownToHtml = (markdown: string) => renderMarkdown(markdown, true);
export const markdownToEditorHtml = (markdown: string) => renderMarkdown(markdown, false);
export function htmlToMarkdown(html: string) {
	return String(unified().use(rehypeParse, { fragment: true }).use(normalizeColors(false)).use(rehypeRemark, {
		handlers: { span(state, node) {
			const style = String(node.properties.style ?? '');
			const children = state.all(node);
			return style ? [{ type: 'html', value: `<span style="${style}">` }, ...children, { type: 'html', value: '</span>' }] : children;
		} }
	}).use(remarkGfm).use(remarkStringify).processSync(html));
}
