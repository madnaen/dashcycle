import { invoke as tauriInvoke } from '@tauri-apps/api/core';
import { listen as tauriListen, type UnlistenFn } from '@tauri-apps/api/event';

export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauri()) {
    return tauriInvoke<T>(cmd, args);
  }
  const res = await fetch('/api/rpc', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ cmd, args: args ?? {} }),
  });
  if (!res.ok) {
    throw new Error(await res.text());
  }
  const text = await res.text();
  return (text ? JSON.parse(text) : null) as T;
}

export async function listen<T>(
  event: string,
  handler: (e: { payload: T }) => void
): Promise<UnlistenFn> {
  if (isTauri()) {
    return tauriListen<T>(event, handler);
  }
  if (event === 'rotation-tick') {
    const id = window.setInterval(async () => {
      try {
        const res = await fetch('/api/snapshots');
        if (res.ok) {
          const data = (await res.json()) as T;
          handler({ payload: data });
        }
      } catch {
        // ignore transient network errors
      }
    }, 1000);
    return () => window.clearInterval(id);
  }
  return () => {};
}
