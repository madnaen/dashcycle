# dashcycle

Lightweight Rust + Tauri v2 kiosk and dashboard rotator for Windows TV monitoring.

`dashcycle` is built for mini PCs connected to a secondary TV/wallboard. It separates the **Main Dashboard (Control Panel)** on your primary screen from a **Pop-out Display Window** running borderless fullscreen on your extended TV, rotating through Web pages and Power BI dashboards automatically.

## Features

- **2-Window Architecture:** Control Panel on your mini PC screen + borderless fullscreen Pop-out Display on your TV.
- **Auto-Rotation & On-Demand Jump:** Rotate URLs on a custom timer (default 30 minutes) or click **Show Now** to jump to any item immediately.
- **Power BI & Web Ready:** Uses Windows WebView2 with persistent session storage so internal Microsoft/Power BI logins stay signed in.
- **Lightweight:** Small binary footprint (~10 MB) without bundling a separate Chromium instance.
- **Multi-Language & Theme:** English (EN) and Indonesian (ID), with Dark Mode and Light Mode.

## Tech Stack

- **Backend:** Rust, Tauri v2
- **Frontend:** React, TypeScript, Tailwind CSS, `react-i18next`
- **Config Storage:** Local `config.json`

## Documentation

Full product and architecture specifications are available in [`docs/00-index.md`](docs/00-index.md).

## Development

```bash
npm install
npm run tauri dev
```

## License

MIT
