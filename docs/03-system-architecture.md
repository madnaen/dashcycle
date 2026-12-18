# System Architecture: dashcycle

## 1. Tech Stack

| Layer | Technology | Alasan Pemilihan |
| :--- | :--- | :--- |
| **Core Runtime** | Rust + Tauri v2 | Performa tinggi, binary kecil, manajemen multi-window dan system tray native. |
| **Web Engine** | Microsoft Edge WebView2 | Bawaan Windows 10/11, mendukung penuh Power BI Service & web modern tanpa membundel Chromium. |
| **Frontend UI** | React 18 + TypeScript | Ekosistem luas, ramah bagi kontributor open-source. |
| **Styling** | Tailwind CSS | Pengembangan UI cepat, dukungan Dark/Light mode bawaan (`class` strategy). |
| **i18n** | `react-i18next` | Standar industri untuk multi-bahasa (EN/ID). |
| **Persistence** | `serde_json` (`config.json`) | Ringan, tidak butuh server database, mudah di-backup. |

## 2. Arsitektur 2-Window & Alur Data

```mermaid
flowchart TD
    subgraph "Layar Utama (Mini PC)"
        UI["Main Dashboard Window (React + Tailwind)"]
    end

    subgraph "Rust Backend (Tauri Core)"
        CMD["Tauri Commands (Play, Pause, JumpTo, SetMonitor)"]
        TIMER["Rotation Engine (Tokio Interval)"]
        CFG["Config Manager (config.json)"]
        MON["Monitor Detector (Tauri Window API)"]
    end

    subgraph "Layar Sekunder (TV Extended)"
        TV["Pop-out Display Window (WebView2 Fullscreen)"]
    end

    UI <-->|"IPC Events & Commands"| CMD
    CMD --> TIMER
    CMD <--> CFG
    CMD --> MON
    TIMER -->|"Navigate URL / Reload"| TV
    MON -->|"Set Position & Fullscreen"| TV
```

## 3. Mekanisme Penting

1. **Pop-out Display Window:** Dibuat menggunakan `tauri::WebviewWindowBuilder` dengan label `"display"`. Window ini tidak memuat UI React aplikasi, melainkan langsung mengarah ke URL eksternal (Web / Power BI) menggunakan `eval` atau navigasi URL langsung.
2. **Isolation & Focus:** Main Dashboard (`"main"`) tetap fokus di layar utama. Ketika URL pada window `"display"` berganti, aplikasi tidak mengambil alih fokus kursor dari layar utama.
3. **Session Persistence:** Tauri secara otomatis menyimpan data profil WebView2 di direktori AppData lokal, sehingga login Power BI tetap tersimpan.
