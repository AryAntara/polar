<script lang="ts">
	let { form = $bindable({ name: '', email: '', phone: '' }) } = $props();
</script>

<p class="text-sm text-muted-foreground">Cek lagi data kamu:</p>
<dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
	<dt class="text-muted-foreground">Email</dt>
	<dd>{form.email}</dd>
	<dt class="text-muted-foreground">Nama</dt>
	<dd>{form.name}</dd>
	<dt class="text-muted-foreground">HP</dt>
	<dd>{form.phone}</dd>
</dl>
