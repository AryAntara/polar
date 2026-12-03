<script module lang="ts">
	import Input from '../ui/input/input.svelte';
	import Label from '../ui/label/label.svelte';

	export { field };
</script>

{#snippet field(
	form: Record<string, string>,
	errors: Record<string, string | undefined>,
	name: string,
	label: string,
	type: string,
	placeholder: string
)}
	<div class="grid gap-2">
		<Label for={name}>{label}</Label>
		<Input
			id={name}
			{type}
			{placeholder}
			bind:value={form[name]}
			aria-invalid={!!errors[name]}
			aria-describedby={errors[name] ? `${name}-error` : undefined}
		/>
		{#if errors[name]}
			<p id="{name}-error" class="text-sm text-destructive">{errors[name]}</p>
		{/if}
	</div>
{/snippet}
