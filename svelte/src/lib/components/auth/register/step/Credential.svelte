<script lang="ts">
	import { field } from '#lib/components/form/Field.svelte';

	let {
		form = $bindable({
			email: '',
			username: '',
			password: '',
			confirm_password: ''
		}),
		errors = {}
	} = $props();
</script>

{@render field(form, errors, 'email', 'Email', 'email', 'nama@email.com')}
{@render field(form, errors, 'username', 'Username', 'text', 'username_1')}
{@render field(form, errors, 'password', 'Password', 'password', 'Minimal 8 karakter')}
{@render field(
	form,
	errors,
	'confirm_password',
	'Confirm Password',
	'password',
	'Minimal 8 karakter'
)}
