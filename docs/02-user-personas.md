# User Personas & Journey Map: dashcycle

## 1. Persona Utama: Staf Operasional / Admin Divisi (Internal)

- **Peran:** Staf Operasional / Supervisor Lantai
- **Lingkungan:** Mini PC Windows dengan layar sentuh kecil di meja kasir/pintu, terhubung ke TV 43 inci di dinding.
- **Motivasi:** Ingin TV selalu menampilkan data terbaru (Web operasional dan Power BI) secara bergantian tanpa perlu repot memindahkan mouse ke layar TV.
- **Pain Points:**
  - Sering lupa cara memindahkan tab browser ke layar TV.
  - Saat ada atasan atau tim bertanya soal data di Web 3 padahal TV sedang menampilkan Web 1, butuh cara cepat untuk langsung lompat ke Web 3 dari layar kecil.
- **Kebutuhan Inti:** Tombol kontrol besar dan jelas di layar mini PC, fitur *Jump-to-Item*, dan aplikasi langsung jalan otomatis saat mini PC dinyalakan pagi hari.

## 2. Persona Sekunder: IT Support / Open-Source Adopter

- **Peran:** System Administrator / Developer
- **Lingkungan:** Mengelola beberapa unit mini PC display di kantor cabang atau ruang NOC.
- **Motivasi:** Mencari pengganti Chrome + ekstensi yang lebih ringan, stabil, dan konfigurasinya mudah disalin antar mesin.
- **Pain Points:**
  - Chrome memakan terlalu banyak RAM di mini PC dengan spesifikasi terbatas (RAM 4GB/8GB).
  - Ekstensi browser sering bermasalah atau butuh login ulang.
- **Kebutuhan Inti:** Aplikasi ringan, file konfigurasi JSON yang mudah dicopy-paste, dan dokumentasi open-source yang jelas.

## User Journey Map

```mermaid
flowchart LR
    A["Install & Buka dashcycle"] --> B["Pilih Monitor TV di Dashboard"]
    B --> C["Tambah URL Web & Power BI (Set 30 Menit)"]
    C --> D["Klik Open Display Window (Pop-out ke TV)"]
    D --> E["TV Rotasi Otomatis"]
    E --> F["Butuh Cek Web 3 Mendadak: Klik Show Now di Mini PC"]
```
