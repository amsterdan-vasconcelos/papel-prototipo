<script lang="ts">
	import { getContext } from 'svelte';
	import type { Writable } from 'svelte/store';
	import { EDITING_LEASES_CONTEXT, leaseKey } from '../edit-mode-context';
	let { workspaceId }: { workspaceId: number } = $props();
	const leases = getContext<Writable<Record<string, number>>>(EDITING_LEASES_CONTEXT);
	$effect(() => {
		const id = workspaceId;
		const controller = new AbortController();
		async function refresh() {
			try {
				const response = await fetch(`/api/workspaces/${id}/editing`, { signal: controller.signal });
				if (!response.ok || controller.signal.aborted) return;
				const entries: { kind: string; resource_id: number; expires_at: number }[] = await response.json();
				if (!controller.signal.aborted) leases.set(Object.fromEntries(entries.map((entry) => [leaseKey(entry.kind, entry.resource_id), entry.expires_at * 1000])));
			} catch { /* A próxima consulta tentará novamente. */ }
		}
		void refresh();
		const timer = setInterval(refresh, 10000);
		return () => { controller.abort(); clearInterval(timer); };
	});
</script>
