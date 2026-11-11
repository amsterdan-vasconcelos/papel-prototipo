import { defineBaseCommands, defineBaseKeymap, defineHistory, union } from 'prosekit/core';
import { defineBlockquote } from 'prosekit/extensions/blockquote';
import { defineBold } from 'prosekit/extensions/bold';
import { defineCode } from 'prosekit/extensions/code';
import { defineCodeBlock } from 'prosekit/extensions/code-block';
import { defineDoc } from 'prosekit/extensions/doc';
import { defineGapCursor } from 'prosekit/extensions/gap-cursor';
import { defineHardBreak } from 'prosekit/extensions/hard-break';
import { defineHeading } from 'prosekit/extensions/heading';
import { defineHorizontalRule } from 'prosekit/extensions/horizontal-rule';
import { defineImage } from 'prosekit/extensions/image';
import { defineItalic } from 'prosekit/extensions/italic';
import { defineLink } from 'prosekit/extensions/link';
import { defineListSpec, defineListPlugins, defineListKeymap, defineListCommands, defineListSerializer, defineListDropIndicator } from 'prosekit/extensions/list';
import { defineModClickPrevention } from 'prosekit/extensions/mod-click-prevention';
import { defineParagraph } from 'prosekit/extensions/paragraph';
import { defineStrike } from 'prosekit/extensions/strike';
import { defineTable } from 'prosekit/extensions/table';
import { defineText } from 'prosekit/extensions/text';
import { defineUnderline } from 'prosekit/extensions/underline';
import { defineVirtualSelection } from 'prosekit/extensions/virtual-selection';

export function createBasicExtension() {
	return union(
		defineDoc(), defineText(), defineParagraph(), defineHeading(),
		defineListSpec(), defineListPlugins(), defineListKeymap(), defineListCommands(), defineListSerializer(), defineListDropIndicator(),
		defineBlockquote(), defineImage(), defineHorizontalRule(), defineHardBreak(), defineTable(), defineCodeBlock(),
		defineItalic(), defineBold(), defineUnderline(), defineStrike(), defineCode(), defineLink(),
		defineBaseKeymap(), defineBaseCommands(), defineHistory(), defineGapCursor(), defineVirtualSelection(), defineModClickPrevention()
	);
}
