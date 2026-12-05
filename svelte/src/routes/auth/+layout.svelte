<script lang="ts">
	let { children } = $props();
</script>

<div style="min-height:100vh; background:var(--bg-void); display:flex; align-items:center; justify-content:center; padding:24px;">
	<div style="width:100%; max-width:460px;">
		{@render children()}
	</div>
</div>
