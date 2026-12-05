<script lang="ts">
	type Item = { label: string; value: string | number; unit?: string };

	let {
		items = [],
		class: className = ''
	}: {
		items?: Item[];
		class?: string;
	} = $props();
</script>

<div class="grid gap-px overflow-hidden rounded-lg border border-border bg-border {className}" style="grid-template-columns: repeat({items.length}, minmax(0, 1fr));">
	{#each items as item (item.label)}
		<div class="bg-card p-4">
			<div class="font-mono text-[10px] uppercase tracking-widest text-muted-foreground">{item.label}</div>
			<div class="mt-1 text-2xl font-bold tracking-tight">
				{item.value}{#if item.unit}<span class="ml-1 text-sm font-normal text-muted-foreground">{item.unit}</span>{/if}
			</div>
		</div>
	{/each}
</div>
