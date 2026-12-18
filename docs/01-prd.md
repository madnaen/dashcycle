# Product Requirements Document (PRD): dashcycle

## 1. Problem Statement & Kebutuhan Inti

Penggunaan mini PC Windows (seperti perangkat kasir atau display samping pintu) yang dihubungkan ke layar TV untuk kebutuhan monitoring menghadapi beberapa kendala jika hanya mengandalkan browser standar:
- Browser konvensional (Chrome/Edge) memakan RAM besar dan memiliki elemen UI yang tidak diperlukan (tab bar, address bar, ekstensi pihak ketiga).
- Sulit mengatur tampilan terpisah secara otomatis antara layar kecil mini PC (untuk kontrol) dan layar TV (untuk tampilan monitoring fullscreen).
- Ketika pengguna ingin melihat dashboard tertentu secara mendadak (misal melompat dari Web 1 ke Web 3), pengguna harus menyentuh jendela browser di layar TV secara manual.

**Value Proposition:**  
`dashcycle` menyediakan aplikasi desktop native yang sangat ringan (memanfaatkan WebView2 bawaan Windows dan backend Rust) dengan kontrol penuh dari layar utama mini PC untuk mengatur rotasi otomatis maupun perpindahan mendadak ke layar TV.

## 2. Target Pengguna

1. **Tim Operasional / Divisi Internal Kantor:** Memantau metrik operasional, antrean, atau dashboard Power BI secara terus-menerus di TV kantor tanpa gangguan.
2. **Komunitas Open-Source (IT Support, Pemilik Toko, NOC):** Membutuhkan solusi *digital signage* / *wallboard* gratis, ringan, bebas telemetri, dan mudah dikonfigurasi di Windows.

## 3. Goals & Success Metrics

| Metric | Target |
| :--- | :--- |
| **Ukuran Installer / Binary** | < 15 MB (memanfaatkan WebView2 sistem) |
| **Memory Overhead (App Core)** | < 50 MB di luar proses rendering halaman web |
| **Stabilitas Operasional** | Mampu berjalan 24/7 dengan fitur auto-reload tanpa memory leak pada scheduler |
| **Waktu Setup Awal** | < 3 menit dari instalasi hingga TV menayangkan playlist pertama |

## 4. Scope of Work

### In-Scope (MVP v1)
1. **Arsitektur 2-Window (Dashboard + Pop-out Display):** Main Dashboard di layar utama dan Pop-out Display Window *fullscreen* di monitor *extended* (TV).
2. **URL Playlist & Rotasi Otomatis:** Tambah, edit, hapus, dan urutkan daftar URL (Web & Power BI) dengan durasi tampil kustom per item (default 30 menit / 1800 detik).
3. **Kontrol Penuh & Jump-to-Item:** Tombol Play/Pause, Next/Prev, Force Refresh, serta klik langsung item mana saja di playlist untuk langsung menayangkannya di TV saat itu juga.
4. **Session Persistence & Auto-Reload:** Menyimpan cookies/sesi login (untuk Power BI Service internal) dan opsi auto-refresh berkala.
5. **Multi-Monitor Detection:** Deteksi otomatis monitor yang terhubung, tombol *Identify Monitor*, dan opsi *Open/Close Display Window*.
6. **Multi-Bahasa (i18n) & Tema:** Dukungan Bahasa Inggris (EN) dan Bahasa Indonesia (ID), serta Dark Mode dan Light Mode.
7. **System Tray & Auto-Start:** Minimize ke system tray dan opsi jalan otomatis saat Windows menyala.

### Out-of-Scope (Ditunda ke v2+)
- Remote control melalui jaringan lokal (LAN Web UI) atau Cloud CMS.
- Pemutar media lokal (file video MP4, gambar statis, atau PDF lokal).
- Penjadwalan berbasis jam/hari tertentu (cron schedule).

## 5. Functional Requirements

- **FR-1 (Multi-Monitor Management):** Sistem harus dapat mendeteksi daftar monitor aktif di Windows, menampilkan resolusi serta posisinya, dan membuka Pop-out Display Window tepat pada koordinat monitor yang dipilih dalam mode *borderless fullscreen*.
- **FR-2 (Playlist Management):** Pengguna dapat menambahkan item dengan `title`, `url`, `duration_seconds` (default 1800), dan `auto_refresh` (boolean). Data tersimpan otomatis ke `config.json`.
- **FR-3 (Rotation Engine):** Backend Rust menjalankan timer presisi per detik, mengirimkan *countdown* ke Main Dashboard, dan mengganti URL pada Pop-out Display Window saat waktu habis.
- **FR-4 (On-Demand Override / Jump-to-Item):** Pengguna dapat mengklik tombol "Show Now" pada item playlist mana saja di Main Dashboard untuk langsung mengganti halaman di Pop-out Display Window seketika dan mereset timer item tersebut.
- **FR-5 (Power BI & Web Session):** Pop-out Display Window menggunakan *persistent user data directory* WebView2 sehingga sesi login Microsoft/Power BI tetap bertahan meski aplikasi ditutup dan dibuka kembali.
- **FR-6 (i18n & Theme):** Perubahan bahasa (EN/ID) dan tema (Dark/Light) berlaku seketika tanpa perlu me-restart aplikasi atau mengganggu tayangan di TV.

## 6. Non-Functional Requirements

- **Performance:** Backend scheduler tidak boleh memblokir UI thread.
- **Reliability:** Jika Pop-out Display Window ditutup tidak sengaja, pengguna dapat membukanya kembali dari Main Dashboard dengan satu klik.
- **Security:** Aplikasi berjalan sepenuhnya lokal; tidak ada pengiriman data playlist atau kredensial ke server eksternal.
- **Accessibility:** Kontras warna memenuhi standar WCAG AA pada kedua tema (Dark dan Light).
