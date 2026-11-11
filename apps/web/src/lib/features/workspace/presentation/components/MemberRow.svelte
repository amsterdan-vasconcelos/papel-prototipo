<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import SelectField from '#lib/shared/SelectField.svelte';
	import * as Menu from '#lib/components/ui/dropdown-menu/index.js';
	import type { WorkspaceMember } from '#lib/features/workspace/domain/models';
	let { member, canManage }: { member: WorkspaceMember; canManage: boolean } = $props();
	const role = $derived(member.role);
	const owner = $derived(role === 'owner');
	let selectedRole = $state('');
	$effect(() => { selectedRole = role; });
</script>

<Card.Root><Card.Content class="flex flex-wrap items-center justify-between gap-4 py-4">
	<div><p class="font-medium">{member.user.name}</p><p class="text-sm text-muted-foreground">{member.user.email}</p></div>
	<div class="flex flex-wrap items-center gap-2"><span class="rounded-full bg-muted px-3 py-1 text-xs capitalize">{role}</span>
		{#if canManage && !owner}
			<form method="POST" action="?/role" class="flex items-center gap-2"><input type="hidden" name="user_id" value={member.user.id} /><SelectField name="role" bind:value={selectedRole} ariaLabel={`Papel de ${member.user.name}`} options={[{ value: 'viewer', label: 'Viewer' }, { value: 'editor', label: 'Editor' }]} /><Button type="submit" variant="outline" size="sm">Salvar papel</Button></form>
		<Menu.Root><Menu.Trigger>{#snippet child({ props })}<Button {...props} variant="outline" size="sm">Mais</Button>{/snippet}</Menu.Trigger><Menu.Content align="end" class="w-64 p-2"><p class="px-2 py-1 text-xs text-muted-foreground">Transferir a propriedade. Você passará a ser editor.</p><form method="POST" action="?/transfer"><input type="hidden" name="user_id" value={member.user.id} /><Button type="submit" size="sm" class="w-full">Transferir owner</Button></form><form method="POST" action="?/remove" class="mt-2"><input type="hidden" name="user_id" value={member.user.id} /><Button type="submit" variant="destructive" size="sm" class="w-full">Remover membro</Button></form></Menu.Content></Menu.Root>
		{/if}
	</div>
</Card.Content></Card.Root>
