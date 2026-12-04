<script lang="ts">
	import * as Popover from '#lib/components/ui/popover/index.js';
	import * as Command from '#lib/components/ui/command/index.js';
	import { Check, ChevronsUpDown } from '@lucide/svelte';
	import { cn } from '#lib/utils.js';

	type Option = {
		value: string;
		label: string;
		code?: string;
		disabled?: boolean;
	};

	let {
		options = [],
		value = $bindable(''),
		placeholder = 'Pilih opsi...',
		onchange
	}: {
		options?: Option[];
		value?: string;
		placeholder?: string;
		onchange?: (value: string) => void;
	} = $props();

	let open = $state(false);

	const selected = $derived(options.find((o) => o.value === value));

	function select(v: string) {
		value = v;
		open = false;
		onchange?.(v);
	}
</script>

<Popover.Root bind:open>
	<Popover.Trigger>
		{#snippet child({ props })}
			<button
				{...props}
				type="button"
				role="combobox"
				aria-expanded={open}
				class="flex h-9 w-full items-center justify-between gap-2 rounded-md border border-input bg-background px-3 text-sm shadow-xs transition-colors hover:bg-accent hover:text-accent-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50"
			>
				<span class="flex items-center gap-2 truncate">
					{#if selected}
						{#if selected.code}
							<span class="rounded bg-muted px-1.5 py-0.5 font-mono text-[11px] text-muted-foreground">{selected.code}</span>
						{/if}
						<span class="truncate">{selected.label}</span>
					{:else}
						<span class="text-muted-foreground">{placeholder}</span>
					{/if}
				</span>
				<ChevronsUpDown class="size-4 shrink-0 opacity-50" />
			</button>
		{/snippet}
	</Popover.Trigger>
	<Popover.Content class="w-[260px] p-0" align="start">
		<Command.Root>
			<Command.Input placeholder="Filter kode atau nama..." />
			<Command.List>
				<Command.Empty>Tidak ada hasil.</Command.Empty>
				{#each options as opt (opt.value)}
					<Command.Item
						value={opt.label}
						disabled={opt.disabled}
						onSelect={() => select(opt.value)}
					>
						{#if opt.code}
							<span class="rounded bg-muted px-1.5 py-0.5 font-mono text-[11px] text-muted-foreground">{opt.code}</span>
						{/if}
						<span class="truncate">{opt.label}</span>
						{#if value === opt.value}
							<Check class="ml-auto size-4" />
						{/if}
					</Command.Item>
				{/each}
			</Command.List>
		</Command.Root>
	</Popover.Content>
</Popover.Root>
