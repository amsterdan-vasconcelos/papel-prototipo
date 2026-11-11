declare global {
	namespace App {
		interface Locals {
			user?: { id: string; name: string; email: string; image_url?: string | null };
		}
	}
}

export {};
