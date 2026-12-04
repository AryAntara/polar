<script lang="ts">
	import { fly } from 'svelte/transition';
	import { MediaQuery } from 'svelte/reactivity';
	import { Button } from '#lib/components/ui/button/index.js';
	import ArrowLeft from '@lucide/svelte/icons/arrow-left';
	import ArrowRight from '@lucide/svelte/icons/arrow-right';
	import Check from '@lucide/svelte/icons/check';
	import Loader2 from '@lucide/svelte/icons/loader-2';
	import Lock from '@lucide/svelte/icons/lock';
	import User from '@lucide/svelte/icons/user';
	import ClipboardCheck from '@lucide/svelte/icons/clipboard-check';
	import { ApiError, register } from '#lib/api/auth.ts';
	import ProfileStep from './register/step/Profile.svelte';
	import CredentialStep from './register/step/Credential.svelte';
	import OverviewStep from './register/step/Overview.svelte';

	const STEP = {
		credential: 0,
		profile: 1,
		overview: 2
	};

	const steps = [
		{ label: 'Akun', icon: Lock },
		{ label: 'Profil', icon: User },
		{ label: 'Konfirmasi', icon: ClipboardCheck }
	];

	let step = $state(STEP.credential);
	let direction = $state(1); // 1 = maju, -1 = mundur
	let loading = $state(false);
	let serverError = $state('');

	let form = $state({
		email: '',
		password: '',
		confirm_password: '',
		name: '',
		phone: '',
		username: ''
	});
	let errors = $state<Partial<Record<keyof typeof form, string>>>({});

	const reduced = new MediaQuery('(prefers-reduced-motion: reduce)');
	const dur = (ms: number) => (reduced.current ? 0 : ms);
	const isLast = $derived(step === steps.length - 1);
	const fieldStep: Record<string, number> = {
		email: STEP.credential,
		username: STEP.credential,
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
		if (!isLast) return next(); // Enter di step 1-2 = lanjut, bukan submit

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

	// fokus otomatis ke input pertama saat step berganti
	function focusFirst(node: HTMLElement) {
		node.querySelector('input')?.focus();
	}
</script>

<form onsubmit={submit} class="flex flex-col gap-6" novalidate>
	<!-- Stepper -->
	<ol class="flex items-center gap-2" aria-label="Langkah pendaftaran">
		{#each steps as s, i (s.label)}
			{@const Icon = s.icon}
			<li
				class="flex flex-1 items-center justify-center gap-2 rounded-full p-2 text-sm transition-colors duration-300
					{i <= step ? 'bg-primary text-primary-foreground' : 'bg-muted text-muted-foreground'}"
				aria-current={i === step ? 'step' : undefined}
			>
				{#if i < step}
					<Check class="size-4" />
				{:else}
					<Icon class="size-4" />
				{/if}
				<span class="hidden sm:inline">{s.label}</span>
			</li>
		{/each}
	</ol>

	<!-- Step -->
	<div class="grid">
		{#key step}
			<div
				use:focusFirst
				class="col-start-1 row-start-1 flex flex-col gap-4"
				in:fly={{ x: 40 * direction, duration: dur(250), delay: dur(150) }}
				out:fly={{ x: -40 * direction, duration: dur(150) }}
			>
				<span>{step}</span>
				{#if step === STEP.credential}
					<CredentialStep {form} {errors} />
				{:else if step === STEP.profile}
					<ProfileStep {form} {errors} />
				{:else}
					<OverviewStep {form} />
					{#if serverError}
						<p class="text-sm text-destructive" role="alert">{serverError}</p>
					{/if}
				{/if}
			</div>
		{/key}
	</div>

	<!-- Navigasi -->
	<div class="flex gap-2">
		{#if step > 0}
			<Button type="button" variant="outline" onclick={back} disabled={loading}>
				<ArrowLeft class="size-4" />
				Kembali
			</Button>
		{/if}
		<Button type="submit" class="group ml-auto" disabled={loading}>
			{#if loading}
				<Loader2 class="size-4 animate-spin" />
				Memproses...
			{:else if isLast}
				<Check class="size-4" />
				Daftar
			{:else}
				Lanjut
				<ArrowRight class="size-4 transition-transform group-hover:translate-x-0.5" />
			{/if}
		</Button>
	</div>
</form>
