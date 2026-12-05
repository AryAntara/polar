<script lang="ts">
	import type { Snippet } from 'svelte';
	import type { HTMLButtonAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils.js';

	type Variant = 'default' | 'primary' | 'secondary' | 'destructive' | 'outline' | 'ghost' | 'link' | 'dashed';
	type Size = 'default' | 'sm' | 'lg' | 'icon' | 'icon-sm' | 'xs';

	let {
		class: className = '',
		variant = 'default',
		size = 'default',
		ref = $bindable(null),
		href = undefined,
		type = 'button',
		disabled = false,
		children,
		...restProps
	}: {
		class?: string;
		variant?: Variant;
		size?: Size;
		ref?: HTMLButtonElement | null;
		href?: string;
		type?: 'button' | 'submit' | 'reset';
		disabled?: boolean;
		children?: Snippet;
		[key: string]: any;
	} = $props();

	const variantClass: Record<string, string> = {
		default: '',
		primary: 'btn-primary',
		secondary: 'btn-secondary',
		destructive: 'btn-danger',
		outline: 'btn-outline',
		ghost: 'btn-ghost',
		link: 'btn-ghost',
		dashed: 'btn-dashed'
	};
	const sizeClass: Record<string, string> = {
		default: '',
		sm: 'btn-sm',
		lg: '',
		icon: '',
		'icon-sm': 'btn-sm',
		xs: 'btn-xs'
	};
</script>

{#if href}
	<a
		{href}
		class={cn('btn', variantClass[variant], sizeClass[size], className)}
		{...restProps}
	>
		{@render children?.()}
	</a>
{:else}
	<button
		bind:this={ref}
		{type}
		{disabled}
		class={cn('btn', variantClass[variant], sizeClass[size], className)}
		{...restProps}
	>
		{@render children?.()}
	</button>
{/if}
