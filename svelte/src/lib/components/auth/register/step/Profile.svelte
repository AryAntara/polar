<script lang="ts">
	import { field } from '#lib/components/form/Field.svelte';

	let {
		form = $bindable({
			name: '',
			phone: ''
		})
	} = $props();
	let errors = $state<Record<string, string | undefined>>({
		name: undefined,
		phone: undefined
	});
</script>

{@render field(form, errors, 'name', 'Nama lengkap', 'text', 'Budi Santoso')}
{@render field(form, errors, 'phone', 'No. HP', 'tel', '081234567890')}
