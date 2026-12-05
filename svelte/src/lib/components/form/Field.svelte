<script module lang="ts">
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
	<div class="field">
		<span class="field-label">{label}</span>
		<input
			id={name}
			{type}
			{placeholder}
			class="kanso-input"
			bind:value={form[name]}
			aria-invalid={!!errors[name]}
			aria-describedby={errors[name] ? `${name}-error` : undefined}
		/>
		{#if errors[name]}
			<span id="{name}-error" class="field-error">{errors[name]}</span>
		{/if}
	</div>
{/snippet}
