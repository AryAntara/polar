<script lang="ts">
	import { goto } from '$app/navigation';
	import { login } from '#lib/api/auth.ts';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Alert } from '#lib/components/ui/alert/index.js';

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

<div class="card" style="max-width:420px; margin:0 auto;">
	<h1 class="card-title" style="font-size:20px; margin-bottom:4px;">Masuk</h1>
	<p class="card-desc" style="margin-bottom:16px;">Masukkan email dan password</p>

	{#if error}
		<Alert variant="destructive" style="margin-bottom:12px;">{error}</Alert>
	{/if}

	<form onsubmit={handleSubmit} style="display:flex; flex-direction:column; gap:12px;">
		<div class="field">
			<span class="field-label">Email</span>
			<input
				id="email"
				name="email"
				type="email"
				autocomplete="email"
				placeholder="nama@email.com"
				class="kanso-input"
				bind:value={email}
				required
				disabled={loading}
			/>
		</div>

		<div class="field">
			<span class="field-label">Password</span>
			<input
				id="password"
				name="password"
				type="password"
				autocomplete="current-password"
				placeholder="Minimal 8 karakter"
				class="kanso-input"
				bind:value={password}
				required
				disabled={loading}
			/>
		</div>

		<Button type="submit" variant="default" style="width:100%;" disabled={loading}>
			{loading ? 'Masuk...' : 'Masuk'}
		</Button>
	</form>
</div>
