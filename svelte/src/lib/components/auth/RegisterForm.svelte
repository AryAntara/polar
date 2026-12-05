<script lang="ts">
	import { fly } from 'svelte/transition';
	import { MediaQuery } from 'svelte/reactivity';
	import { ApiError, register } from '#lib/api/auth.ts';
	import { Button } from '#lib/components/ui/button/index.js';
	import ProfileStep from './register/step/Profile.svelte';
	import CredentialStep from './register/step/Credential.svelte';
	import OverviewStep from './register/step/Overview.svelte';

	const STEP = {
		credential: 0,
		profile: 1,
		overview: 2
	};

	const steps = [
		{ label: 'Akun', icon: '🔒' },
		{ label: 'Profil', icon: '👤' },
		{ label: 'Konfirmasi', icon: '✓' }
	];

	let step = $state(STEP.credential);
	let direction = $state(1);
	let loading = $state(false);
	let serverError = $state('');

	let form = $state({
		email: '',
		password: '',
		confirm_password: '',
		name: '',
		phone: ''
	});
	let errors = $state<Partial<Record<keyof typeof form, string>>>({});

	const reduced = new MediaQuery('(prefers-reduced-motion: reduce)');
	const dur = (ms: number) => (reduced.current ? 0 : ms);
	const isLast = $derived(step === steps.length - 1);
	const fieldStep: Record<string, number> = {
		email: STEP.credential,
		password: STEP.credential,
		confirm_password: STEP.credential,
		name: STEP.profile,
		phone: STEP.profile
	};

	function validate(s: number) {
		const e: typeof errors = {};
		if (s === STEP.credential) {
			if (!/^\S+@\S+\.\S+$/.test(form.email)) e.email = 'Email tidak valid';
			if (form.password.length < 8) e.password = 'Minimal 8 karakter';
		}
		if (s === STEP.profile) {
			if (form.name.trim().length < 2) e.name = 'Nama wajib diisi';
			if (!/^(\+62|62|0)8\d{7,12}$/.test(form.phone)) e.phone = 'Nomor HP tidak valid';
		}
		errors = e;
		return Object.keys(e).length === 0;
	}

	function next() {
		if (!validate(step)) return;
		direction = 1;
		step++;
	}

	function back() {
		errors = {};
		direction = -1;
		step--;
	}

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (!isLast) return next();

		loading = true;
		serverError = '';
		try {
			await register(form);
			window.location.href = '/dashboard';
		} catch (error) {
			if (error instanceof ApiError) {
				serverError = error.message;
				if (error.errors) {
					errors = { ...errors, ...(error.errors as typeof errors) };
					const first = Object.keys(error.errors)[0];
					const target = fieldStep[first];
					if (target !== undefined) step = target;
				}
			} else {
				serverError = 'Tidak bisa terhubung ke server.';
			}
		} finally {
			loading = false;
		}
	}

	function focusFirst(node: HTMLElement) {
		node.querySelector('input')?.focus();
	}
</script>

<form onsubmit={submit} style="display:flex; flex-direction:column; gap:24px;" novalidate>
	<ol style="display:flex; align-items:center; gap:8px;" aria-label="Langkah pendaftaran">
		{#each steps as s, i (s.label)}
			<li
				class="badge"
				style="flex:1; justify-content:center; padding:6px 10px; {i <= step ? 'background:var(--text-white); color:var(--bg-void); border-color:var(--text-white);' : 'background:var(--bg-elevated); color:var(--text-subtle);'}"
				aria-current={i === step ? 'step' : undefined}
			>
				<span style="margin-right:4px;">{i < step ? '✓' : s.icon}</span>
				<span class="hidden sm:inline">{s.label}</span>
			</li>
		{/each}
	</ol>

	<div style="display:grid;">
		{#key step}
			<div
				use:focusFirst
				style="grid-column:1; grid-row:1; display:flex; flex-direction:column; gap:12px;"
				in:fly={{ x: 40 * direction, duration: dur(250), delay: dur(150) }}
				out:fly={{ x: -40 * direction, duration: dur(150) }}
			>
				{#if step === STEP.credential}
					<CredentialStep {form} {errors} />
				{:else if step === STEP.profile}
					<ProfileStep {form} {errors} />
				{:else}
					<OverviewStep {form} />
					{#if serverError}
						<div class="alert alert-danger" role="alert">{serverError}</div>
					{/if}
				{/if}
			</div>
		{/key}
	</div>

	<div style="display:flex; gap:8px;">
		{#if step > 0}
			<Button type="button" onclick={back} disabled={loading}>
				← Kembali
			</Button>
		{/if}
		<Button type="submit" style="margin-left:auto;" disabled={loading}>
			{#if loading}
				Memproses...
			{:else if isLast}
				✓ Daftar
			{:else}
				Lanjut →
			{/if}
		</Button>
	</div>
</form>
