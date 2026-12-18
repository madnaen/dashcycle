# Implementation Roadmap: dashcycle

## Phase 1: Foundation & Environment Setup
- [ ] Inisialisasi proyek Tauri v2 dengan template React + TypeScript + Tailwind CSS di `/Users/mac/Developer/OpenSource/dashcycle`.
- [ ] Konfigurasi Tailwind CSS dengan dukungan Dark/Light mode (`darkMode: 'class'`).
- [ ] Setup `react-i18next` dengan file translasi dasar `en.json` dan `id.json`.
- [ ] Buat modul `config.rs` di Rust untuk membaca dan menyimpan `config.json` menggunakan `serde` dan `serde_json`.

## Phase 2: Core Business Logic & 2-Window Architecture
- [ ] Implementasi `monitor.rs` untuk mendeteksi daftar monitor Windows dan mengembalikan nama, resolusi, serta koordinatnya ke frontend.
- [ ] Implementasi manajemen Pop-out Display Window (`"display"`) di Rust: buka di koordinat monitor target, set *borderless fullscreen*, dan tutup/fokus ulang.
- [ ] Implementasi Rotation Engine (`scheduler.rs`) menggunakan `tokio::time::interval` untuk menghitung mundur durasi item aktif dan memancarkan event ke frontend.
- [ ] Implementasi Tauri Commands: `play_rotation`, `pause_rotation`, `next_item`, `prev_item`, `jump_to_item`, dan `force_refresh`.

## Phase 3: Main Dashboard UI & UX Polish
- [ ] Bangun tampilan Main Dashboard sesuai `05-design-guidelines.md` (Header, Now Playing Bar, Playlist List).
- [ ] Buat modal/form Add & Edit URL Playlist (validasi URL, input durasi dalam menit/detik, toggle auto-refresh).
- [ ] Buat halaman/modal Settings (pilih Monitor Target, tombol Identify Monitor, Tema Dark/Light, Bahasa EN/ID, toggle Auto-Start).
- [ ] Implementasi System Tray dengan menu cepat (Show Dashboard, Play/Pause, Next, Quit).

## Phase 4: Production Readiness & Open-Source Release
- [ ] Integrasi `tauri-plugin-autostart` untuk Windows startup.
- [ ] Pengujian skenario 24 jam dengan halaman Web dan Power BI Service (termasuk verifikasi *session persistence* login).
- [ ] Buat `README.md` lengkap (fitur, screenshot, cara build, lisensi MIT/Apache-2.0) untuk rilis open-source.
- [ ] Build installer Windows (`.msi` / `.exe` NSIS) dan uji coba di perangkat mini PC + TV target.

## Phase 5 (v0.5.0): Multi-Sequence / Multi-Screen
- [ ] Refactor `config.json` dari single `playlist[]` menjadi `screens[]` (masing-masing screen memiliki `target_monitor_name`, `layout`, dan `playlist[]` independen).
- [ ] Jalankan scheduler independen per screen di `scheduler.rs`.
- [ ] Tambahkan Screen/Channel switcher di Main Dashboard agar pengguna bisa mengontrol beberapa TV sekaligus dari satu layar kontrol.
