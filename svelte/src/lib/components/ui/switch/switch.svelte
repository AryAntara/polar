<script lang="ts">
	import { cn } from '#lib/utils.js';

	let {
		ref = $bindable(null),
		checked = $bindable(false),
		class: className,
		disabled = false,
		label = '',
		onchange,
		onCheckedChange,
		...restProps
	}: {
		ref?: HTMLButtonElement | null;
		checked?: boolean;
		class?: string;
		disabled?: boolean;
		label?: string;
		onchange?: (v: boolean) => void;
		onCheckedChange?: (v: boolean) => void;
	} = $props();

	function toggle() {
		if (disabled) return;
		checked = !checked;
		onchange?.(checked);
		onCheckedChange?.(checked);
	}
</script>

<div style="display:flex; align-items:center; gap:10px;" {...restProps}>
	<button
		bind:this={ref}
		type="button"
		role="switch"
		aria-checked={checked}
		{disabled}
		class={cn('kanso-switch', checked && 'active', className)}
		onclick={toggle}
	></button>
	{#if label}<span class="check-label">{label}</span>{/if}
</div>

