<script lang="ts">
	import { goto } from '$app/navigation';
	import { logout } from '#lib/api/auth.ts';
	import { Button } from '#lib/components/ui/button/index.js';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();
	let loggingOut = $state(false);

	async function handleLogout() {
		loggingOut = true;
		try {
			await logout();
		} finally {
			await goto('/auth/login');
		}
	}
</script>

<div class="min-h-screen bg-muted/30">
	<header class="border-b bg-background">
		<div class="mx-auto flex max-w-3xl items-center justify-between gap-4 p-4">
			<div>
				<p class="text-sm text-muted-foreground">Masuk sebagai</p>
				<p class="font-medium">
					{data.user.name}
					<span class="text-muted-foreground">@{data.user.username}</span>
				</p>
			</div>
			<Button variant="outline" onclick={handleLogout} disabled={loggingOut}>
				{loggingOut ? 'Keluar...' : 'Keluar'}
			</Button>
		</div>
	</header>

	<main class="mx-auto max-w-3xl p-4">
		{@render children()}
	</main>
</div>
