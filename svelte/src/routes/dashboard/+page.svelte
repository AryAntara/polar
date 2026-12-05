<script lang="ts">
	import { page } from '$app/state';

	let user = $derived(page.data.user);
</script>

<svelte:head>
	<title>Dashboard</title>
</svelte:head>

<div class="card">
	<h1 class="card-title" style="font-size:20px; margin-bottom:4px;">Dashboard</h1>
	<p class="card-desc" style="margin-bottom:16px;">Selamat datang, {user.name}.</p>
	<dl style="display:grid; gap:12px;" class="text-sm">
		<div>
			<dt class="field-label">Nama</dt>
			<dd style="font-weight:600; color:var(--text-white);">{user.name}</dd>
		</div>
		<div>
			<dt class="field-label">Email</dt>
			<dd style="font-weight:600; color:var(--text-white);">{user.email}</dd>
		</div>
	</dl>
</div>
