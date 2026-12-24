export type Language = 'en' | 'id' | 'zh' | 'es' | 'ja' | 'fr';
export type Theme = 'dark' | 'light';

export type DisplayLayout = 'single' | 'split2' | 'grid4';

export interface AppSettings {
  language: Language;
  theme: Theme;
  target_monitor_name: string | null;
  auto_start: boolean;
  start_minimized: boolean;
  auto_open_display: boolean;
  display_layout?: DisplayLayout;
  active_hours_enabled?: boolean;
  active_hours_start?: string;
  active_hours_end?: string;
  watchdog_enabled?: boolean;
  remote_enabled?: boolean;
  remote_compact?: boolean;
  remote_port?: number;
  remote_relay_enabled?: boolean;
  remote_relay_url?: string;
  remote_device_id?: string;
  pin_lock_enabled?: boolean;
  pin_code?: string;
  developer_mode?: boolean;
  show_qr_on_tv?: boolean;
  qr_position?: 'bottom-right' | 'bottom-left' | 'top-right' | 'top-left';
  qr_scale?: number;
  power_schedule_enabled?: boolean;
  power_off_time?: string;
  power_off_action?: 'shutdown' | 'sleep';
  power_on_enabled?: boolean;
  power_on_time?: string;
}

export interface PlaylistItem {
  id: string;
  title: string;
  url: string;
  duration_seconds: number;
  auto_refresh: boolean;
  enabled: boolean;
  order: number;
  zoom_percent?: number;
  custom_css?: string;
  custom_js?: string;
  login_username?: string;
  login_password?: string;
}

export interface ScreenConfig {
  id: string;
  name: string;
  target_monitor_name: string | null;
  display_layout: DisplayLayout;
  playlist: PlaylistItem[];
}

export interface AppConfig {
  version: string;
  settings: AppSettings;
  playlist: PlaylistItem[];
  screens: ScreenConfig[];
}

export interface MonitorInfo {
  name: string;
  label?: string;
  width: number;
  height: number;
  x: number;
  y: number;
  is_primary: boolean;
}

export interface RotationSnapshot {
  screen_id: string;
  status: 'playing' | 'paused';
  current_index: number;
  current_item_id: string | null;
  remaining_seconds: number;
  display_open: boolean;
}
