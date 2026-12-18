# Changelog

All notable changes to `dashcycle` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.5.0] - 2026-12-18

### Added
- **Multi-Sequence / Multi-Screen Support:** Independent playlists, target monitors, layouts, and rotation timers per TV screen, with a Screen Switcher (`TV 1`, `TV 2`, `+`) in the Main Dashboard.
- **Unified Parent Window (`add_child`):** Split-screen (`Split 2` / `Grid 4`) now renders inside a single OS window across macOS, Windows, and Linux.

## [0.4.0] - 2026-12-18

### Added
- **Multi-Page Split-Screen (`Single` | `Split 2` | `Grid 4`):** Optional borderless multi-webview layout on the TV monitor with a resource usage notice.

## [0.3.0] - 2026-12-18

### Added
- **Multiplatform Keep Awake (`keepawake`):** Prevents display sleep across Windows, macOS, and Linux while rotation is active.
- **Enable/Disable Playlist Item:** Toggle individual URLs on/off without deleting them.
- **Keyboard Shortcuts:** `Space` (Play/Pause), `ArrowLeft`/`ArrowRight` (Prev/Next), `R` (Force Refresh).
- **Multiplatform CI/CD (`release.yml`):** Automated builds for Windows, macOS (Apple Silicon & Intel), and Linux on `v*` tags.

## [0.2.0] - 2026-12-18

### Added
- **Minimize to Tray on Close:** Closing the main dashboard hides it to the System Tray so TV playback continues uninterrupted.
- **Playlist Reorder:** Up/Down buttons in Settings to reorder playlist items.
- **Export / Import Config:** Backup and restore `dashcycle-config.json` across mini PCs.
- **GitHub Actions Release:** Automated Windows `.msi` / `.exe` installer builds on `v*` tags.

## [0.1.0] - 2026-12-18

### Added
- **2-Window Tauri v2 Architecture:** Main Dashboard (touch-friendly media controller) and borderless fullscreen Pop-out Display Window for extended TV monitors.
- **Rotation Engine (`scheduler.rs`):** Per-second countdown timer with Play, Pause, Stop, Next, Prev, Force Refresh, and on-demand Jump-to-Item.
- **Multi-Monitor Detection (`monitor.rs`):** Automatic monitor enumeration and target TV selection.
- **Local Config (`config.rs`):** Persistent `config.json` storage for playlist items, theme, language, and target monitor.
- **UI & Theme:** Built with `shadcn/ui`, `@karawangdev/karawang-theme` (Sanggabuana Dark & Pakisjaya Light), and `@karawangdev/karawang-sans` typography.
- **i18n & About:** Full English (EN) and Indonesian (ID) support, plus About section inside Settings.
