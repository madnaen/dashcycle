# Data & Configuration Schema: dashcycle

`dashcycle` menggunakan file konfigurasi lokal `config.json` yang disimpan di direktori AppData sistem (misal `%APPDATA%/com.dashcycle.app/config.json`).

## 1. Struktur Data (Entity Relationship)

```mermaid
erDiagram
    APP_CONFIG ||--|| APP_SETTINGS : contains
    APP_CONFIG ||--o{ PLAYLIST_ITEM : contains

    APP_CONFIG {
        string version
    }

    APP_SETTINGS {
        string language
        string theme
        string target_monitor_name
        boolean auto_start
        boolean start_minimized
        boolean auto_open_display
    }

    PLAYLIST_ITEM {
        string id
        string title
        string url
        number duration_seconds
        boolean auto_refresh
        boolean enabled
        number order
    }
```

## 2. Contoh `config.json`

```json
{
  "version": "1.0.0",
  "settings": {
    "language": "id",
    "theme": "dark",
    "target_monitor_name": "\\\\.\\DISPLAY2",
    "auto_start": true,
    "start_minimized": false,
    "auto_open_display": true
  },
  "playlist": [
    {
      "id": "item-1",
      "title": "Dashboard Penjualan (Web)",
      "url": "https://internal.company.com/sales",
      "duration_seconds": 1800,
      "auto_refresh": true,
      "enabled": true,
      "order": 0
    },
    {
      "id": "item-2",
      "title": "Power BI Operasional",
      "url": "https://app.powerbi.com/groups/me/reports/...",
      "duration_seconds": 1800,
      "auto_refresh": false,
      "enabled": true,
      "order": 1
    }
  ]
}
```

## 3. TypeScript & Rust Interfaces

```typescript
export type Language = 'en' | 'id';
export type Theme = 'dark' | 'light';

export interface AppSettings {
  language: Language;
  theme: Theme;
  target_monitor_name: string | null;
  auto_start: boolean;
  start_minimized: boolean;
  auto_open_display: boolean;
}

export interface PlaylistItem {
  id: string;
  title: string;
  url: string;
  duration_seconds: number;
  auto_refresh: boolean;
  enabled: boolean;
  order: number;
}

export interface AppConfig {
  version: string;
  settings: AppSettings;
  playlist: PlaylistItem[];
}
```
