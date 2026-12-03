<script lang="ts">
	import { login } from '#lib/api/auth.ts';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { Users } from '@lucide/svelte';
	import { onMount } from 'svelte';

	let username = $state('');
	let password = $state('');
	let loading = $state(false);
	let error = $state('');

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		loading = true;
		error = '';
		try {
			await login({ username, password });
			window.location.href = '/dashboard';
		} catch (err) {
			error = err instanceof Error ? err.message : 'Login gagal';
		} finally {
			loading = false;
		}
	}

</script>

<form onsubmit={submit} class="flex flex-col gap-6">
	<div class="flex flex-col gap-1">
		<h1 class="text-2xl font-bold">Masuk ke akun</h1>
		<p class="text-sm text-muted-foreground">Masukkan username dan password</p>
	</div>

	<div class="grid gap-2">
		<Label for="username">Username</Label>
		<Input
			id="username"
			name="username"
			type="text"
			autocomplete="username"
			placeholder="Masukkan username"
			bind:value={username}
			required
		/>
	</div>

	<div class="grid gap-2">
		<Label for="password">Password</Label>
		<Input
			id="password"
			name="password"
			type="password"
			autocomplete="current-password"
			placeholder="*******"
			bind:value={password}
			required
		/>
	</div>

	{#if error}
		<p class="text-sm text-destructive" role="alert">{error}</p>
	{/if}

	<Button type="submit" class="w-full" disabled={loading}>
		{loading ? 'Memproses...' : 'Masuk'}
	</Button>
	<p class="text-center text-sm">
		Belum punya akun? <a href="/auth/register" class="underline">Daftar</a>
	</p>
</form>
