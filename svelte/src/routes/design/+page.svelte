<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '#lib/components/ui/card/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Alert, AlertDescription, AlertTitle } from '#lib/components/ui/alert/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import { Tabs, TabsContent, TabsList, TabsTrigger } from '#lib/components/ui/tabs/index.js';
	import { Kbd } from '#lib/components/ui/kbd/index.js';
	import { Separator } from '#lib/components/ui/separator/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { toast } from 'svelte-sonner';
	import { KansoSelect, Stepper, VitalStrip, Timeline } from '#lib/components/kanso/index.js';
	import { Check, Trash2, Plus } from '@lucide/svelte';

	let selectValue = $state('SH-01');
	let qty = $state(2);
	let checked = $state(false);
	let toggled = $state(true);
</script>

<svelte:head>
	<title>Kanso Design System</title>
</svelte:head>

<div class="container mx-auto max-w-5xl space-y-10 px-4 py-10">
	<header class="space-y-2">
		<h1 class="text-3xl font-bold tracking-tight">Kanso Design System</h1>
		<p class="text-muted-foreground">Komponen dasar berbasis shadcn-svelte + Tailwind, tema monokrom.</p>
	</header>

	<!-- Buttons -->
	<section class="space-y-3">
		<h2 class="text-xl font-semibold">Buttons</h2>
		<div class="flex flex-wrap gap-2">
			<Button>Default</Button>
			<Button variant="secondary">Secondary</Button>
			<Button variant="outline">Outline</Button>
			<Button variant="ghost">Ghost</Button>
			<Button variant="destructive"><Trash2 class="size-4" />Hapus</Button>
			<Button size="sm">Small</Button>
			<Button disabled>Disabled</Button>
		</div>
	</section>

	<Separator />

	<!-- Badges -->
	<section class="space-y-3">
		<h2 class="text-xl font-semibold">Badges</h2>
		<div class="flex flex-wrap gap-2">
			<Badge>Default</Badge>
			<Badge variant="secondary">Secondary</Badge>
			<Badge variant="outline">Outline</Badge>
			<Badge variant="destructive">Danger</Badge>
		</div>
	</section>

	<Separator />

	<!-- Inputs -->
	<section class="space-y-3">
		<h2 class="text-xl font-semibold">Inputs</h2>
		<div class="grid gap-4 sm:grid-cols-2">
			<div class="space-y-2">
				<Label for="name">Nama usaha</Label>
				<Input id="name" placeholder="Contoh: Kopi Kanso Renon" />
			</div>
			<div class="space-y-2">
				<Label for="note">Catatan</Label>
				<Textarea id="note" placeholder="Tulis catatan..." />
			</div>
		</div>
	</section>

	<Separator />

	<!-- KansoSelect -->
	<section class="space-y-3">
		<h2 class="text-xl font-semibold">Kanso Select (searchable)</h2>
		<div class="max-w-sm">
			<KansoSelect
				options={[
					{ value: 'SH-01', code: 'SH-01', label: 'Shift Pagi (08:00 – 16:00)' },
					{ value: 'SH-02', code: 'SH-02', label: 'Shift Sore (16:00 – 00:00)' },
					{ value: 'SH-03', code: 'SH-03', label: 'Shift Malam (00:00 – 08:00)', disabled: true },
					{ value: 'SH-04', code: 'SH-04', label: 'Supervisor Override' }
				]}
				bind:value={selectValue}
				onchange={(v) => toast(`Shift aktif: ${v}`)}
			/>
			<p class="mt-2 text-sm text-muted-foreground">Terpilih: {selectValue}</p>
		</div>
	</section>

	<Separator />

	<!-- Stepper -->
	<section class="space-y-3">
		<h2 class="text-xl font-semibold">Stepper</h2>
		<div class="flex items-center gap-3">
			<Stepper bind:value={qty} suffix=" porsi" />
			<span class="text-sm text-muted-foreground">Jumlah: {qty}</span>
		</div>
	</section>

	<Separator />

	<!-- Vital strip -->
	<section class="space-y-3">
		<h2 class="text-xl font-semibold">Vital Strip</h2>
		<VitalStrip
			items={[
				{ label: 'Latensi', value: '11.4', unit: 'ms' },
				{ label: 'Throughput', value: '1.48', unit: 'k/s' },
				{ label: 'Uptime', value: '99.9', unit: '%' }
			]}
		/>
	</section>

	<Separator />

	<!-- Timeline -->
	<section class="space-y-3">
		<h2 class="text-xl font-semibold">Timeline</h2>
		<Timeline
			items={[
				{ title: 'Shift pagi dimulai', meta: '08:00 · Kasir A', active: true },
				{ title: 'Transaksi #1042', meta: '09:12 · Rp 45.000' },
				{ title: 'Sinkronisasi selesai', meta: '09:30 · sistem' }
			]}
		/>
	</section>

	<Separator />

	<!-- Controls -->
	<section class="space-y-3">
		<h2 class="text-xl font-semibold">Controls</h2>
		<div class="flex flex-wrap items-center gap-6">
			<label class="flex items-center gap-2 text-sm">
				<Checkbox bind:checked />
				Saya setuju dengan syarat
			</label>
			<label class="flex items-center gap-2 text-sm">
				<Switch bind:checked={toggled} />
				Notifikasi email
			</label>
		</div>
	</section>

	<Separator />

	<!-- Tabs -->
	<section class="space-y-3">
		<h2 class="text-xl font-semibold">Tabs</h2>
		<Tabs value="today">
			<TabsList>
				<TabsTrigger value="today">Hari ini</TabsTrigger>
				<TabsTrigger value="week">Minggu</TabsTrigger>
				<TabsTrigger value="month">Bulan</TabsTrigger>
			</TabsList>
			<TabsContent value="today" class="text-sm text-muted-foreground">Ringkasan hari ini.</TabsContent>
			<TabsContent value="week" class="text-sm text-muted-foreground">Ringkasan minggu.</TabsContent>
			<TabsContent value="month" class="text-sm text-muted-foreground">Ringkasan bulan.</TabsContent>
		</Tabs>
	</section>

	<Separator />

	<!-- Alerts -->
	<section class="space-y-3">
		<h2 class="text-xl font-semibold">Alerts</h2>
		<div class="grid gap-3 sm:grid-cols-3">
			<Alert>
				<AlertTitle>Info</AlertTitle>
				<AlertDescription>Sinkronisasi berhasil.</AlertDescription>
			</Alert>
			<Alert variant="destructive">
				<AlertTitle>Gagal</AlertTitle>
				<AlertDescription>Koneksi terputus.</AlertDescription>
			</Alert>
		</div>
	</section>

	<Separator />

	<!-- Kbd + spinner -->
	<section class="space-y-3">
		<h2 class="text-xl font-semibold">Lainnya</h2>
		<div class="flex items-center gap-3 text-sm">
			<span>Tekan <Kbd>Ctrl</Kbd> + <Kbd>K</Kbd> untuk palet perintah.</span>
			<Spinner class="size-4" />
		</div>
	</section>

	<Separator />

	<!-- Toast -->
	<section class="space-y-3">
		<h2 class="text-xl font-semibold">Toast</h2>
		<div class="flex gap-2">
			<Button onclick={() => toast.success('Perubahan tersimpan')}>Toast sukses</Button>
			<Button variant="destructive" onclick={() => toast.error('Gagal menyimpan')}>Toast gagal</Button>
		</div>
	</section>

	<!-- Card demo -->
	<section class="space-y-3">
		<h2 class="text-xl font-semibold">Card</h2>
		<Card>
			<CardHeader>
				<CardTitle>Ringkasan harian</CardTitle>
				<CardDescription>Penjualan, transaksi, dan pelanggan.</CardDescription>
			</CardHeader>
			<CardContent>
				<p class="text-sm text-muted-foreground">Konten card di sini.</p>
			</CardContent>
		</Card>
	</section>
</div>
