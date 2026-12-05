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
		ref?: HTMLSpanElement | null;
		class?: string;
		variant?: 'default' | 'secondary' | 'destructive' | 'outline' | 'success' | 'warning';
		children?: import('svelte').Snippet;
	} & HTMLAttributes<HTMLSpanElement> = $props();

	const variantClass: Record<string, string> = {
		default: '',
		secondary: '',
		destructive: 'badge-danger',
		outline: '',
		success: 'badge-success',
		warning: 'badge-warning'
	};
</script>

<span bind:this={ref} class={cn('badge', variantClass[variant] ?? '', className)} {...restProps}>
	{@render children?.()}
</span>
