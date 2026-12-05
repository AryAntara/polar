<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import { Card } from '#lib/components/ui/card/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Alert } from '#lib/components/ui/alert/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import { Kbd } from '#lib/components/ui/kbd/index.js';
	import { Combobox } from '#lib/components/ui/combobox/index.js';
	import { Stepper } from '#lib/components/ui/stepper/index.js';
	import { VitalStrip } from '#lib/components/ui/vital-strip/index.js';
	import { Timeline } from '#lib/components/ui/timeline/index.js';

	let selectValue = $state('SH-01');
	let stepperCount = $state(2);
	let switchActive = $state(true);
	let checked = $state(false);
	let theme = $state('dark');

	function toggleTheme() {
		theme = theme === 'dark' ? 'light' : 'dark';
		document.documentElement.setAttribute('data-theme', theme);
		localStorage.setItem('ds-theme', theme);
	}

	function showToast(msg: string) {
		const t = document.getElementById('kanso-toast');
		const l = document.getElementById('kanso-toast-label');
		if (l) l.textContent = msg;
		t?.classList.add('show');
		setTimeout(() => t?.classList.remove('show'), 2400);
	}

	const options = [
		{ value: 'SH-01', code: 'SH-01', label: 'Shift Pagi (08:00 – 16:00)' },
		{ value: 'SH-02', code: 'SH-02', label: 'Shift Sore (16:00 – 00:00)' },
		{ value: 'SH-03', code: 'SH-03', label: 'Shift Malam (00:00 – 08:00)', disabled: true },
		{ value: 'SH-04', code: 'SH-04', label: 'Supervisor Override' }
	];
	const selected = $derived(options.find((o) => o.value === selectValue));
</script>

<svelte:head>
	<title>Kanso Design System</title>
</svelte:head>

<a href="#main" class="skip-link">Lewati ke konten</a>

<header class="site-header">
	<div class="container header-inner">
		<div class="brand">
			<span class="brand-mark">K</span>
			<span>Kanso Design System</span>
		</div>
		<nav class="header-nav" aria-label="Navigasi utama">
			<a href="#foundations">Foundations</a>
			<a href="#controls">Controls</a>
			<a href="#inputs">Inputs</a>
			<a href="#data">Data</a>
			<a href="#templates">Templates</a>
		</nav>
		<div style="display:flex; gap:8px; align-items:center;">
			<Button size="sm" variant="ghost" onclick={toggleTheme} aria-label="Ganti tema">
				{theme === 'dark' ? '🌙' : '☀️'}
			</Button>
		</div>
	</div>
</header>

<main id="main" class="container">
	<section class="hero">
		<span class="hero-badge">v1.0 · Monokrom Operasional</span>
		<h1>Design system dasar yang siap dipakai</h1>
		<p>Gabungan dari prototipe UI. Satu set token, satu set komponen, satu bahasa.</p>
		<div class="btn-row" style="margin-top:20px;">
			<Button variant="primary" onclick={() => showToast('Design system siap digunakan')}>Mulai</Button>
			<Button onclick={() => showToast('Perintah disalin')}>Salin perintah</Button>
		</div>
	</section>

	<section id="foundations" class="section-block">
		<div class="section-head">
			<div>
				<span class="section-num">01 // FOUNDATIONS</span>
				<h2 class="section-title">Token, warna, radius, tipografi</h2>
			</div>
		</div>
		<VitalStrip
			items={[
				{ label: 'Latensi', value: '11.4', unit: 'ms' },
				{ label: 'Throughput', value: '1.48', unit: 'k/s' },
				{ label: 'Uptime', value: '99.9', unit: '%' }
			]}
		/>
		<div class="grid-3" style="margin-top:16px;">
			<Card><div class="card-title">radius-sm · 6px</div><div class="card-desc">Badge, checkbox, kbd</div></Card>
			<Card><div class="card-title">radius-md · 8px</div><div class="card-desc">Button, input, tab, select</div></Card>
			<Card><div class="card-title">radius-lg · 10px</div><div class="card-desc">Card, panel, modal, sheet</div></Card>
		</div>
	</section>

	<section id="controls" class="section-block">
		<div class="section-head">
			<div>
				<span class="section-num">02 // CONTROLS</span>
				<h2 class="section-title">Tombol, tab, sakelar, checkbox</h2>
			</div>
		</div>
		<Card>
			<div class="btn-row">
				<Button variant="primary">Simpan</Button>
				<Button variant="secondary">Sekunder</Button>
				<Button>Batal</Button>
				<Button variant="ghost">Tautan</Button>
				<Button variant="outline">Outline</Button>
				<Button size="sm">Kecil</Button>
				<Button size="xs">XS</Button>
				<Button variant="dashed">Dashed</Button>
				<Button variant="destructive">Hapus</Button>
				<Button disabled>Disabled</Button>
			</div>
		</Card>
		<div class="grid-2" style="margin-top:16px;">
			<Card>
				<div class="card-title" style="margin-bottom:12px;">Segmented tabs</div>
				<div class="seg">
					<button type="button" class="seg-btn active" onclick={(e) => { const p = e.currentTarget.parentElement; p?.querySelectorAll('.seg-btn').forEach((b) => b.classList.remove('active')); e.currentTarget.classList.add('active'); }}>Hari ini</button>
					<button type="button" class="seg-btn" onclick={(e) => { const p = e.currentTarget.parentElement; p?.querySelectorAll('.seg-btn').forEach((b) => b.classList.remove('active')); e.currentTarget.classList.add('active'); }}>Minggu</button>
					<button type="button" class="seg-btn" onclick={(e) => { const p = e.currentTarget.parentElement; p?.querySelectorAll('.seg-btn').forEach((b) => b.classList.remove('active')); e.currentTarget.classList.add('active'); }}>Bulan</button>
				</div>
			</Card>
			<Card>
				<div class="card-title" style="margin-bottom:12px;">Sakelar &amp; checkbox</div>
				<div style="display:flex; flex-direction:column; gap:12px;">
					<Switch bind:checked={switchActive} label="Notifikasi email" onchange={() => showToast('Sakelar: ' + (switchActive ? 'AKTIF' : 'NONAKTIF'))} />
					<Checkbox bind:checked label="Saya setuju dengan syarat" />
				</div>
			</Card>
		</div>
	</section>

	<section id="inputs" class="section-block">
		<div class="section-head">
			<div>
				<span class="section-num">03 // INPUTS</span>
				<h2 class="section-title">Input, select, stepper, field</h2>
			</div>
		</div>
		<div class="grid-2">
			<Card>
				<div class="field" style="margin-bottom:12px;">
					<span class="field-label">Nama usaha</span>
					<input type="text" class="kanso-input" placeholder="Contoh: Kopi Kanso Renon" />
				</div>
				<div class="field" style="margin-bottom:12px;">
					<span class="field-label">Email</span>
					<div class="input-wrap">
						<span class="input-icon">@</span>
						<input type="email" class="kanso-input has-icon" placeholder="nama@usaha.id" />
					</div>
					<span class="field-hint">Kami tidak akan membagikan email Anda.</span>
				</div>
				<div class="field">
					<span class="field-label">Catatan</span>
					<textarea class="kanso-input" placeholder="Tulis catatan..."></textarea>
					<span class="field-error">Catatan wajib diisi.</span>
				</div>
			</Card>
			<Card>
				<div class="field" style="margin-bottom:12px;">
					<span class="field-label">Shift aktif</span>
					<Combobox
						options={options}
						bind:value={selectValue}
						onchange={(v: string) => showToast('Shift aktif: ' + v)}
					/>
				</div>
				<div class="field" style="margin-bottom:12px;">
					<span class="field-label">Jumlah porsi</span>
					<Stepper bind:value={stepperCount} suffix=" porsi" />
				</div>
				<div class="field">
					<span class="field-label">Terpilih</span>
					<span style="font-size:13px; color:var(--text-white);">{selectValue}</span>
				</div>
			</Card>
		</div>
	</section>

	<section id="data" class="section-block">
		<div class="section-head">
			<div>
				<span class="section-num">04 // DATA DISPLAY</span>
				<h2 class="section-title">Card, badge, vital strip, timeline, alert</h2>
			</div>
		</div>
		<div class="grid-2" style="margin-bottom:16px;">
			<Card>
				<div class="card-title">Ringkasan harian</div>
				<p class="card-desc" style="margin-bottom:12px;">Penjualan, transaksi, dan pelanggan.</p>
				<div style="display:flex; gap:6px; flex-wrap:wrap;">
					<Badge>Draft</Badge>
					<Badge variant="success">Aktif</Badge>
					<Badge variant="warning">Pending</Badge>
					<Badge variant="destructive">Gagal</Badge>
				</div>
			</Card>
			<Card>
				<div class="card-title">Pintasan</div>
				<p class="card-desc" style="margin-bottom:12px;">Tekan <Kbd>Ctrl</Kbd> + <Kbd>K</Kbd> untuk palet perintah.</p>
				<Alert variant="success">Sinkronisasi berhasil.</Alert>
			</Card>
		</div>
		<Card style="margin-bottom:16px;">
			<div class="card-title" style="margin-bottom:12px;">Linimasa aktivitas</div>
			<Timeline
				items={[
					{ title: 'Shift pagi dimulai', meta: '08:00 · Kasir A', active: true },
					{ title: 'Transaksi #1042', meta: '09:12 · Rp 45.000' },
					{ title: 'Sinkronisasi selesai', meta: '09:30 · sistem' }
				]}
			/>
		</Card>
		<div class="grid-3">
			<Alert variant="destructive">Koneksi terputus.</Alert>
			<Alert variant="warning">Stok menipis.</Alert>
			<Alert>Info netral.</Alert>
		</div>
	</section>

	<section id="templates" class="section-block">
		<div class="section-head">
			<div>
				<span class="section-num">05 // PAGE TEMPLATES</span>
				<h2 class="section-title">Landing page &amp; sandbox POS</h2>
			</div>
		</div>
		<Card style="margin-bottom:16px;">
			<span class="hero-badge">Kanso · Kasir &amp; Absensi</span>
			<h3 style="font-size:22px; font-weight:700; margin:10px 0 6px; color:var(--text-white); letter-spacing:-0.02em;">Satu alur kerja ringkas untuk operasional harian</h3>
			<p class="card-desc" style="margin-bottom:12px;">Kasir kilat, absensi tanpa ribet, laporan jernih.</p>
			<div class="feature-grid" style="margin-bottom:12px;">
				<div class="feature-card"><div class="feature-icon">01</div><h4 class="feature-title">Kasir Kilat</h4><p class="feature-desc">Transaksi cepat dengan pencarian menu.</p></div>
				<div class="feature-card"><div class="feature-icon">02</div><h4 class="feature-title">Absensi Tanpa Ribet</h4><p class="feature-desc">Clock in/out satu ketuk.</p></div>
				<div class="feature-card"><div class="feature-icon">03</div><h4 class="feature-title">Laporan Jernih</h4><p class="feature-desc">Ringkasan harian otomatis.</p></div>
			</div>
		</Card>
	</section>
</main>

<footer class="site-footer">
	<div class="container">Kanso Design System · monokrom operasional · v1.0</div>
</footer>

<div id="kanso-toast" class="toast" role="status" aria-live="polite">
	<span id="kanso-toast-label">Tersimpan</span>
</div>
