<script lang="ts">
	import { cn } from '#lib/utils.js';
	import type { HTMLAttributes } from 'svelte/elements';

	let {
		ref = $bindable(null),
		class: className,
		variant = 'default',
		children,
		...restProps
	}: {
		ref?: HTMLDivElement | null;
		class?: string;
		variant?: 'default' | 'destructive' | 'success' | 'warning';
		children?: import('svelte').Snippet;
	} & HTMLAttributes<HTMLDivElement> = $props();

	const variantClass: Record<string, string> = {
		default: '',
		destructive: 'alert-danger',
		success: 'alert-success',
		warning: 'alert-warning'
	};
</script>

<div bind:this={ref} class={cn('alert', variantClass[variant] ?? '', className)} role="alert" {...restProps}>
	{@render children?.()}
</div>
