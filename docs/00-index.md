# dashcycle - Project Documentation Index

**Project Name:** dashcycle  
**Status:** Blueprint & Specification Complete  
**Initialized:** 2026-12-18  
**Repository Path:** `/Users/mac/Developer/OpenSource/dashcycle`  

## Overview

`dashcycle` adalah aplikasi desktop open-source berbasis **Rust + Tauri v2** untuk Windows yang dirancang untuk memutar dan merotasi halaman web serta dashboard monitoring (seperti Power BI Service) secara otomatis di layar sekunder (TV/Wallboard). Aplikasi ini menggunakan arsitektur 2-window: **Main Dashboard** di layar utama (mini PC) sebagai pusat kontrol, dan **Pop-out Display Window** yang berjalan *fullscreen* di monitor *extended* (TV).

## Documentation Map

1. [01-prd.md](file:///Users/mac/Developer/OpenSource/dashcycle/docs/01-prd.md) - Product Requirements Document (Visi, Scope MVP, Functional & Non-Functional Requirements)
2. [02-user-personas.md](file:///Users/mac/Developer/OpenSource/dashcycle/docs/02-user-personas.md) - Profil Pengguna & User Journey Map
3. [03-system-architecture.md](file:///Users/mac/Developer/OpenSource/dashcycle/docs/03-system-architecture.md) - Tech Stack, Arsitektur 2-Window Tauri, dan Alur Data
4. [04-database-schema.md](file:///Users/mac/Developer/OpenSource/dashcycle/docs/04-database-schema.md) - Struktur Konfigurasi Lokal (`config.json`) & TypeScript/Rust Data Models
5. [05-design-guidelines.md](file:///Users/mac/Developer/OpenSource/dashcycle/docs/05-design-guidelines.md) - Design System, Color Tokens (Dark/Light Mode), Typography, dan Layout Control Panel
6. [06-implementation-roadmap.md](file:///Users/mac/Developer/OpenSource/dashcycle/docs/06-implementation-roadmap.md) - Rencana Eksekusi Bertahap (Phase 1 sampai Phase 4)

## Tech Stack Summary

| Layer | Technology |
| :--- | :--- |
| **Desktop Framework** | Tauri v2 (Rust Backend + WebView2 Windows) |
| **Frontend UI** | React 18 + TypeScript + Tailwind CSS |
| **Internationalization** | `i18next` / `react-i18next` (EN & ID) |
| **Local Storage** | JSON Config File (`config.json` via `serde_json`) |
| **Target OS** | Windows 10 / Windows 11 (x64) |
