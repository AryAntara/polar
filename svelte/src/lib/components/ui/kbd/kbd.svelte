<script lang="ts">
	import { cn } from '#lib/utils.js';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: {
		ref?: HTMLElement | null;
		class?: string;
		children?: import('svelte').Snippet;
	} = $props();
</script>

<kbd bind:this={ref} class={cn('kbd', className)} {...restProps}>
	{@render children?.()}
</kbd>
