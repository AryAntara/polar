<script lang="ts">
	let { form = $bindable({ name: '', email: '', phone: '' }) } = $props();
</script>

<p class="card-desc">Cek lagi data kamu:</p>
<dl style="display:grid; grid-template-columns:auto 1fr; gap:4px 16px;" class="text-sm">
	<dt class="field-label">Email</dt>
	<dd style="color:var(--text-white);">{form.email}</dd>
	<dt class="field-label">Nama</dt>
	<dd style="color:var(--text-white);">{form.name}</dd>
	<dt class="field-label">HP</dt>
	<dd style="color:var(--text-white);">{form.phone}</dd>
</dl>
