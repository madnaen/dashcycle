import { DurableObject } from "cloudflare:workers";

export interface Env {
  ROOM: DurableObjectNamespace<DeviceRoom>;
}

interface QueuedCommand {
  id: string;
  cmd: string;
  screen_id?: string;
  args?: Record<string, unknown>;
  ts: number;
}

interface RoomState {
  state: unknown;
  lastHostSeen: number;
  lastClientSeen: number;
  commands: QueuedCommand[];
}

export class DeviceRoom extends DurableObject<Env> {
  private mem: RoomState | null = null;

  private async load(): Promise<RoomState> {
    if (this.mem) return this.mem;
    const saved = await this.ctx.storage.get<RoomState>("room");
    this.mem = saved ?? {
      state: null,
      lastHostSeen: 0,
      lastClientSeen: 0,
      commands: [],
    };
    return this.mem;
  }

  private async save(r: RoomState): Promise<void> {
    this.mem = r;
    await this.ctx.storage.put("room", r);
  }

  async hostSync(payload: unknown): Promise<{ commands: QueuedCommand[]; active: boolean }> {
    const r = await this.load();
    const now = Date.now();
    r.state = payload;
    r.lastHostSeen = now;
    const cmds = r.commands.filter((c) => now - c.ts < 60_000);
    r.commands = [];
    const active = now - r.lastClientSeen < 30_000;
    await this.save(r);
    return { commands: cmds, active };
  }

  async clientState(): Promise<{ online: boolean; lastSeen: number; state: unknown }> {
    const r = await this.load();
    const now = Date.now();
    r.lastClientSeen = now;
    await this.save(r);
    return {
      online: now - r.lastHostSeen < 15_000,
      lastSeen: r.lastHostSeen,
      state: r.state,
    };
  }

  async clientCommand(cmd: Omit<QueuedCommand, "id" | "ts">): Promise<{ ok: boolean; id: string }> {
    const r = await this.load();
    const now = Date.now();
    const entry: QueuedCommand = {
      id: crypto.randomUUID(),
      cmd: cmd.cmd,
      screen_id: cmd.screen_id,
      args: cmd.args,
      ts: now,
    };
    r.lastClientSeen = now;
    r.commands = [...r.commands.slice(-20), entry];
    await this.save(r);
    return { ok: true, id: entry.id };
  }
}

const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
  "Access-Control-Allow-Headers": "Content-Type",
};

function jsonResp(data: unknown, status = 200): Response {
  return new Response(JSON.stringify(data), {
    status,
    headers: { "Content-Type": "application/json", ...CORS },
  });
}

function validId(id: string): boolean {
  return /^[a-zA-Z0-9_-]{4,64}$/.test(id);
}

const REMOTE_HTML = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no" />
<title>dashcycle Remote</title>
<style>
  :root { color-scheme: dark; }
  * { box-sizing: border-box; -webkit-tap-highlight-color: transparent; }
  body { margin: 0; font-family: system-ui, -apple-system, sans-serif; background: #090d0b; color: #e6f4ec; padding: 14px; max-width: 520px; margin-inline: auto; }
  .header { display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-bottom: 12px; }
  .brand { display: flex; align-items: center; gap: 8px; font-weight: 700; font-size: 16px; }
  .dot { width: 9px; height: 9px; border-radius: 50%; background: #ef4444; }
  .dot.on { background: #10b981; box-shadow: 0 0 8px #10b981; }
  .badge { font-size: 11px; padding: 3px 8px; border-radius: 999px; background: #111916; border: 1px solid #1f3329; color: #9ec5b0; }
  .card { background: #0f1613; border: 1px solid #1f3329; border-radius: 12px; padding: 12px; margin-bottom: 10px; }
  .tabs { display: flex; gap: 6px; overflow-x: auto; margin-bottom: 10px; }
  .tab { border: 1px solid #1f3329; background: #111916; color: #9ec5b0; padding: 7px 12px; border-radius: 8px; font-size: 13px; white-space: nowrap; cursor: pointer; }
  .tab.active { background: #10b981; color: #052e1e; border-color: #10b981; font-weight: 600; }
  .controls { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
  button.btn { border: 1px solid #243b30; background: #14201b; color: #e6f4ec; border-radius: 10px; padding: 12px 8px; font-size: 13px; font-weight: 600; cursor: pointer; }
  button.btn:active { transform: scale(0.97); }
  button.btn.primary { background: #10b981; color: #052e1e; border-color: #10b981; }
  button.btn.danger { background: #3b1414; border-color: #7f1d1d; color: #fca5a5; }
  .list { display: flex; flex-direction: column; gap: 6px; }
  .item { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 10px 12px; border-radius: 9px; background: #111916; border: 1px solid #1d2e26; cursor: pointer; text-align: left; color: inherit; }
  .item.current { border-color: #10b981; background: #0d241b; }
  .item-title { font-size: 14px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .item-url { font-size: 11px; color: #7fa08f; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 240px; }
  .meta { font-size: 11px; color: #8cb5a0; display: flex; gap: 10px; flex-wrap: wrap; margin-top: 6px; }
  .row { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
  .pin-box { display: flex; gap: 8px; margin-top: 8px; }
  input { flex: 1; background: #090d0b; border: 1px solid #243b30; border-radius: 8px; padding: 10px; color: #e6f4ec; font-size: 15px; }
  .muted { color: #7fa08f; font-size: 12px; text-align: center; padding: 12px 0; }
</style>
</head>
<body>
  <div class="header">
    <div class="brand"><span id="dot" class="dot"></span><span>dashcycle</span><span id="status" class="badge">Connecting...</span></div>
    <span id="stats" class="badge">--</span>
  </div>
  <div id="pin-card" class="card" style="display:none">
    <div style="font-size:13px;font-weight:600">PIN Required</div>
    <div class="pin-box">
      <input id="pin-input" type="password" inputmode="numeric" placeholder="Enter PIN" />
      <button class="btn primary" onclick="unlock()">Unlock</button>
    </div>
  </div>
  <div id="app" style="display:none">
    <div id="tabs" class="tabs"></div>
    <div class="card">
      <div class="controls">
        <button class="btn" onclick="send('prev_item')">Prev</button>
        <button id="play-btn" class="btn primary" onclick="togglePlay()">Play</button>
        <button class="btn" onclick="send('next_item')">Next</button>
        <button class="btn" onclick="send('force_refresh')">Reload</button>
      </div>
      <div id="now-meta" class="meta"></div>
    </div>
    <div class="card">
      <div style="font-size:12px;color:#8cb5a0;margin-bottom:8px;font-weight:600">PLAYLIST</div>
      <div id="playlist" class="list"></div>
    </div>
    <div class="card">
      <div style="font-size:12px;color:#8cb5a0;margin-bottom:8px;font-weight:600">SYSTEM POWER</div>
      <div class="row">
        <button class="btn" onclick="confirmPower('sleep')">Sleep</button>
        <button class="btn" onclick="confirmPower('restart')">Restart</button>
        <button class="btn danger" onclick="confirmPower('shutdown')">Shutdown</button>
      </div>
    </div>
  </div>
  <div id="msg" class="muted"></div>
<script>
const params = new URLSearchParams(location.search);
const deviceId = params.get('id') || '';
let activeScreenId = 'screen-1';
let latest = null;
let unlockedPin = sessionStorage.getItem('dc_pin_' + deviceId) || '';

if (!deviceId) {
  document.getElementById('msg').textContent = 'Missing device id. Scan the QR code from your TV.';
  document.getElementById('status').textContent = 'No ID';
} else {
  poll();
  setInterval(poll, 1800);
}

async function poll() {
  try {
    const res = await fetch('/api/client/' + encodeURIComponent(deviceId) + '/state');
    const data = await res.json();
    const dot = document.getElementById('dot');
    const status = document.getElementById('status');
    dot.classList.toggle('on', !!data.online);
    status.textContent = data.online ? 'ONLINE' : 'OFFLINE';
    if (!data.state) {
      document.getElementById('msg').textContent = 'Waiting for dashcycle host...';
      return;
    }
    document.getElementById('msg').textContent = '';
    latest = data.state;
    const settings = latest.settings || {};
    if (settings.pin_lock_enabled && settings.pin_code && unlockedPin !== settings.pin_code) {
      document.getElementById('pin-card').style.display = 'block';
      document.getElementById('app').style.display = 'none';
      return;
    }
    document.getElementById('pin-card').style.display = 'none';
    document.getElementById('app').style.display = 'block';
    render();
  } catch (e) {
    document.getElementById('status').textContent = 'RETRYING';
  }
}

function unlock() {
  unlockedPin = document.getElementById('pin-input').value.trim();
  sessionStorage.setItem('dc_pin_' + deviceId, unlockedPin);
  render();
  poll();
}

function render() {
  if (!latest) return;
  const hs = latest.host_stats;
  if (hs) {
    const cpu = Math.round(hs.cpu_percent || 0);
    const ram = Math.round(hs.ram_percent || 0);
    document.getElementById('stats').textContent = 'CPU ' + cpu + '% · RAM ' + ram + '%';
  }
  const screens = latest.screens || [];
  if (screens.length && !screens.find(s => s.id === activeScreenId)) {
    activeScreenId = screens[0].id;
  }
  document.getElementById('tabs').innerHTML = screens.map(s =>
    '<button class="tab ' + (s.id === activeScreenId ? 'active' : '') + '" onclick="selectScreen(\'' + s.id + '\')">' + esc(s.name || s.id) + '</button>'
  ).join('');

  const snaps = latest.snapshots || {};
  const snap = snaps[activeScreenId] || { status: 'paused', remaining_seconds: 0, current_item_id: null };
  const playBtn = document.getElementById('play-btn');
  playBtn.textContent = snap.status === 'playing' ? 'Pause' : 'Play';
  document.getElementById('now-meta').textContent =
    (snap.status === 'playing' ? 'Playing · ' + (snap.remaining_seconds || 0) + 's left' : 'Paused');

  const screen = screens.find(s => s.id === activeScreenId);
  const items = (screen && screen.playlist) ? screen.playlist : [];
  document.getElementById('playlist').innerHTML = items.map(it =>
    '<button class="item ' + (snap.current_item_id === it.id ? 'current' : '') + '" onclick="jump(\'' + it.id + '\')">' +
      '<div style="min-width:0"><div class="item-title">' + esc(it.title || it.url) + '</div>' +
      '<div class="item-url">' + esc(it.url) + '</div></div>' +
      '<span class="badge">' + (it.duration_seconds || 60) + 's</span>' +
    '</button>'
  ).join('') || '<div class="muted">No items in playlist</div>';
}

function selectScreen(id) { activeScreenId = id; render(); }

function togglePlay() {
  const snaps = (latest && latest.snapshots) || {};
  const snap = snaps[activeScreenId];
  send(snap && snap.status === 'playing' ? 'pause_rotation' : 'play_rotation');
}

function jump(itemId) { send('jump_to_item', { itemId }); }

function confirmPower(action) {
  if (confirm('Run system power action: ' + action.toUpperCase() + '?')) {
    send('system_power_action', { action });
  }
}

async function send(cmd, args = {}) {
  try {
    await fetch('/api/client/' + encodeURIComponent(deviceId) + '/cmd', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ cmd, screen_id: activeScreenId, args }),
    });
    setTimeout(poll, 350);
  } catch (e) {}
}

function esc(s) {
  return String(s || '').replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
}
</script>
</body>
</html>`;

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);
    if (request.method === "OPTIONS") {
      return new Response(null, { status: 204, headers: CORS });
    }

    if (request.method === "GET" && (url.pathname === "/" || url.pathname === "/index.html")) {
      return new Response(REMOTE_HTML, {
        headers: { "Content-Type": "text/html; charset=utf-8" },
      });
    }

    const hostMatch = url.pathname.match(/^\/api\/host\/([^/]+)\/sync$/);
    if (request.method === "POST" && hostMatch) {
      const id = decodeURIComponent(hostMatch[1]);
      if (!validId(id)) return jsonResp({ error: "invalid id" }, 400);
      const body = await request.json().catch(() => null);
      const stub = env.ROOM.getByName(id);
      const res = await stub.hostSync(body);
      return jsonResp(res);
    }

    const stateMatch = url.pathname.match(/^\/api\/client\/([^/]+)\/state$/);
    if (request.method === "GET" && stateMatch) {
      const id = decodeURIComponent(stateMatch[1]);
      if (!validId(id)) return jsonResp({ error: "invalid id" }, 400);
      const stub = env.ROOM.getByName(id);
      const res = await stub.clientState();
      return jsonResp(res);
    }

    const cmdMatch = url.pathname.match(/^\/api\/client\/([^/]+)\/cmd$/);
    if (request.method === "POST" && cmdMatch) {
      const id = decodeURIComponent(cmdMatch[1]);
      if (!validId(id)) return jsonResp({ error: "invalid id" }, 400);
      const body = (await request.json().catch(() => null)) as {
        cmd?: string;
        screen_id?: string;
        args?: Record<string, unknown>;
      } | null;
      if (!body || !body.cmd) return jsonResp({ error: "missing cmd" }, 400);
      const stub = env.ROOM.getByName(id);
      const res = await stub.clientCommand({
        cmd: body.cmd,
        screen_id: body.screen_id,
        args: body.args,
      });
      return jsonResp(res);
    }

    return new Response("Not Found", { status: 404 });
  },
};
