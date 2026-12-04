<script lang="ts">
	import { goto } from '$app/navigation';
	import { login } from '#lib/api/auth.ts';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import Loader2 from '@lucide/svelte/icons/loader-2';

	let email = $state('');
	let password = $state('');
	let loading = $state(false);
	let error = $state('');

	async function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		loading = true;
		error = '';
		try {
			await login({ email, password });
			await goto('/dashboard');
		} catch (err) {
			error = err instanceof Error ? err.message : 'Terjadi kesalahan';
		} finally {
			loading = false;
		}
	}
</script>

<div class="space-y-4">
	<div class="space-y-1">
		<h1 class="text-xl font-bold">Masuk</h1>
		<p class="text-sm text-muted-foreground">Masukkan email dan password</p>
	</div>

	{#if error}
		<p class="text-sm text-destructive" role="alert">{error}</p>
	{/if}

	<form class="space-y-4" onsubmit={handleSubmit}>
		<div class="space-y-2">
			<Label for="email">Email</Label>
			<Input
				id="email"
				name="email"
				type="email"
				autocomplete="email"
				placeholder="nama@email.com"
				bind:value={email}
				required
			/>
		</div>

		<div class="space-y-2">
			<Label for="password">Password</Label>
			<Input
				id="password"
				name="password"
				type="password"
				autocomplete="current-password"
				placeholder="Minimal 8 karakter"
				bind:value={password}
				required
			/>
		</div>

		<Button type="submit" class="w-full" disabled={loading}>
			{#if loading}
				<Loader2 class="animate-spin" />
				Masuk...
			{:else}
				Masuk
			{/if}
		</Button>
	</form>
</div>
