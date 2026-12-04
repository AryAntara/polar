<script lang="ts">
	import { page } from '$app/state';

	let user = $derived(page.data.user);
</script>

<svelte:head>
	<title>Dashboard</title>
</svelte:head>

<section class="grid gap-4">
	<div>
		<h1 class="text-2xl font-bold">Dashboard</h1>
		<p class="text-sm text-muted-foreground">Selamat datang, {user.name}.</p>
	</div>

	<div class="rounded-lg border bg-background p-4">
		<dl class="grid gap-3 text-sm">
			<div>
				<dt class="text-muted-foreground">Username</dt>
				<dd class="font-medium">{user.username}</dd>
			</div>
			<div>
				<dt class="text-muted-foreground">Nama</dt>
				<dd class="font-medium">{user.name}</dd>
			</div>
			<div>
				<dt class="text-muted-foreground">Email</dt>
				<dd class="font-medium">{user.email}</dd>
			</div>
		</dl>
	</div>
</section>
