const accents: Record<string, string> = {
	á: 'a', à: 'a', â: 'a', ã: 'a', ä: 'a', é: 'e', è: 'e', ê: 'e', ë: 'e',
	í: 'i', ì: 'i', î: 'i', ï: 'i', ó: 'o', ò: 'o', ô: 'o', õ: 'o', ö: 'o',
	ú: 'u', ù: 'u', û: 'u', ü: 'u', ç: 'c'
};

export function slugify(value: string): string {
	return [...value.trim().toLowerCase()].map((char) => accents[char] ?? char).join('')
		.replace(/[^\p{L}\p{N}]+/gu, '-')
		.replace(/^-|-$/g, '');
}
