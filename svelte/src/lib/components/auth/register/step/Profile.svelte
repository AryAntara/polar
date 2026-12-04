<script lang="ts">
	import { field } from '#lib/components/form/Field.svelte';

	let {
		form = $bindable({
			name: '',
			phone: ''
		}),
		errors = {}
	} = $props();
</script>

{@render field(form, errors, 'name', 'Nama lengkap', 'text', 'Budi Santoso')}
{@render field(form, errors, 'phone', 'No. HP', 'tel', '081234567890')}
