<script lang="ts">
	import { goto } from '$app/navigation';
	import { logout } from '#lib/api/auth.ts';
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

<div style="min-height:100vh; background:var(--bg-void);">
	<header class="site-header">
		<div class="container header-inner">
			<div class="brand">
				<span class="brand-mark">K</span>
				<span>Dashboard</span>
			</div>
			<div style="display:flex; align-items:center; gap:12px;">
				<div style="text-align:right;">
					<div style="font-size:13px; font-weight:600; color:var(--text-white);">{data.user.name}</div>
					<div style="font-size:11px; color:var(--text-subtle);">{data.user.email}</div>
				</div>
				<button type="button" class="btn btn-sm" onclick={handleLogout} disabled={loggingOut}>
					{loggingOut ? 'Keluar...' : 'Keluar'}
				</button>
			</div>
		</div>
	</header>

	<main class="container" style="padding:24px 0;">
		{@render children()}
	</main>
</div>
