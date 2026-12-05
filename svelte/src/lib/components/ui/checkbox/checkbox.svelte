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
		ref?: HTMLDivElement | null;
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

<label class="check-row" {...restProps}>
	<div
		bind:this={ref}
		class={cn('check-box', checked && 'checked', className)}
		role="checkbox"
		aria-checked={checked}
		tabindex={disabled ? -1 : 0}
		onclick={toggle}
		onkeydown={(e) => { if (e.key === ' ' || e.key === 'Enter') { e.preventDefault(); toggle(); } }}
	></div>
	{#if label}<span class="check-label">{label}</span>{/if}
</label>

