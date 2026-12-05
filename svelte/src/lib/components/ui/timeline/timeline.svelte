<script lang="ts">
	type Item = { title: string; meta?: string; active?: boolean };

	let {
		items = [],
		class: className = ''
	}: {
		items?: Item[];
		class?: string;
	} = $props();
</script>

<div class="flex flex-col {className}">
	{#each items as item, i (i)}
		<div class="flex gap-3 border-b border-border py-2.5 last:border-b-0">
			<span class="mt-1.5 size-2 shrink-0 rounded-full {item.active ? 'bg-foreground' : 'bg-muted-foreground'}"></span>
			<div class="flex-1">
				<div class="text-sm font-semibold text-foreground">{item.title}</div>
				{#if item.meta}
					<div class="font-mono text-[11px] text-muted-foreground">{item.meta}</div>
				{/if}
			</div>
		</div>
	{/each}
</div>
