<script lang="ts">
	import { cn } from '#lib/utils.js';

	type Option = { value: string; label: string; code?: string; disabled?: boolean };

	let {
		options = [],
		value = $bindable(''),
		placeholder = 'Pilih opsi...',
		onchange,
		class: className = ''
	}: {
		options?: Option[];
		value?: string;
		placeholder?: string;
		onchange?: (value: string) => void;
		class?: string;
	} = $props();

	let open = $state(false);
	const selected = $derived(options.find((o) => o.value === value));

	function select(v: string) {
		value = v;
		open = false;
		onchange?.(v);
	}
</script>

<div class="kanso-select {open ? 'open' : ''} {className}">
	<button type="button" class="kanso-select-trigger" onclick={() => (open = !open)} aria-haspopup="listbox" aria-expanded={open}>
		<span class="kanso-select-value">
			{#if selected}
				{#if selected.code}<span class="kanso-select-code">{selected.code}</span>{/if}<span>{selected.label}</span>
			{:else}
				<span style="color:var(--text-subtle)">{placeholder}</span>
			{/if}
		</span>
		<svg class="kanso-select-chevron" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><path d="M4 6l4 4 4-4" stroke-linecap="square"/></svg>
	</button>
	{#if open}
		<div class="kanso-select-popover" role="listbox">
			<div class="kanso-select-search-wrap">
				<span style="font-family:var(--font-mono); font-size:11px; color:var(--text-subtle); margin-right:8px;">/</span>
				<input type="text" class="kanso-select-search" placeholder="Filter kode atau nama..." />
			</div>
			<div class="kanso-select-list">
				{#each options as opt (opt.value)}
					<div
						class="kanso-select-option {value === opt.value ? 'selected' : ''} {opt.disabled ? 'disabled' : ''}"
						role="option"
						aria-selected={value === opt.value}
						onclick={() => { if (!opt.disabled) select(opt.value); }}
					>
						<span class="kanso-select-value">
							{#if opt.code}<span class="kanso-select-code">{opt.code}</span>{/if}
							<span>{opt.label}</span>
						</span>
						{#if value === opt.value}<span class="kanso-select-dot"></span>{/if}
					</div>
				{/each}
			</div>
		</div>
	{/if}
</div>

<svelte:window onclick={(e) => { const t = e.target as HTMLElement; if (open && !t.closest('.kanso-select')) open = false; }} />
