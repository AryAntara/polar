<script lang="ts">
	import './layout.css';
	import favicon from '#lib/assets/favicon.svg';
	import { Toaster } from '#lib/components/ui/sonner/index.js';
	import type { LayoutProps } from './$types';
	import { onMount } from 'svelte';

	let { children }: LayoutProps = $props();

	onMount(() => {
		const saved = localStorage.getItem('ds-theme');
		const prefer = window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';
		document.documentElement.setAttribute('data-theme', saved || prefer);
	});
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
</svelte:head>

{@render children()}
<Toaster />