<script lang="ts">
	import { cn } from '#lib/utils.js';
	import type { HTMLAttributes } from 'svelte/elements';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: { ref?: HTMLDivElement | null; class?: string; children?: import('svelte').Snippet } & HTMLAttributes<HTMLDivElement> = $props();
</script>

<div bind:this={ref} class={cn('card', className)} {...restProps}>
	{@render children?.()}
</div>
