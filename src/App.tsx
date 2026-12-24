import { useEffect, useState } from 'react';
import { invoke, listen, isTauri } from './lib/tauri';
import { check } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';
import { useTranslation } from 'react-i18next';
import {
  Play,
  Pause,
  Square,
  SkipBack,
  SkipForward,
  RotateCw,
  Plus,
  Tv,
  Pencil,
  Trash2,
  ListMusic,
  SlidersHorizontal,
  ExternalLink,
  LogIn,
  ArrowUp,
  ArrowDown,
  Download,
  Upload,
  Eye,
  EyeOff,
  Copy,
  GripVertical,
  Lock,
  ChevronDown,
  Menu,
  Info,
} from 'lucide-react';
import { QRCodeSVG } from 'qrcode.react';
import { Logo } from '@/components/Logo';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Badge } from '@/components/ui/badge';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Progress } from '@/components/ui/progress';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogFooter,
} from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import type {
  AppConfig,
  MonitorInfo,
  PlaylistItem,
  RotationSnapshot,
  Language,
  Theme,
  DisplayLayout,
} from '@/types';

function formatTimer(seconds: number): string {
  const mins = Math.floor(seconds / 60);
  const secs = seconds % 60;
  return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
}

function InfoTip({ text }: { text: string }) {
  const [open, setOpen] = useState(false);

  useEffect(() => {
    if (!open) return;
    const close = () => setOpen(false);
    window.addEventListener('scroll', close, true);
    return () => window.removeEventListener('scroll', close, true);
  }, [open]);

  return (
    <span className="relative inline-flex items-center">
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        onBlur={() => setOpen(false)}
        title={text}
        aria-label={text}
        className={`rounded-full p-0.5 transition-colors ${
          open
            ? 'text-primary bg-primary/15'
            : 'text-muted-foreground/70 hover:text-foreground'
        }`}
      >
        <Info className="h-3.5 w-3.5" />
      </button>
      {open && (
        <span className="absolute left-0 top-full mt-1 z-50 w-56 rounded-md border bg-popover px-2.5 py-1.5 text-[11px] text-popover-foreground shadow-md leading-snug">
          {text}
        </span>
      )}
    </span>
  );
}

export default function App() {
  const identifyParams = new URLSearchParams(window.location.search);
  const identifyNum = identifyParams.get('identify');
  if (identifyNum) {
    return (
      <div className="h-screen w-screen flex flex-col items-center justify-center bg-[#090d0b] text-[#e6f4ec] border-4 border-[#10b981] select-none">
        <div className="text-6xl font-extrabold text-[#10b981] leading-none">{identifyNum}</div>
        <div className="text-base font-semibold mt-2">{identifyParams.get('name')}</div>
        <div className="text-xs text-[#8aa696] mt-0.5">{identifyParams.get('res')}</div>
      </div>
    );
  }

  const { t, i18n } = useTranslation();
  const [view, setView] = useState<'player' | 'manage'>('player');
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [monitors, setMonitors] = useState<MonitorInfo[]>([]);
  const [activeScreenId, setActiveScreenId] = useState<string>('screen-1');
  const [snapshots, setSnapshots] = useState<Record<string, RotationSnapshot>>({});
  const [updateStatus, setUpdateStatus] = useState<
    'idle' | 'checking' | 'available' | 'downloading' | 'up-to-date' | 'error'
  >('idle');
  const [updateVersion, setUpdateVersion] = useState<string | null>(null);
  const [updateError, setUpdateError] = useState<string | null>(null);
  const [forceFullWeb, setForceFullWeb] = useState(false);
  const [hostStats, setHostStats] = useState<{
    cpu_percent: number;
    ram_used_gb: number;
    ram_total_gb: number;
    ram_percent: number;
    uptime_seconds: number;
  } | null>(null);

  useEffect(() => {
    const fetchStats = () => {
      invoke<typeof hostStats>('get_host_stats').then(setHostStats).catch(() => {});
    };
    fetchStats();
    const iv = window.setInterval(fetchStats, 5000);
    return () => window.clearInterval(iv);
  }, []);

  useEffect(() => {
    if (!isTauri()) return;
    check()
      .then((update) => {
        if (update) {
          setUpdateVersion(update.version);
          setUpdateStatus('available');
        }
      })
      .catch(() => {});
  }, []);

  const snapshot: RotationSnapshot = snapshots[activeScreenId] ?? {
    screen_id: activeScreenId,
    status: 'paused',
    current_index: 0,
    current_item_id: null,
    remaining_seconds: 0,
    display_open: false,
  };

  const activeScreen =
    config?.screens.find((s) => s.id === activeScreenId) ?? config?.screens[0] ?? null;

  const [urlModalOpen, setUrlModalOpen] = useState(false);
  const [editingItem, setEditingItem] = useState<PlaylistItem | null>(null);
  const [formTitle, setFormTitle] = useState('');
  const [formUrl, setFormUrl] = useState('');
  const [formMinutes, setFormMinutes] = useState('30');
  const [formZoom, setFormZoom] = useState('100');
  const [formCustomCss, setFormCustomCss] = useState('');
  const [formCustomJs, setFormCustomJs] = useState('');
  const [formLoginUser, setFormLoginUser] = useState('');
  const [formLoginPass, setFormLoginPass] = useState('');
  const [showLoginPass, setShowLoginPass] = useState(false);
  const [formAutoRefresh, setFormAutoRefresh] = useState(false);
  const [dragItemId, setDragItemId] = useState<string | null>(null);
  const [localIp, setLocalIp] = useState<string | null>(null);
  const [settingsUnlocked, setSettingsUnlocked] = useState(false);
  const [pinPromptOpen, setPinPromptOpen] = useState(false);
  const [pinInput, setPinInput] = useState('');
  const [pinError, setPinError] = useState(false);
  const [advancedOpen, setAdvancedOpen] = useState(false);
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  const [quitConfirmOpen, setQuitConfirmOpen] = useState(false);
  const [renameOpen, setRenameOpen] = useState(false);
  const [renameValue, setRenameValue] = useState('');

  useEffect(() => {
    async function init() {
      const [cfg, mons, states] = await Promise.all([
        invoke<AppConfig>('get_config'),
        invoke<MonitorInfo[]>('list_monitors'),
        invoke<Record<string, RotationSnapshot>>('get_rotation_states'),
      ]);
      setConfig(cfg);
      if (cfg.screens.length > 0) {
        setActiveScreenId(cfg.screens[0].id);
      }
      setMonitors(mons);
      setSnapshots(states);
      i18n.changeLanguage(cfg.settings.language);
      document.documentElement.classList.toggle('dark', cfg.settings.theme === 'dark');
    }
    init();

    const unlisten = listen<Record<string, RotationSnapshot>>('rotation-tick', (event) => {
      setSnapshots(event.payload);
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [i18n]);

  useEffect(() => {
    let wasOffline = !navigator.onLine;
    const onOffline = () => {
      wasOffline = true;
    };
    const onOnline = () => {
      if (wasOffline) {
        wasOffline = false;
        invoke('force_refresh', { screenId: activeScreenId });
      }
    };
    window.addEventListener('offline', onOffline);
    window.addEventListener('online', onOnline);
    return () => {
      window.removeEventListener('offline', onOffline);
      window.removeEventListener('online', onOnline);
    };
    invoke<string | null>('get_local_ip').then(setLocalIp).catch(() => {});
  }, []);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (urlModalOpen || quitConfirmOpen) return;
      const mod = e.metaKey || e.ctrlKey;
      const key = e.key.toLowerCase();

      if (mod && key === 'q') {
        e.preventDefault();
        setQuitConfirmOpen(true);
        return;
      }
      if (mod && key === ',') {
        e.preventDefault();
        setView('manage');
        return;
      }
      if (mod && key === 'o') {
        e.preventDefault();
        handleToggleDisplay();
        return;
      }
      if (mod && key === 'r') {
        e.preventDefault();
        invoke('force_refresh', { screenId: activeScreenId });
        return;
      }

      const tag = (e.target as HTMLElement)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;

      if (e.code === 'Space') {
        e.preventDefault();
        invoke(snapshot.status === 'playing' ? 'pause_rotation' : 'play_rotation', {
          screenId: activeScreenId,
        });
      } else if (e.code === 'ArrowRight') {
        e.preventDefault();
        invoke('next_item', { screenId: activeScreenId });
      } else if (e.code === 'ArrowLeft') {
        e.preventDefault();
        invoke('prev_item', { screenId: activeScreenId });
      } else if (key === 'r' && !mod) {
        e.preventDefault();
        invoke('force_refresh', { screenId: activeScreenId });
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [urlModalOpen, quitConfirmOpen, snapshot.status, snapshot.display_open]);

  const persistConfig = async (next: AppConfig) => {
    setConfig(next);
    await invoke('save_config', { newConfig: next });
  };

  const updateActiveScreen = async (updater: (s: NonNullable<typeof activeScreen>) => NonNullable<typeof activeScreen>) => {
    if (!config || !activeScreen) return;
    const nextScreens = config.screens.map((s) =>
      s.id === activeScreen.id ? updater(s) : s,
    );
    await persistConfig({ ...config, screens: nextScreens });
  };

  const handleAddScreen = async () => {
    if (!config) return;
    const idx = config.screens.length + 1;
    const newScreen = {
      id: `screen-${Date.now()}`,
      name: `TV ${idx}`,
      target_monitor_name: null,
      display_layout: 'single' as DisplayLayout,
      playlist: [],
    };
    await persistConfig({ ...config, screens: [...config.screens, newScreen] });
    setActiveScreenId(newScreen.id);
  };

  const handleOpenRename = () => {
    if (!activeScreen) return;
    setRenameValue(activeScreen.name);
    setRenameOpen(true);
  };

  const handleRenameScreen = async () => {
    const trimmed = renameValue.trim();
    if (!trimmed || !activeScreen) return;
    await updateActiveScreen((s) => ({ ...s, name: trimmed }));
    setRenameOpen(false);
  };

  const handleDeleteScreen = async (screenId: string) => {
    if (!config || config.screens.length <= 1) return;
    const snap = snapshots[screenId];
    if (snap?.status === 'playing') {
      await invoke('pause_rotation', { screenId });
    }
    if (snap?.display_open) {
      await invoke('close_display_window', { screenId });
    }
    const remaining = config.screens.filter((s) => s.id !== screenId);
    await persistConfig({ ...config, screens: remaining });
    if (activeScreenId === screenId && remaining.length > 0) {
      setActiveScreenId(remaining[0].id);
    }
    const states = await invoke<Record<string, RotationSnapshot>>('get_rotation_states');
    setSnapshots(states);
  };

  const handleToggleDisplay = async () => {
    if (snapshot.display_open) {
      await invoke('close_display_window', { screenId: activeScreenId });
    } else {
      const enabled = activeScreen?.playlist.filter((i) => i.enabled) ?? [];
      const activeItem =
        enabled.find((i) => i.id === snapshot.current_item_id) ?? enabled[0];
      await invoke('open_display_window', {
        screenId: activeScreenId,
        monitorName: activeScreen?.target_monitor_name ?? null,
        initialUrl: activeItem?.url ?? null,
        layout: activeScreen?.display_layout ?? 'single',
        urls: enabled.map((i) => i.url),
      });
    }
    const states = await invoke<Record<string, RotationSnapshot>>('get_rotation_states');
    setSnapshots(states);
  };

  const handleStop = async () => {
    await invoke('pause_rotation', { screenId: activeScreenId });
    if (snapshot.display_open) {
      await invoke('close_display_window', { screenId: activeScreenId });
    }
    const states = await invoke<Record<string, RotationSnapshot>>('get_rotation_states');
    setSnapshots(states);
  };

  const handleSelectMonitor = async (name: string) => {
    await updateActiveScreen((s) => ({ ...s, target_monitor_name: name || null }));
  };

  const openAddModal = () => {
    setEditingItem(null);
    setFormTitle('');
    setFormUrl('');
    setFormMinutes('30');
    setFormZoom('100');
    setFormCustomCss('');
    setFormCustomJs('');
    setFormLoginUser('');
    setFormLoginPass('');
    setShowLoginPass(false);
    setFormAutoRefresh(false);
    setUrlModalOpen(true);
  };

  const openEditModal = (item: PlaylistItem) => {
    setEditingItem(item);
    setFormTitle(item.title);
    setFormUrl(item.url);
    setFormMinutes(String(Math.max(1, Math.round(item.duration_seconds / 60))));
    setFormZoom(String(item.zoom_percent ?? 100));
    setFormCustomCss(item.custom_css ?? '');
    setFormCustomJs(item.custom_js ?? '');
    setFormLoginUser(item.login_username ?? '');
    setFormLoginPass(item.login_password ?? '');
    setShowLoginPass(false);
    setFormAutoRefresh(item.auto_refresh);
    setUrlModalOpen(true);
  };

  const handleSaveItem = async (e: React.FormEvent) => {
    e.preventDefault();
    const rawUrl = formUrl.trim();
    if (!activeScreen || !rawUrl) return;
    const normalizedUrl = /^https?:\/\//i.test(rawUrl) ? rawUrl : `https://${rawUrl}`;
    let resolvedTitle = formTitle.trim();
    if (!resolvedTitle) {
      try {
        resolvedTitle = new URL(normalizedUrl).hostname.replace(/^www\./i, '');
      } catch {
        resolvedTitle = rawUrl;
      }
    }
    const duration_seconds = Math.max(5, Number(formMinutes) * 60 || 1800);
    const zoom_percent = Math.min(200, Math.max(50, Number(formZoom) || 100));

    let nextPlaylist: PlaylistItem[];
    if (editingItem) {
      nextPlaylist = activeScreen.playlist.map((item) =>
        item.id === editingItem.id
          ? {
              ...item,
              title: resolvedTitle,
              url: normalizedUrl,
              duration_seconds,
              zoom_percent,
              custom_css: formCustomCss.trim(),
              custom_js: formCustomJs.trim(),
              login_username: formLoginUser.trim(),
              login_password: formLoginPass,
              auto_refresh: formAutoRefresh,
            }
          : item,
      );
    } else {
      const newItem: PlaylistItem = {
        id: `item-${Date.now()}`,
        title: resolvedTitle,
        url: normalizedUrl,
        duration_seconds,
        zoom_percent,
        custom_css: formCustomCss.trim(),
        custom_js: formCustomJs.trim(),
        login_username: formLoginUser.trim(),
        login_password: formLoginPass,
        auto_refresh: formAutoRefresh,
        enabled: true,
        order: activeScreen.playlist.length,
      };
      nextPlaylist = [...activeScreen.playlist, newItem];
    }

    await updateActiveScreen((s) => ({ ...s, playlist: nextPlaylist }));
    setUrlModalOpen(false);
  };

  const handleDeleteItem = async (id: string) => {
    if (!activeScreen) return;
    const nextPlaylist = activeScreen.playlist.filter((i) => i.id !== id);
    await updateActiveScreen((s) => ({ ...s, playlist: nextPlaylist }));
  };

  const handleDuplicateItem = async (item: PlaylistItem) => {
    if (!activeScreen) return;
    const copy: PlaylistItem = {
      ...item,
      id: `item-${Date.now()}`,
      title: `${item.title} (Copy)`,
      order: activeScreen.playlist.length,
    };
    await updateActiveScreen((s) => ({ ...s, playlist: [...s.playlist, copy] }));
  };

  const handleDropItem = async (targetId: string) => {
    if (!activeScreen || !dragItemId || dragItemId === targetId) {
      setDragItemId(null);
      return;
    }
    const items = [...activeScreen.playlist];
    const fromIdx = items.findIndex((i) => i.id === dragItemId);
    const toIdx = items.findIndex((i) => i.id === targetId);
    if (fromIdx === -1 || toIdx === -1) {
      setDragItemId(null);
      return;
    }
    const [moved] = items.splice(fromIdx, 1);
    items.splice(toIdx, 0, moved);
    const reindexed = items.map((item, i) => ({ ...item, order: i }));
    setDragItemId(null);
    await updateActiveScreen((s) => ({ ...s, playlist: reindexed }));
  };

  const handleMoveItem = async (idx: number, direction: -1 | 1) => {
    if (!activeScreen) return;
    const target = idx + direction;
    if (target < 0 || target >= activeScreen.playlist.length) return;
    const next = [...activeScreen.playlist];
    [next[idx], next[target]] = [next[target], next[idx]];
    const reindexed = next.map((item, i) => ({ ...item, order: i }));
    await updateActiveScreen((s) => ({ ...s, playlist: reindexed }));
  };

  const handleToggleItemEnabled = async (id: string) => {
    if (!activeScreen) return;
    const nextPlaylist = activeScreen.playlist.map((item) =>
      item.id === id ? { ...item, enabled: !item.enabled } : item,
    );
    await updateActiveScreen((s) => ({ ...s, playlist: nextPlaylist }));
  };

  const handleExportConfig = () => {
    if (!config) return;
    const blob = new Blob([JSON.stringify(config, null, 2)], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'dashcycle-config.json';
    a.click();
    URL.revokeObjectURL(url);
  };

  const handleImportConfig = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    try {
      const text = await file.text();
      const parsed = JSON.parse(text) as AppConfig;
      if (parsed && parsed.settings && (Array.isArray(parsed.screens) || Array.isArray(parsed.playlist))) {
        await persistConfig(parsed);
        await i18n.changeLanguage(parsed.settings.language);
        document.documentElement.classList.toggle('dark', parsed.settings.theme === 'dark');
      }
    } catch {
      // ignore invalid JSON
    } finally {
      e.target.value = '';
    }
  };

  const handleThemeChange = async (theme: Theme) => {
    if (!config) return;
    document.documentElement.classList.toggle('dark', theme === 'dark');
    await persistConfig({ ...config, settings: { ...config.settings, theme } });
  };

  const handleLanguageChange = async (language: Language) => {
    if (!config) return;
    await i18n.changeLanguage(language);
    await persistConfig({ ...config, settings: { ...config.settings, language } });
  };

  const activeItem =
    activeScreen?.playlist.find((i) => i.id === snapshot.current_item_id) ?? null;
  const totalDuration = activeItem?.duration_seconds ?? 1800;
  const progressPct =
    totalDuration > 0
      ? Math.min(100, Math.max(0, ((totalDuration - snapshot.remaining_seconds) / totalDuration) * 100))
      : 0;

  if (!isTauri() && config?.settings.remote_compact && !forceFullWeb) {
    const enabledItems = activeScreen?.playlist.filter((i) => i.enabled) ?? [];
    return (
      <div className="min-h-screen w-full bg-background text-foreground p-4 flex flex-col items-center">
        <div className="w-full max-w-md flex flex-col gap-3">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <Logo className="h-6 w-6" />
              <span className="font-bold text-sm">dashcycle</span>
              <Badge variant={snapshot.status === 'playing' ? 'default' : 'secondary'}>
                {snapshot.status === 'playing' ? 'LIVE' : 'PAUSED'}
              </Badge>
            </div>
            <Button size="sm" variant="outline" onClick={() => setForceFullWeb(true)}>
              Full UI
            </Button>
          </div>
          <Card>
            <CardContent className="p-4 flex flex-col gap-3">
              <div>
                <div className="text-[10px] uppercase tracking-wider text-muted-foreground">Now Playing</div>
                <div className="text-base font-bold truncate">{activeItem?.title || '—'}</div>
                <div className="text-xs font-mono text-muted-foreground truncate">{activeItem?.url || '—'}</div>
              </div>
              <div className="text-3xl font-extrabold font-mono">
                {String(Math.floor(snapshot.remaining_seconds / 60)).padStart(2, '0')}:
                {String(snapshot.remaining_seconds % 60).padStart(2, '0')}
              </div>
              <div className="flex items-center justify-center gap-2">
                <Button size="icon" variant="outline" onClick={() => invoke('prev_item', { screenId: activeScreenId })}>
                  <SkipBack className="h-4 w-4" />
                </Button>
                {snapshot.status === 'playing' ? (
                  <Button onClick={() => invoke('pause_rotation', { screenId: activeScreenId })}>
                    <Pause className="h-4 w-4 mr-1.5" /> Pause
                  </Button>
                ) : (
                  <Button onClick={() => invoke('play_rotation', { screenId: activeScreenId })}>
                    <Play className="h-4 w-4 mr-1.5" /> Play
                  </Button>
                )}
                <Button size="icon" variant="outline" onClick={() => invoke('next_item', { screenId: activeScreenId })}>
                  <SkipForward className="h-4 w-4" />
                </Button>
                <Button size="icon" variant="outline" onClick={() => invoke('force_refresh', { screenId: activeScreenId })}>
                  <RotateCw className="h-4 w-4" />
                </Button>
              </div>
            </CardContent>
          </Card>
          <Card>
            <CardContent className="p-3 flex flex-col gap-1.5 max-h-[45vh] overflow-y-auto">
              {enabledItems.map((it, idx) => (
                <button
                  key={it.id}
                  onClick={() => invoke('jump_to_item', { screenId: activeScreenId, index: idx })}
                  className={`text-left p-2 rounded-lg border text-xs transition ${
                    it.id === activeItem?.id
                      ? 'border-primary bg-primary/10 font-semibold'
                      : 'border-transparent hover:bg-muted/50'
                  }`}
                >
                  <div className="truncate">{it.title}</div>
                  <div className="text-[10px] font-mono text-muted-foreground truncate">{it.url}</div>
                </button>
              ))}
            </CardContent>
          </Card>
        </div>
      </div>
    );
  }

  return (
    <div className="h-screen w-screen overflow-hidden flex flex-col bg-background text-foreground p-3 gap-2.5 select-none">
      {/* Compact Top Bar */}
      <header className="flex items-center justify-between gap-2 shrink-0">
        <div className="flex items-center gap-2">
          <Logo className="h-7 w-7" />
          {hostStats && (
            <div className="hidden lg:flex items-center gap-2 text-[11px] font-mono text-muted-foreground bg-muted/40 border rounded-full px-2.5 py-0.5 ml-1">
              <span>CPU {hostStats.cpu_percent}%</span>
              <span>•</span>
              <span>
                RAM {hostStats.ram_used_gb}/{hostStats.ram_total_gb}GB ({hostStats.ram_percent}%)
              </span>
              <span>•</span>
              <span>
                Up {Math.floor(hostStats.uptime_seconds / 3600)}h{' '}
                {Math.floor((hostStats.uptime_seconds % 3600) / 60)}m
              </span>
            </div>
          )}
          <span className="text-sm font-semibold tracking-tight">{t('app.name')}</span>
          <Badge variant={snapshot.status === 'playing' ? 'default' : 'secondary'}>
            {snapshot.status === 'playing' ? t('playback.live') : t('playback.paused')}
          </Badge>
          <div className="hidden sm:flex items-center gap-1 ml-1">
            {config?.screens.map((scr) => (
              <Button
                key={scr.id}
                variant={scr.id === activeScreenId ? 'secondary' : 'ghost'}
                size="sm"
                className="h-7 px-2 text-xs"
                onClick={() => setActiveScreenId(scr.id)}
              >
                {scr.name}
              </Button>
            ))}
            <Button
              variant="ghost"
              size="icon"
              className="h-7 w-7"
              onClick={handleAddScreen}
              title="Add Screen"
            >
              <Plus className="h-3.5 w-3.5" />
            </Button>
            {activeScreen && (
              <Button
                variant="ghost"
                size="icon"
                className="h-7 w-7"
                onClick={handleOpenRename}
                title="Rename Screen"
              >
                <Pencil className="h-3 w-3" />
              </Button>
            )}
            {config && config.screens.length > 1 && activeScreen && (
              <Button
                variant="ghost"
                size="icon"
                className="h-7 w-7 text-destructive hover:text-destructive"
                onClick={() => handleDeleteScreen(activeScreen.id)}
                title={`Delete ${activeScreen.name}`}
              >
                <Trash2 className="h-3 w-3" />
              </Button>
            )}
          </div>
        </div>

        <div className="flex items-center gap-2">
          <Button
            variant="outline"
            size="icon"
            className="sm:hidden h-8 w-8"
            onClick={() => setMobileMenuOpen((v) => !v)}
            aria-label="Menu"
          >
            <Menu className="h-4 w-4" />
          </Button>
          <div className="hidden sm:flex items-center gap-2">
          <Tabs
            value={view}
            onValueChange={(v) => {
              if (
                v === 'manage' &&
                config?.settings.pin_lock_enabled &&
                config.settings.pin_code &&
                !settingsUnlocked
              ) {
                setPinInput('');
                setPinError(false);
                setPinPromptOpen(true);
                return;
              }
              setView(v as 'player' | 'manage');
            }}
          >
            <TabsList className="h-8">
              <TabsTrigger value="player" className="text-xs gap-1.5 px-2.5">
                <ListMusic className="h-3.5 w-3.5" />
                {t('app.player')}
              </TabsTrigger>
              <TabsTrigger value="manage" className="text-xs gap-1.5 px-2.5">
                <SlidersHorizontal className="h-3.5 w-3.5" />
                {t('app.settings')}
              </TabsTrigger>
            </TabsList>
          </Tabs>

          <Button
            variant={snapshot.display_open ? 'destructive' : 'outline'}
            size="sm"
            onClick={handleToggleDisplay}
            className="gap-1.5"
          >
            <Tv className="h-3.5 w-3.5" />
            {snapshot.display_open ? t('app.closeTv') : t('app.openTv')}
          </Button>
          </div>
        </div>
      </header>

      {mobileMenuOpen && (
        <div className="sm:hidden rounded-lg border bg-card p-2.5 flex flex-col gap-2 shrink-0">
          <div className="flex gap-1.5">
            <Button
              variant={view === 'player' ? 'secondary' : 'ghost'}
              size="sm"
              className="flex-1 text-xs gap-1.5"
              onClick={() => {
                setView('player');
                setMobileMenuOpen(false);
              }}
            >
              <ListMusic className="h-3.5 w-3.5" />
              {t('app.player')}
            </Button>
            <Button
              variant={view === 'manage' ? 'secondary' : 'ghost'}
              size="sm"
              className="flex-1 text-xs gap-1.5"
              onClick={() => {
                setMobileMenuOpen(false);
                if (
                  config?.settings.pin_lock_enabled &&
                  config.settings.pin_code &&
                  !settingsUnlocked
                ) {
                  setPinInput('');
                  setPinError(false);
                  setPinPromptOpen(true);
                  return;
                }
                setView('manage');
              }}
            >
              <SlidersHorizontal className="h-3.5 w-3.5" />
              {t('app.settings')}
            </Button>
          </div>
          <Button
            variant={snapshot.display_open ? 'destructive' : 'outline'}
            size="sm"
            onClick={() => {
              handleToggleDisplay();
              setMobileMenuOpen(false);
            }}
            className="w-full gap-1.5 text-xs"
          >
            <Tv className="h-3.5 w-3.5" />
            {snapshot.display_open ? t('app.closeTv') : t('app.openTv')}
          </Button>
        </div>
      )}

      {/* Main Content */}
      {view === 'player' ? (
        <div className="flex-1 min-h-0 grid grid-cols-1 md:grid-cols-12 gap-2.5 overflow-y-auto md:overflow-hidden">
          {/* Left: Music-Player Style Controller */}
          <Card className="relative overflow-hidden md:col-span-7 flex flex-col justify-between min-h-[260px] md:min-h-0 py-4">
            {/* Ambient blurred web snapshot + fading emerald gradient overlay */}
            <div
              aria-hidden="true"
              className="pointer-events-none absolute inset-0 z-0 overflow-hidden"
            >
              <div className="absolute -top-16 -right-16 h-64 w-64 rounded-full bg-emerald-500/25 blur-3xl" />
              <div className="absolute -bottom-16 -left-16 h-56 w-56 rounded-full bg-amber-500/15 blur-3xl" />
              {activeItem && (
                <img
                  key={activeItem.url}
                  src={`https://api.microlink.io/?url=${encodeURIComponent(activeItem.url)}&screenshot=true&meta=false&embed=screenshot.url`}
                  alt=""
                  className="h-full w-full object-cover opacity-55 blur-[1px] scale-105"
                  onError={(e) => {
                    e.currentTarget.style.display = 'none';
                  }}
                />
              )}
              <div className="absolute inset-0 bg-gradient-to-t from-card via-card/75 to-emerald-500/15" />
            </div>

            <CardHeader className="relative z-10 pb-2">
              <p className="text-[11px] font-semibold uppercase tracking-wider text-muted-foreground">
                {t('playback.nowPlaying')}
              </p>
              <CardTitle className="truncate text-lg">
                {activeItem ? activeItem.title : t('playlist.empty')}
              </CardTitle>
              <p className="truncate font-mono text-xs text-muted-foreground">
                {activeItem ? activeItem.url : '-'}
              </p>
            </CardHeader>

            <CardContent className="relative z-10 flex flex-col gap-3 my-auto">
              <div className="flex items-baseline justify-between">
                <span className="font-mono text-4xl font-bold tabular-nums tracking-tight">
                  {formatTimer(snapshot.remaining_seconds)}
                </span>
                <span className="text-xs text-muted-foreground">
                  {t('playback.nextIn')}
                </span>
              </div>
              <Progress value={progressPct} className="h-2" />
            </CardContent>

            <CardContent className="relative z-10 flex items-center justify-between gap-2 pt-3 border-t">
              <div className="flex items-center gap-2">
                <Button
                  variant="outline"
                  size="icon"
                  className="h-10 w-10 rounded-full"
                  onClick={() => invoke('prev_item', { screenId: activeScreenId })}
                  aria-label={t('playback.prev')}
                >
                  <SkipBack className="h-4 w-4 fill-current" />
                </Button>

                {snapshot.status === 'playing' ? (
                  <Button
                    size="lg"
                    className="h-11 rounded-full px-6 gap-2"
                    onClick={() => invoke('pause_rotation', { screenId: activeScreenId })}
                  >
                    <Pause className="h-4 w-4 fill-current" />
                    {t('playback.pause')}
                  </Button>
                ) : (
                  <Button
                    size="lg"
                    className="h-11 rounded-full px-6 gap-2"
                    onClick={() => invoke('play_rotation', { screenId: activeScreenId })}
                  >
                    <Play className="h-4 w-4 fill-current" />
                    {t('playback.play')}
                  </Button>
                )}

                <Button
                  variant="outline"
                  size="icon"
                  className="h-10 w-10 rounded-full"
                  onClick={handleStop}
                  aria-label="Stop"
                >
                  <Square className="h-3.5 w-3.5 fill-current" />
                </Button>

                <Button
                  variant="outline"
                  size="icon"
                  className="h-10 w-10 rounded-full"
                  onClick={() => invoke('next_item', { screenId: activeScreenId })}
                  aria-label={t('playback.next')}
                >
                  <SkipForward className="h-4 w-4 fill-current" />
                </Button>
              </div>

              <Button
                variant="ghost"
                size="icon"
                className="h-10 w-10 rounded-full"
                onClick={() => invoke('force_refresh', { screenId: activeScreenId })}
                aria-label={t('playback.refresh')}
              >
                <RotateCw className="h-4 w-4" />
              </Button>
            </CardContent>
          </Card>

          {/* Right: Compact Tap-to-Play Queue */}
          <Card className="md:col-span-5 flex flex-col min-h-[180px] md:min-h-0 py-3">
            <CardHeader className="flex flex-row items-center justify-between pb-2 border-b space-y-0">
              <CardTitle className="text-xs font-semibold uppercase tracking-wider text-muted-foreground">
                {t('playlist.title')} ({activeScreen?.playlist.length ?? 0})
              </CardTitle>
              <Button variant="ghost" size="icon" className="h-7 w-7" onClick={openAddModal}>
                <Plus className="h-4 w-4" />
              </Button>
            </CardHeader>

            <CardContent className="flex-1 overflow-y-auto flex flex-col gap-1 pt-2 px-3">
              {!activeScreen || activeScreen.playlist.length === 0 ? (
                <p className="py-8 text-center text-xs text-muted-foreground">
                  {t('playlist.empty')}
                </p>
              ) : (
                activeScreen.playlist.map((item, idx) => {
                  const isActive = item.id === snapshot.current_item_id;
                  return (
                    <button
                      key={item.id}
                      onClick={() =>
                        invoke('jump_to_item', {
                          screenId: activeScreenId,
                          itemId: item.id,
                        })
                      }
                      className={`w-full text-left rounded-md px-2.5 py-2 transition-colors flex items-center justify-between gap-2 cursor-pointer border ${
                        isActive
                          ? 'border-primary/40 bg-primary/10'
                          : 'border-transparent hover:bg-muted'
                      }`}
                    >
                      <div className="min-w-0 flex-1 flex items-center gap-2">
                        <span className="font-mono text-xs text-muted-foreground">
                          {idx + 1}
                        </span>
                        <span className="truncate text-xs font-medium">{item.title}</span>
                      </div>
                      <span className="font-mono text-[11px] text-muted-foreground shrink-0">
                        {Math.round(item.duration_seconds / 60)}m
                      </span>
                    </button>
                  );
                })
              )}
            </CardContent>
          </Card>
        </div>
      ) : (
        /* Dedicated Manage, Settings & About View */
        <div className="flex-1 min-h-0 overflow-y-auto flex flex-col gap-2.5 pr-0.5">
          <div className="grid grid-cols-1 md:grid-cols-12 gap-2.5 shrink-0">
          <Card className="md:col-span-7 flex flex-col min-h-0 py-3">
            <CardHeader className="flex flex-row items-center justify-between pb-2 border-b space-y-0">
              <CardTitle className="text-xs font-semibold uppercase tracking-wider text-muted-foreground">
                {t('playlist.title')}
              </CardTitle>
              <Button size="sm" onClick={openAddModal} className="gap-1.5">
                <Plus className="h-3.5 w-3.5" />
                {t('playlist.addUrl')}
              </Button>
            </CardHeader>
            <CardContent className="flex-1 overflow-y-auto divide-y pt-2">
              {activeScreen?.playlist.map((item, idx) => (
                <div
                  key={item.id}
                  draggable
                  onDragStart={() => setDragItemId(item.id)}
                  onDragOver={(e) => e.preventDefault()}
                  onDrop={() => handleDropItem(item.id)}
                  className="flex items-center justify-between gap-2 py-2 cursor-grab active:cursor-grabbing"
                >
                  <GripVertical className="h-3.5 w-3.5 text-muted-foreground/60 shrink-0" />
                  <div className="min-w-0 flex-1">
                    <p className="truncate text-sm font-medium">{item.title}</p>
                    <p className="truncate font-mono text-xs text-muted-foreground">
                      {item.url}
                    </p>
                  </div>
                  <div className="flex items-center gap-0.5 shrink-0">
                    <Button
                      variant="ghost"
                      size="icon"
                      className="h-7 w-7"
                      disabled={idx === 0}
                      onClick={() => handleMoveItem(idx, -1)}
                      aria-label="Move up"
                    >
                      <ArrowUp className="h-3.5 w-3.5" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      className="h-7 w-7"
                      disabled={idx === (activeScreen?.playlist.length ?? 0) - 1}
                      onClick={() => handleMoveItem(idx, 1)}
                      aria-label="Move down"
                    >
                      <ArrowDown className="h-3.5 w-3.5" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      className="h-7 w-7"
                      onClick={() => handleToggleItemEnabled(item.id)}
                      aria-label={item.enabled ? 'Disable' : 'Enable'}
                      title={item.enabled ? 'Disable' : 'Enable'}
                    >
                      {item.enabled ? (
                        <Eye className="h-3.5 w-3.5" />
                      ) : (
                        <EyeOff className="h-3.5 w-3.5 text-muted-foreground" />
                      )}
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      className="h-7 w-7"
                      onClick={() => invoke('open_login_window', { url: item.url })}
                      aria-label="Login"
                      title="Login"
                    >
                      <LogIn className="h-3.5 w-3.5" />
                    </Button>
                    <Switch
                      checked={item.enabled}
                      onCheckedChange={async (enabled) => {
                        if (!config || !activeScreen) return;
                        const nextPlaylist = activeScreen.playlist.map((p) =>
                          p.id === item.id ? { ...p, enabled } : p
                        );
                        await persistConfig({
                          ...config,
                          screens: config.screens.map((s) =>
                            s.id === activeScreen.id ? { ...s, playlist: nextPlaylist } : s
                          ),
                        });
                      }}
                      aria-label={item.enabled ? 'Disable' : 'Enable'}
                    />
                    <Button
                      variant="ghost"
                      size="icon"
                      className="h-7 w-7"
                      onClick={() => handleDuplicateItem(item)}
                      aria-label="Duplicate"
                      title="Duplicate"
                    >
                      <Copy className="h-3.5 w-3.5" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      className="h-7 w-7"
                      onClick={() => openEditModal(item)}
                      aria-label={t('playlist.edit')}
                    >
                      <Pencil className="h-3.5 w-3.5" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      className="h-7 w-7 text-destructive"
                      onClick={() => handleDeleteItem(item.id)}
                      aria-label={t('playlist.delete')}
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </Button>
                  </div>
                </div>
              ))}
            </CardContent>
          </Card>

          <Card className="md:col-span-5 flex flex-col gap-3 py-3">
            <CardHeader className="pb-2 border-b">
              <CardTitle className="text-xs font-semibold uppercase tracking-wider text-muted-foreground">
                {t('app.settings')}
              </CardTitle>
            </CardHeader>
            <CardContent className="flex flex-col gap-3">
              <div className="flex flex-col gap-1.5">
                <div className="flex items-center justify-between">
                  <Label>{t('settings.targetMonitor')}</Label>
                  <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    className="h-6 px-2 text-[11px]"
                    onClick={() => invoke('identify_monitors')}
                  >
                    {t('settings.identify')}
                  </Button>
                </div>
                <Select
                  value={activeScreen?.target_monitor_name ?? ''}
                  onValueChange={handleSelectMonitor}
                >
                  <SelectTrigger className="w-full">
                    <SelectValue placeholder={t('app.noMonitor')} />
                  </SelectTrigger>
                  <SelectContent>
                    {monitors.map((m) => (
                      <SelectItem key={m.name} value={m.name}>
                        {m.label ?? m.name} ({m.width}x{m.height})
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>

              <div className="flex flex-col gap-2.5 pt-2 border-t">
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-1">
                    <Label htmlFor="auto-start" className="text-xs font-normal cursor-pointer">
                      {t('settings.autoStart')}
                    </Label>
                    <InfoTip text="Jalankan dashcycle otomatis saat Windows/macOS/Linux menyala." />
                  </div>
                  <Switch
                    id="auto-start"
                    checked={config?.settings.auto_start ?? false}
                    onCheckedChange={async (enabled) => {
                      if (!config) return;
                      await invoke('set_autostart', { enabled }).catch(() => {});
                      await persistConfig({
                        ...config,
                        settings: { ...config.settings, auto_start: enabled },
                      });
                    }}
                  />
                </div>
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-1">
                    <Label htmlFor="auto-open" className="text-xs font-normal cursor-pointer">
                      {t('settings.autoOpen')}
                    </Label>
                    <InfoTip text="Langsung buka jendela TV dan mulai rotasi saat aplikasi dibuka." />
                  </div>
                  <Switch
                    id="auto-open"
                    checked={config?.settings.auto_open_display ?? true}
                    onCheckedChange={async (enabled) => {
                      if (!config) return;
                      await persistConfig({
                        ...config,
                        settings: { ...config.settings, auto_open_display: enabled },
                      });
                    }}
                  />
                </div>
              </div>

              <div className="pt-2 border-t">
                <button
                  type="button"
                  onClick={() => setAdvancedOpen((v) => !v)}
                  className="flex w-full items-center justify-between py-1 text-xs font-medium text-muted-foreground hover:text-foreground transition-colors"
                >
                  <span>{t('settings.advanced')}</span>
                  <ChevronDown
                    className={`h-3.5 w-3.5 transition-transform ${advancedOpen ? 'rotate-180' : ''}`}
                  />
                </button>
                {advancedOpen && (
                  <div className="flex flex-col gap-2.5 pt-2">
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-1">
                    <Label htmlFor="watchdog" className="text-xs font-normal cursor-pointer">
                      {t('settings.watchdog')}
                    </Label>
                    <InfoTip text="Cek koneksi URL sebelum pindah; lewati otomatis jika web sedang down." />
                  </div>
                  <Switch
                    id="watchdog"
                    checked={config?.settings.watchdog_enabled ?? false}
                    onCheckedChange={async (enabled) => {
                      if (!config) return;
                      await persistConfig({
                        ...config,
                        settings: { ...config.settings, watchdog_enabled: enabled },
                      });
                    }}
                  />
                </div>
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-1">
                    <Label htmlFor="active-hours" className="text-xs font-normal cursor-pointer">
                      {t('settings.activeHours')}
                    </Label>
                    <InfoTip text="Otomatis pause dan tutup jendela TV di luar jam operasional." />
                  </div>
                  <Switch
                    id="active-hours"
                    checked={config?.settings.active_hours_enabled ?? false}
                    onCheckedChange={async (enabled) => {
                      if (!config) return;
                      await persistConfig({
                        ...config,
                        settings: { ...config.settings, active_hours_enabled: enabled },
                      });
                    }}
                  />
                </div>
                {config?.settings.active_hours_enabled && (
                  <div className="flex items-center gap-2 pl-2">
                    <Input
                      type="time"
                      className="h-7 text-xs"
                      value={config.settings.active_hours_start ?? '08:00'}
                      onChange={async (e) => {
                        await persistConfig({
                          ...config,
                          settings: { ...config.settings, active_hours_start: e.target.value },
                        });
                      }}
                    />
                    <span className="text-xs text-muted-foreground">–</span>
                    <Input
                      type="time"
                      className="h-7 text-xs"
                      value={config.settings.active_hours_end ?? '17:00'}
                      onChange={async (e) => {
                        await persistConfig({
                          ...config,
                          settings: { ...config.settings, active_hours_end: e.target.value },
                        });
                      }}
                    />
                  </div>
                )}
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-1">
                    <Label htmlFor="power-schedule" className="text-xs font-normal cursor-pointer">
                      Auto Power Off / On
                    </Label>
                    <InfoTip text="Matikan/sleep PC otomatis di jam tertentu, dan jadwalkan nyala otomatis (Linux rtcwake, macOS pmset, Windows Wake Timer dari Sleep; Shutdown total di Windows butuh RTC Alarm di BIOS)." />
                  </div>
                  <Switch
                    id="power-schedule"
                    checked={config?.settings.power_schedule_enabled ?? false}
                    onCheckedChange={async (enabled) => {
                      if (!config) return;
                      await persistConfig({
                        ...config,
                        settings: { ...config.settings, power_schedule_enabled: enabled },
                      });
                    }}
                  />
                </div>
                {config?.settings.power_schedule_enabled && (
                  <div className="space-y-2 pl-2 border-l border-border/60">
                    <div className="flex items-center gap-2">
                      <span className="text-[11px] text-muted-foreground w-14 shrink-0">Auto Off</span>
                      <Input
                        type="time"
                        className="h-7 text-xs flex-1"
                        value={config.settings.power_off_time ?? '18:00'}
                        onChange={async (e) => {
                          await persistConfig({
                            ...config,
                            settings: { ...config.settings, power_off_time: e.target.value },
                          });
                        }}
                      />
                      <Select
                        value={config.settings.power_off_action ?? 'shutdown'}
                        onValueChange={async (val: 'shutdown' | 'sleep') => {
                          await persistConfig({
                            ...config,
                            settings: { ...config.settings, power_off_action: val },
                          });
                        }}
                      >
                        <SelectTrigger className="h-7 text-xs w-28">
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          <SelectItem value="shutdown">Shutdown</SelectItem>
                          <SelectItem value="sleep">Sleep</SelectItem>
                        </SelectContent>
                      </Select>
                    </div>
                    <div className="flex items-center justify-between gap-2">
                      <Label htmlFor="power-on" className="text-[11px] text-muted-foreground cursor-pointer">
                        Auto On (Wake)
                      </Label>
                      <div className="flex items-center gap-2">
                        {config.settings.power_on_enabled && (
                          <Input
                            type="time"
                            className="h-7 text-xs w-28"
                            value={config.settings.power_on_time ?? '07:00'}
                            onChange={async (e) => {
                              await persistConfig({
                                ...config,
                                settings: { ...config.settings, power_on_time: e.target.value },
                              });
                            }}
                          />
                        )}
                        <Switch
                          id="power-on"
                          checked={config.settings.power_on_enabled ?? false}
                          onCheckedChange={async (enabled) => {
                            await persistConfig({
                              ...config,
                              settings: { ...config.settings, power_on_enabled: enabled },
                            });
                          }}
                        />
                      </div>
                    </div>
                    <div className="flex items-center gap-1.5 pt-1">
                      <Button
                        size="sm"
                        variant="outline"
                        className="h-6 px-2 text-[11px] flex-1"
                        onClick={() => invoke('system_power_action', { action: 'sleep' })}
                      >
                        Sleep Now
                      </Button>
                      <Button
                        size="sm"
                        variant="outline"
                        className="h-6 px-2 text-[11px] flex-1"
                        onClick={() => invoke('system_power_action', { action: 'restart' })}
                      >
                        Restart
                      </Button>
                      <Button
                        size="sm"
                        variant="destructive"
                        className="h-6 px-2 text-[11px] flex-1"
                        onClick={() => invoke('system_power_action', { action: 'shutdown' })}
                      >
                        Shutdown
                      </Button>
                    </div>
                  </div>
                )}
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-1">
                    <Label htmlFor="lan-remote" className="text-xs font-normal cursor-pointer">
                      {t('settings.lanRemote')} (Port {config?.settings.remote_port ?? 4321})
                    </Label>
                    <InfoTip text="Kontrol TV dari browser HP di jaringan Wi-Fi/LAN yang sama (perlu restart app)." />
                  </div>
                  <Switch
                    id="lan-remote"
                    checked={config?.settings.remote_enabled ?? false}
                    onCheckedChange={async (enabled) => {
                      if (!config) return;
                      await persistConfig({
                        ...config,
                        settings: { ...config.settings, remote_enabled: enabled },
                      });
                    }}
                  />
                </div>
                {config?.settings.remote_enabled && (() => {
                  const relayOn = config.settings.remote_relay_enabled ?? true;
                  const relayBase = (config.settings.remote_relay_url || 'https://dashcycle-relay.mgmp-basasunda.workers.dev').replace(/\/+$/, '');
                  const deviceId = config.settings.remote_device_id || '';
                  const qrUrl = relayOn && deviceId
                    ? `${relayBase}/?id=${deviceId}`
                    : `http://${localIp ?? '127.0.0.1'}:${config.settings.remote_port ?? 4321}`;
                  return (
                    <>
                      <div className="flex items-center justify-between gap-2">
                        <div className="flex items-center gap-1">
                          <Label htmlFor="cloud-relay" className="text-xs font-normal cursor-pointer">
                            Cloud Remote (Any Network)
                          </Label>
                          <InfoTip text="Aktifkan agar QR Code bisa di-scan dari jaringan mana saja (4G/5G/Wi-Fi berbeda) tanpa satu jaringan LAN. Password login tidak pernah dikirim ke relay." />
                        </div>
                        <Switch
                          id="cloud-relay"
                          checked={relayOn}
                          onCheckedChange={async (enabled) => {
                            await persistConfig({
                              ...config,
                              settings: { ...config.settings, remote_relay_enabled: enabled },
                            });
                          }}
                        />
                      </div>
                      <div className="flex items-center gap-3 rounded-lg border bg-muted/30 p-2.5">
                        <div className="rounded bg-white p-1.5 shrink-0">
                          <QRCodeSVG value={qrUrl} size={72} />
                        </div>
                        <div className="min-w-0 flex-1 space-y-0.5">
                          <p className="text-[11px] font-medium">
                            {relayOn ? 'Scan from anywhere (no same Wi-Fi needed)' : t('settings.scanFromPhone')}
                          </p>
                          <p className="font-mono text-[11px] text-primary break-all">
                            {qrUrl}
                          </p>
                          {!relayOn && (
                            <p className="text-[10px] text-muted-foreground leading-snug pt-0.5">
                              Tip: Set static IP di router jika QR ini mau di-print/tempel.
                            </p>
                          )}
                        </div>
                      </div>
                    </>
                  );
                })()}
                {config?.settings.remote_enabled && (
                  <div className="flex items-center justify-between gap-2">
                    <div className="flex items-center gap-1">
                      <Label htmlFor="qr-on-tv" className="text-xs font-normal cursor-pointer">
                        Show Remote QR on TV
                      </Label>
                      <InfoTip text="Tampilkan QR Code kecil di pojok kanan bawah layar TV untuk akses cepat dari HP." />
                    </div>
                    <Switch
                      id="qr-on-tv"
                      checked={config?.settings.show_qr_on_tv ?? false}
                      onCheckedChange={async (enabled) => {
                        if (!config) return;
                        await persistConfig({
                          ...config,
                          settings: { ...config.settings, show_qr_on_tv: enabled },
                        });
                      }}
                    />
                  </div>
                )}
                {config?.settings.remote_enabled && config?.settings.show_qr_on_tv && (
                  <div className="grid grid-cols-2 gap-2 pl-2">
                    <Select
                      value={config.settings.qr_position ?? 'bottom-right'}
                      onValueChange={async (val) => {
                        if (!config) return;
                        await persistConfig({
                          ...config,
                          settings: {
                            ...config.settings,
                            qr_position: val as 'bottom-right' | 'bottom-left' | 'top-right' | 'top-left',
                          },
                        });
                      }}
                    >
                      <SelectTrigger className="w-full h-8 text-xs">
                        <SelectValue />
                      </SelectTrigger>
                      <SelectContent>
                        <SelectItem value="bottom-right">Kanan Bawah</SelectItem>
                        <SelectItem value="bottom-left">Kiri Bawah</SelectItem>
                        <SelectItem value="top-right">Kanan Atas</SelectItem>
                        <SelectItem value="top-left">Kiri Atas</SelectItem>
                      </SelectContent>
                    </Select>
                    <Select
                      value={String(config.settings.qr_scale ?? 100)}
                      onValueChange={async (val) => {
                        if (!config) return;
                        await persistConfig({
                          ...config,
                          settings: { ...config.settings, qr_scale: Number(val) },
                        });
                      }}
                    >
                      <SelectTrigger className="w-full h-8 text-xs">
                        <SelectValue />
                      </SelectTrigger>
                      <SelectContent>
                        <SelectItem value="75">75%</SelectItem>
                        <SelectItem value="100">100%</SelectItem>
                        <SelectItem value="125">125%</SelectItem>
                        <SelectItem value="150">150%</SelectItem>
                        <SelectItem value="200">200%</SelectItem>
                      </SelectContent>
                    </Select>
                  </div>
                )}
                {config?.settings.remote_enabled && (
                  <div className="flex items-center justify-between gap-2">
                    <div className="flex items-center gap-1">
                      <Label htmlFor="remote-compact" className="text-xs font-normal cursor-pointer">
                        Compact Web Remote
                      </Label>
                      <InfoTip text="Tampilkan Web Remote dalam mode ringkas (hanya kontrol dasar & playlist)." />
                    </div>
                    <Switch
                      id="remote-compact"
                      checked={config?.settings.remote_compact ?? false}
                      onCheckedChange={async (enabled) => {
                        if (!config) return;
                        await persistConfig({
                          ...config,
                          settings: { ...config.settings, remote_compact: enabled },
                        });
                      }}
                    />
                  </div>
                )}
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-1">
                    <Label htmlFor="pin-lock" className="text-xs font-normal cursor-pointer">
                      {t('settings.pinLock')}
                    </Label>
                    <InfoTip text="Kunci tab Settings dengan PIN 4 digit agar tidak diubah sembarang orang." />
                  </div>
                  <Switch
                    id="pin-lock"
                    checked={config?.settings.pin_lock_enabled ?? false}
                    onCheckedChange={async (enabled) => {
                      if (!config) return;
                      await persistConfig({
                        ...config,
                        settings: { ...config.settings, pin_lock_enabled: enabled },
                      });
                    }}
                  />
                </div>
                {config?.settings.pin_lock_enabled && (
                  <div className="flex items-center gap-2 pl-2">
                    <Input
                      type="password"
                      inputMode="numeric"
                      maxLength={4}
                      placeholder={t('settings.pinPlaceholder')}
                      className="h-7 text-xs font-mono w-32"
                      value={config.settings.pin_code ?? ''}
                      onChange={async (e) => {
                        const val = e.target.value.replace(/\D/g, '').slice(0, 4);
                        await persistConfig({
                          ...config,
                          settings: { ...config.settings, pin_code: val },
                        });
                      }}
                    />
                  </div>
                )}
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-1">
                    <Label htmlFor="dev-mode" className="text-xs font-normal cursor-pointer">
                      Developer Mode (Custom CSS &amp; JS)
                    </Label>
                    <InfoTip text="Munculkan field Custom CSS & Userscript JS di form Add/Edit URL." />
                  </div>
                  <Switch
                    id="dev-mode"
                    checked={config?.settings.developer_mode ?? false}
                    onCheckedChange={async (enabled) => {
                      if (!config) return;
                      await persistConfig({
                        ...config,
                        settings: { ...config.settings, developer_mode: enabled },
                      });
                    }}
                  />
                </div>
                  </div>
                )}
              </div>

              <div className="flex items-center gap-2 pt-2 border-t">
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  className="flex-1 gap-1.5 text-xs"
                  onClick={handleExportConfig}
                >
                  <Download className="h-3.5 w-3.5" />
                  {t('settings.export')}
                </Button>
                <label className="flex-1">
                  <input
                    type="file"
                    accept=".json,application/json"
                    onChange={handleImportConfig}
                    className="hidden"
                  />
                  <span className="inline-flex h-8 w-full items-center justify-center gap-1.5 rounded-md border border-input bg-background px-3 text-xs font-medium hover:bg-accent hover:text-accent-foreground cursor-pointer">
                    <Upload className="h-3.5 w-3.5" />
                    {t('settings.import')}
                  </span>
                </label>
              </div>

              <div className="flex flex-col gap-1.5">
                <Label>{t('settings.displayLayout')}</Label>
                <Select
                  value={activeScreen?.display_layout ?? 'single'}
                  onValueChange={async (v) => {
                    await updateActiveScreen((s) => ({
                      ...s,
                      display_layout: v as DisplayLayout,
                    }));
                  }}
                >
                  <SelectTrigger className="w-full">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="single">{t('settings.layoutSingle')}</SelectItem>
                    <SelectItem value="split2">{t('settings.layoutSplit2')}</SelectItem>
                    <SelectItem value="grid4">{t('settings.layoutGrid4')}</SelectItem>
                  </SelectContent>
                </Select>
                {(activeScreen?.display_layout === 'split2' ||
                  activeScreen?.display_layout === 'grid4') && (
                  <p className="text-[11px] text-amber-600 dark:text-amber-400">
                    Uses more RAM &amp; CPU (renders multiple pages simultaneously).
                  </p>
                )}
              </div>

              <div className="flex flex-col gap-1.5">
                <Label>{t('settings.theme')}</Label>
                <Select
                  value={config?.settings.theme ?? 'dark'}
                  onValueChange={(v) => handleThemeChange(v as Theme)}
                >
                  <SelectTrigger className="w-full">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="dark">{t('settings.themeDark')}</SelectItem>
                    <SelectItem value="light">{t('settings.themeLight')}</SelectItem>
                  </SelectContent>
                </Select>
              </div>

              <div className="flex flex-col gap-1.5">
                <Label>{t('settings.language')}</Label>
                <Select
                  value={config?.settings.language ?? 'id'}
                  onValueChange={(v) => handleLanguageChange(v as Language)}
                >
                  <SelectTrigger className="w-full">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="id">🇮🇩 Bahasa Indonesia (ID)</SelectItem>
                    <SelectItem value="en">🇺🇸 English (EN)</SelectItem>
                    <SelectItem value="zh">🇨🇳 中文 (ZH)</SelectItem>
                    <SelectItem value="es">🇪🇸 Español (ES)</SelectItem>
                    <SelectItem value="ja">🇯🇵 日本語 (JA)</SelectItem>
                    <SelectItem value="fr">🇫🇷 Français (FR)</SelectItem>
                  </SelectContent>
                </Select>
              </div>
            </CardContent>
          </Card>
          </div>

          {/* About Section inside Settings */}
          <div className="grid grid-cols-1 md:grid-cols-12 gap-2.5 shrink-0">
          {/* Left: App & Developer */}
          <Card className="md:col-span-5 flex flex-col justify-between py-4">
            <CardHeader className="pb-2">
              <div className="flex items-center gap-2.5">
                <Logo className="h-9 w-9" />
                <div>
                  <CardTitle className="text-base">dashcycle</CardTitle>
                  <p className="text-xs text-muted-foreground">
                    {t('settings.aboutSubtitle')}
                  </p>
                </div>
              </div>
            </CardHeader>
            <CardContent className="flex flex-col gap-3 text-xs text-muted-foreground">
              <p>
                {t('settings.aboutDesc')}
              </p>
              <div className="flex flex-wrap gap-1.5">
                <Badge variant="secondary">v0.6.5</Badge>
                <Badge variant="secondary">MIT License</Badge>
                <Badge variant="secondary">Rust + Tauri v2</Badge>
                <Badge variant="secondary">WebView2</Badge>
              </div>
              {isTauri() && (
              <div className="flex flex-wrap items-center gap-2 pt-1">
                {updateStatus === 'available' && updateVersion ? (
                  <Button
                    size="sm"
                    onClick={async () => {
                      try {
                        setUpdateError(null);
                        setUpdateStatus('downloading');
                        const update = await check();
                        if (update) {
                          await update.downloadAndInstall();
                          await relaunch();
                        }
                      } catch (err) {
                        setUpdateError(String(err));
                        setUpdateStatus('error');
                      }
                    }}
                  >
                    <Download className="h-3.5 w-3.5 mr-1.5" />
                    Update to v{updateVersion}
                  </Button>
                ) : (
                  <Button
                    size="sm"
                    variant="outline"
                    disabled={updateStatus === 'checking' || updateStatus === 'downloading'}
                    onClick={async () => {
                      try {
                        setUpdateError(null);
                        setUpdateStatus('checking');
                        const update = await check();
                        if (update) {
                          setUpdateVersion(update.version);
                          setUpdateStatus('available');
                        } else {
                          setUpdateStatus('up-to-date');
                        }
                      } catch (err) {
                        const msg = String(err).toLowerCase();
                        if (msg.includes('404') || msg.includes('not found') || msg.includes('release json')) {
                          setUpdateStatus('up-to-date');
                        } else {
                          setUpdateError(String(err));
                          setUpdateStatus('error');
                        }
                      }
                    }}
                  >
                    <RotateCw className={`h-3.5 w-3.5 mr-1.5 ${updateStatus === 'checking' ? 'animate-spin' : ''}`} />
                    {updateStatus === 'checking'
                      ? 'Checking...'
                      : updateStatus === 'downloading'
                        ? 'Installing...'
                        : 'Check for Updates'}
                  </Button>
                )}
                {updateStatus === 'up-to-date' && (
                  <span className="text-[11px] text-emerald-500">Up to date</span>
                )}
                {updateStatus === 'error' && (
                  <span className="text-[11px] text-destructive break-all">
                    Update failed{updateError ? `: ${updateError}` : ''}
                  </span>
                )}
              </div>
              )}
              <div className="flex flex-col gap-1 pt-2 border-t">
                <span className="text-[11px] font-semibold uppercase tracking-wider text-foreground">
                  {t('settings.aboutDeveloper')}
                </span>
                <a
                  href="https://github.com/madnaen"
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center gap-1.5 text-sm font-medium text-primary hover:underline"
                >
                  github.com/madnaen
                  <ExternalLink className="h-3.5 w-3.5" />
                </a>
              </div>
            </CardContent>
          </Card>

          {/* Right: Theme Illustration + KarawangSans Font Preview */}
          <div className="md:col-span-7 flex flex-col gap-2.5 min-h-0">
            <Card className="flex-1 flex flex-col justify-between py-3 overflow-hidden relative">
              <CardHeader className="pb-1.5 relative z-10 flex flex-row items-start justify-between space-y-0">
                <div>
                  <CardTitle className="text-sm">KarawangDev Theme</CardTitle>
                  <p className="text-[11px] text-muted-foreground">
                    Sanggabuana (Dark) &amp; Pakisjaya (Light)
                  </p>
                </div>
                <a
                  href="https://github.com/karawangdev/karawang-theme"
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center gap-1 text-xs font-medium text-primary hover:underline"
                >
                  karawang-theme
                  <ExternalLink className="h-3 w-3" />
                </a>
              </CardHeader>
              <CardContent className="relative z-10 flex items-end justify-between gap-3 pt-1">
                <div className="flex items-center gap-1.5">
                  <span className="h-4 w-4 rounded-full bg-[#090d0b] border border-border" title="Sanggabuana Bg" />
                  <span className="h-4 w-4 rounded-full bg-[#10b981]" title="Emerald" />
                  <span className="h-4 w-4 rounded-full bg-[#f59e0b]" title="Sanggabuana Amber" />
                  <span className="h-4 w-4 rounded-full bg-[#059669]" title="Pakisjaya Emerald" />
                </div>
                {/* Sanggabuana Mountain & Pakisjaya Wave Illustration */}
                <svg
                  viewBox="0 0 180 48"
                  className="h-11 w-44 shrink-0"
                  fill="none"
                  aria-hidden="true"
                >
                  <path
                    d="M10 40 L48 12 L74 30 L102 8 L138 40 Z"
                    className="fill-primary/20 stroke-primary"
                    strokeWidth="1.5"
                    strokeLinejoin="round"
                  />
                  <path
                    d="M5 42 Q35 36 65 42 T125 42 T175 42"
                    className="stroke-amber-500/80"
                    strokeWidth="1.5"
                    strokeLinecap="round"
                  />
                </svg>
              </CardContent>
            </Card>

            <Card className="flex-1 flex flex-col justify-between py-3">
              <CardHeader className="pb-1 flex flex-row items-start justify-between space-y-0">
                <div>
                  <CardTitle className="text-sm">KarawangSans Font</CardTitle>
                  <p className="text-[11px] text-muted-foreground">
                    @karawangdev/karawang-sans
                  </p>
                </div>
                <a
                  href="https://github.com/karawangdev/karawang-font"
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center gap-1 text-xs font-medium text-primary hover:underline"
                >
                  karawang-font
                  <ExternalLink className="h-3 w-3" />
                </a>
              </CardHeader>
              <CardContent className="flex items-baseline justify-between gap-3 pt-1">
                <span className="text-2xl font-bold tracking-tight">
                  Aa Bb Cc 0123
                </span>
                <div className="flex items-center gap-2 text-xs text-muted-foreground">
                  <span className="font-normal">Regular</span>
                  <span className="font-medium">Medium</span>
                  <span className="font-bold text-foreground">Bold</span>
                </div>
              </CardContent>
            </Card>
          </div>
          </div>
        </div>
      )}

      {/* Add / Edit URL Dialog */}
      <Dialog open={urlModalOpen} onOpenChange={setUrlModalOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>
              {editingItem ? t('playlist.edit') : t('playlist.addUrl')}
            </DialogTitle>
          </DialogHeader>
          <form onSubmit={handleSaveItem} className="flex flex-col gap-3">
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="title">{t('playlist.titleOptional')}</Label>
              <Input
                id="title"
                value={formTitle}
                onChange={(e) => setFormTitle(e.target.value)}
                placeholder={t('playlist.titlePlaceholder')}
              />
            </div>
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="url">{t('playlist.url')}</Label>
              <Input
                id="url"
                className="font-mono text-xs"
                value={formUrl}
                onChange={(e) => setFormUrl(e.target.value)}
                placeholder="app.powerbi.com/... (https:// auto)"
                autoFocus
                required
              />
            </div>
            <div className="grid grid-cols-2 gap-3">
              <div className="flex flex-col gap-1.5">
                <Label htmlFor="duration">{t('playlist.duration')}</Label>
                <Input
                  id="duration"
                  type="number"
                  min={1}
                  value={formMinutes}
                  onChange={(e) => setFormMinutes(e.target.value)}
                  required
                />
              </div>
              <div className="flex flex-col gap-1.5">
                <Label htmlFor="zoom">{t('playlist.zoom')}</Label>
                <Input
                  id="zoom"
                  type="number"
                  min={50}
                  max={200}
                  step={10}
                  value={formZoom}
                  onChange={(e) => setFormZoom(e.target.value)}
                />
              </div>
            </div>
            <div className="flex flex-col gap-1.5 pt-1 border-t">
              <Label className="text-xs text-muted-foreground">
                Auto-Login (optional)
              </Label>
              <div className="grid grid-cols-2 gap-2">
                <Input
                  value={formLoginUser}
                  onChange={(e) => setFormLoginUser(e.target.value)}
                  placeholder="Username / Email"
                  className="h-8 text-xs"
                />
                <div className="relative">
                  <Input
                    type={showLoginPass ? 'text' : 'password'}
                    value={formLoginPass}
                    onChange={(e) => setFormLoginPass(e.target.value)}
                    placeholder="Password"
                    className="h-8 text-xs pr-8"
                  />
                  <button
                    type="button"
                    onClick={() => setShowLoginPass((v) => !v)}
                    className="absolute right-2 top-1/2 -translate-y-1/2 text-muted-foreground hover:text-foreground"
                    aria-label={showLoginPass ? 'Hide password' : 'Show password'}
                  >
                    {showLoginPass ? (
                      <EyeOff className="h-3.5 w-3.5" />
                    ) : (
                      <Eye className="h-3.5 w-3.5" />
                    )}
                  </button>
                </div>
              </div>
              <p className="text-[10px] text-muted-foreground leading-snug">
                Hanya untuk form login standar tanpa CAPTCHA, 2FA, atau SSO. Jika ada CAPTCHA/SSO, gunakan tombol Login di daftar playlist.
              </p>
            </div>
            <div className="flex items-center justify-between gap-2 pt-1">
              <Label htmlFor="auto-refresh" className="text-xs font-normal text-muted-foreground cursor-pointer">
                {t('playlist.autoRefresh')}
              </Label>
              <Switch
                id="auto-refresh"
                checked={formAutoRefresh}
                onCheckedChange={setFormAutoRefresh}
              />
            </div>
            {config?.settings.developer_mode && (
              <>
                <div className="flex flex-col gap-1.5">
                  <Label htmlFor="custom-css" className="text-xs text-muted-foreground">
                    Custom CSS (optional)
                  </Label>
                  <textarea
                    id="custom-css"
                    rows={2}
                    value={formCustomCss}
                    onChange={(e) => setFormCustomCss(e.target.value)}
                    placeholder=".sidebar, header { display: none !important; }"
                    className="w-full rounded-md border border-input bg-transparent px-3 py-1.5 font-mono text-xs shadow-xs placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring"
                  />
                </div>
                <div className="flex flex-col gap-1.5">
                  <Label htmlFor="custom-js" className="text-xs text-muted-foreground">
                    Custom JS / Userscript (optional)
                  </Label>
                  <textarea
                    id="custom-js"
                    rows={2}
                    value={formCustomJs}
                    onChange={(e) => setFormCustomJs(e.target.value)}
                    placeholder="document.querySelector('.banner')?.remove();"
                    className="w-full rounded-md border border-input bg-transparent px-3 py-1.5 font-mono text-xs shadow-xs placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring"
                  />
                </div>
              </>
            )}
            <DialogFooter>
              <Button type="button" variant="outline" onClick={() => setUrlModalOpen(false)}>
                Cancel
              </Button>
              <Button type="submit">Save</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>

      {/* Rename Screen / Playlist Dialog */}
      <Dialog open={renameOpen} onOpenChange={setRenameOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Rename Screen</DialogTitle>
          </DialogHeader>
          <form
            onSubmit={(e) => {
              e.preventDefault();
              handleRenameScreen();
            }}
            className="space-y-4"
          >
            <div className="space-y-2">
              <Label htmlFor="screen-name">Screen / Playlist Name</Label>
              <Input
                id="screen-name"
                value={renameValue}
                onChange={(e) => setRenameValue(e.target.value)}
                placeholder="e.g. Lobby TV, Monitoring 1"
                autoFocus
              />
            </div>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={() => setRenameOpen(false)}>
                Cancel
              </Button>
              <Button type="submit">Save</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>

      {/* PIN Unlock Dialog */}
      <Dialog open={pinPromptOpen} onOpenChange={setPinPromptOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle className="flex items-center gap-2">
              <Lock className="h-4 w-4" />
              {t('settings.enterPin')}
            </DialogTitle>
          </DialogHeader>
          <form
            onSubmit={(e) => {
              e.preventDefault();
              if (pinInput === (config?.settings.pin_code ?? '')) {
                setSettingsUnlocked(true);
                setPinPromptOpen(false);
                setView('manage');
              } else {
                setPinError(true);
              }
            }}
            className="space-y-3"
          >
            <Input
              type="password"
              inputMode="numeric"
              maxLength={4}
              value={pinInput}
              onChange={(e) => {
                setPinError(false);
                setPinInput(e.target.value.replace(/\D/g, '').slice(0, 4));
              }}
              placeholder={t('settings.pinPlaceholder')}
              className="font-mono text-center tracking-widest"
              autoFocus
            />
            {pinError && (
              <p className="text-xs text-destructive">{t('settings.incorrectPin')}</p>
            )}
            <DialogFooter>
              <Button type="button" variant="outline" onClick={() => setPinPromptOpen(false)}>
                {t('app.cancel')}
              </Button>
              <Button type="submit">{t('settings.unlock')}</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>

      {/* Quit Confirmation Dialog (Cmd/Ctrl+Q) */}
      <Dialog open={quitConfirmOpen} onOpenChange={setQuitConfirmOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Quit dashcycle?</DialogTitle>
          </DialogHeader>
          <p className="text-xs text-muted-foreground">
            Closing dashcycle will also stop the TV display rotation.
          </p>
          <DialogFooter>
            <Button variant="outline" onClick={() => setQuitConfirmOpen(false)}>
              Cancel
            </Button>
            <Button variant="destructive" onClick={() => invoke('quit_app')}>
              Quit
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
