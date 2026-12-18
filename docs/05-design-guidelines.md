# Design Guidelines: dashcycle

## 1. Brand Tone & Anti-Slop Directives

- **Karakter Visual:** Utilitarian, presisi, bersih, dan terinspirasi dari *hardware control console* / *broadcast switcher*. Dirancang agar nyaman dibaca pada layar kecil mini PC (resolusi 720p/1080p ukuran 7-10 inci) maupun layar desktop standar.
- **Anti-Slop Rules:**
  - **Tanpa Dekorasi Generik:** Dilarang menggunakan *gradient blobs*, *glassmorphism* berlebihan, atau *drop shadow* tebal yang mengaburkan hierarki. Gunakan *surface* flat dengan garis batas `1px` yang tegas (`border-slate-200` / `border-zinc-800`).
  - **Kepadatan Informasi Terukur:** Hindari padding raksasa atau kartu kosong yang membuang ruang di layar kecil mini PC. Setiap piksel harus punya fungsi kontrol atau status.
  - **Tanpa Teks Marketing:** Tidak ada kalimat basa-basi di dalam UI. Gunakan label singkat dan langsung (*"Next in 24:15"*, *"Show Now"*, *"Identify"*).
  - **Strictly No Emoji:** Seluruh label, tombol, badge status, dan notifikasi menggunakan teks jelas atau ikon vektor SVG (`lucide-react`), tanpa karakter emoji.

## 2. Color Palette & Tokens (Tailwind CSS)

Aplikasi mendukung **Dark Mode** (default, cocok untuk ruang monitoring) dan **Light Mode** menggunakan strategi `class="dark"` pada Tailwind.

| Semantic Token | Light Mode (Hex / Tailwind) | Dark Mode (Hex / Tailwind) | Peruntukan |
| :--- | :--- | :--- | :--- |
| **Background** | `#F8FAFC` (`slate-50`) | `#09090B` (`zinc-950`) | Latar belakang utama aplikasi |
| **Surface / Card** | `#FFFFFF` (`white`) | `#18181B` (`zinc-900`) | Panel kontrol, kartu playlist |
| **Border** | `#E2E8F0` (`slate-200`) | `#27272A` (`zinc-800`) | Garis pemisah antar komponen |
| **Text Primary** | `#0F172A` (`slate-900`) | `#F4F4F5` (`zinc-100`) | Judul, nama item, angka timer |
| **Text Muted** | `#64748B` (`slate-500`) | `#A1A1AA` (`zinc-400`) | URL, keterangan durasi |
| **Accent Primary** | `#059669` (`emerald-600`) | `#10B981` (`emerald-500`) | Tombol Play, status aktif/tayang |
| **Warning** | `#D97706` (`amber-600`) | `#F59E0B` (`amber-500`) | Status Paused |
| **Danger** | `#DC2626` (`red-600`) | `#EF4444` (`red-500`) | Tombol hapus, error koneksi |

## 3. Typography Scale

- **Primary Font:** `Inter`, system-ui, sans-serif.
- **Monospace Font:** `JetBrains Mono` / `Consolas` (khusus untuk countdown timer dan URL).
- **Scale:**
  - App Header: `16px` (`text-base font-semibold`)
  - Countdown Timer: `24px` (`text-2xl font-mono font-bold tabular-nums`)
  - Playlist Item Title: `14px` (`text-sm font-medium`)
  - Metadata / URL: `12px` (`text-xs text-muted`)

## 4. Layout Hierarchy (Main Dashboard)

```text
+-------------------------------------------------------------------+
| dashcycle          [Monitor: DISPLAY2 (TV)]  [Open TV] [Settings] |
+-------------------------------------------------------------------+
| NOW PLAYING                                                       |
| Dashboard Penjualan (Web)                       Next in: 24:15    |
| [ Play / Pause ]   [ Prev ]   [ Next ]   [ Force Refresh ]        |
+-------------------------------------------------------------------+
| PLAYLIST                                          [ + Add URL ]   |
| 1. [LIVE] Dashboard Penjualan (30m)        [Show Now] [Edit] [Del]|
| 2.        Power BI Operasional (30m)       [Show Now] [Edit] [Del]|
| 3.        Web Monitoring Antrean (15m)     [Show Now] [Edit] [Del]|
+-------------------------------------------------------------------+
```

## 5. Reusable Design System Components (`src/components/ui/`)

Untuk menjaga konsistensi visual dan menghindari kode UI yang berulang, seluruh antarmuka dibangun menggunakan komponen dasar berikut:

| Component | Variants / Props | Fungsi |
| :--- | :--- | :--- |
| `Button` | `variant`: `primary`, `secondary`, `ghost`, `danger` <br> `size`: `sm`, `md`, `touch` (min 36px) | Tombol aksi utama, playback, dan navigasi |
| `Panel` | `padding`: `none`, `sm`, `md` | Kontainer flat dengan border `1px` tanpa shadow |
| `Badge` | `variant`: `live`, `paused`, `neutral` | Penanda status tayangan di playlist dan header |
| `StatusDot` | `active`: `boolean` | Indikator titik status (emerald saat LIVE, amber saat PAUSED) |
| `Input` / `Select` | `label`, `error`, `mono` | Form input URL, durasi, dan pemilih monitor |
| `Modal` | `open`, `onClose`, `title` | Dialog Add/Edit URL dan Settings |

## 6. Accessibility (a11y)

- Semua tombol kontrol utama memiliki ukuran minimum `36x36px` agar mudah ditekan jika layar mini PC mendukung *touchscreen*.
- Fokus keyboard (`focus-visible:ring-2 focus-visible:ring-emerald-500`) aktif di seluruh elemen interaktif.
- Status "LIVE" dan "PAUSED" selalu disertai teks yang jelas, tidak hanya mengandalkan warna.
