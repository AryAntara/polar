<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import { Minus, Plus } from '@lucide/svelte';

	let {
		value = $bindable(1),
		min = 1,
		max = 99,
		suffix = '',
		onchange,
		class: className = ''
	}: {
		value?: number;
		min?: number;
		max?: number;
		suffix?: string;
		onchange?: (value: number) => void;
		class?: string;
	} = $props();

	function dec() {
		if (value > min) { value -= 1; onchange?.(value); }
	}
	function inc() {
		if (value < max) { value += 1; onchange?.(value); }
	}
</script>

<div class="inline-flex items-center overflow-hidden rounded-md border border-border {className}">
	<Button variant="ghost" size="icon" class="size-8 rounded-none" onclick={dec} disabled={value <= min}>
		<Minus class="size-4" />
	</Button>
	<span class="min-w-[44px] text-center font-mono text-sm font-semibold tabular-nums">
		{value}{suffix}
	</span>
	<Button variant="ghost" size="icon" class="size-8 rounded-none" onclick={inc} disabled={value >= max}>
		<Plus class="size-4" />
	</Button>
</div>
