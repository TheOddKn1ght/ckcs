import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { activity, presets, resolveTheme, type Settings, type Snapshot } from './model';
import './style.css';

const native = isTauri();
const app = document.querySelector<HTMLDivElement>('#app')!;
const keyRows = [
  ['esc', '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '⌫'],
  ['tab', 'Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P', '↵'],
  ['shift', 'A', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L', '↑'],
  ['ctrl', '⌘', 'alt', 'space', 'alt', '←', '↓', '→'],
];
const waves = presets.map((_, p) => Array.from({ length: 32 }, (_, i) => {
  const value = 5 + Math.abs(Math.sin(i * (p + 2) * 1.37) * Math.cos(i * 0.24)) * (p === 2 ? 19 : 33);
  return `<i style="height:${value}px"></i>`;
}).join(''));
app.innerHTML = `
  <main>
    <header><a class="wordmark" href="#" aria-label="CKCS home"><img id="brand-icon" src="/icons/light.png" alt="">ckcs</a><span class="edition">SETTINGS</span></header>
    <section class="hero" aria-labelledby="title">
      <div class="hero-copy"><h1 id="title">Keyboard<br>sounds</h1><p>Choose a preset and adjust the volume.</p></div>
      <div class="keyboard-scene" aria-hidden="true"><div class="sound-ring ring-one"></div><div class="sound-ring ring-two"></div><div class="keyboard">${keyRows.map(row => `<div class="key-row">${row.map(key => `<span class="key ${key === 'space' ? 'space' : ''} ${['esc', '↵'].includes(key) ? 'accent' : ''}">${key === 'space' ? '―' : key}</span>`).join('')}</div>`).join('')}</div></div>
    </section>
    <section class="power-strip" aria-label="Sound controls">
      <div><span id="activity" class="activity muted"><i></i><span>Connecting…</span></span></div>
      <label class="toggle-label"><span id="enabled-label">Sounds on</span><input id="enabled" type="checkbox" role="switch" checked aria-label="Enable keyboard sounds"><span class="switch" aria-hidden="true"></span></label>
    </section>
    <section class="sound-section" aria-labelledby="sound-heading">
      <div class="section-heading"><h2 id="sound-heading">Sound preset</h2><span>01 — ${String(presets.length).padStart(2, '0')}</span></div>
      <div class="presets" role="group" aria-label="Keyboard sound preset">${presets.map((preset, i) => `<button class="preset ${i === 0 ? 'selected' : ''}" data-preset="${preset.id}" aria-pressed="${i === 0}"><span class="preset-top"><span class="preset-number">${String(i + 1).padStart(2, '0')}</span><span class="selection" aria-hidden="true">↗</span></span><span class="wave" aria-hidden="true">${waves[i]}</span><strong>${preset.name}</strong><span class="preset-description">${preset.description}</span><span class="switch-name">${preset.switchName}</span></button>`).join('')}</div>
      <div class="sound-bottom"><p id="sound-caption">Separate press and release recordings.</p><button id="preview" class="preview"><span aria-hidden="true">▶</span> Preview</button></div>
    </section>
    <section class="preferences" aria-label="Preferences">
      <div class="theme-row"><label id="theme-heading">Appearance</label><div class="theme-options" role="group" aria-labelledby="theme-heading"><button data-theme="system"><span aria-hidden="true">◐</span> System</button><button data-theme="light"><span aria-hidden="true">☀</span> Light</button><button data-theme="dark"><span aria-hidden="true">☾</span> Dark</button></div></div>
      <div class="volume-row"><label for="volume">Volume</label><div class="volume-control"><span aria-hidden="true">−</span><input id="volume" type="range" min="0" max="100" value="40"><span aria-hidden="true">+</span></div><output id="volume-value" for="volume">40%</output></div>
      <div class="login-row"><div><label for="launch">Launch at login</label></div><label class="toggle-label"><input id="launch" type="checkbox" role="switch" aria-label="Launch CKCS at login"><span class="switch small" aria-hidden="true"></span></label></div>
    </section>
    <section id="setup" class="setup" hidden aria-labelledby="setup-heading"><h2 id="setup-heading">Keyboard access</h2><p id="capture-message"></p><div class="setup-actions"><button id="permission" class="text-button" hidden>Request keyboard access ↗</button><button id="retry" class="text-button">Retry connection ↻</button></div><details id="linux-guide" hidden><summary>Linux keyboard access</summary><p>CKCS listens directly to keyboard devices, so it works on X11 and Wayland. Your user needs read access to those devices.</p><p>Ask your administrator to check your distribution’s existing keyboard-device access policy, then retry. Reading raw keyboard input can expose sensitive keystrokes. CKCS does not record them or change device permissions.</p><p>Never run CKCS as root. Device access is a separate security decision for your administrator.</p></details></section>
    <p id="audio-message" class="audio-status"></p><p id="notice" class="notice" role="status" aria-live="polite" hidden></p><p id="error" class="error" role="alert" hidden></p>
    <footer><span class="privacy"><span aria-hidden="true">◈</span> Offline · No typing history</span><button id="credits" class="credits-button">Sound credits ↗</button></footer>
  </main>
  <dialog id="credits-dialog"><div class="dialog-heading"><h2>Sound credits</h2><button id="close-credits" aria-label="Close sound credits">✕</button></div><p>Recordings by Thomas Lai, used under the MIT license.</p><pre id="credits-text"></pre><details><summary>Full recording license</summary><pre id="license-text"></pre></details></dialog>
`;
function element<T extends HTMLElement>(id: string): T { return document.getElementById(id) as T; }
const enabled = element<HTMLInputElement>('enabled');
const volume = element<HTMLInputElement>('volume');
const launch = element<HTMLInputElement>('launch');
const preview = element<HTMLButtonElement>('preview');
const permission = element<HTMLButtonElement>('permission');
const systemTheme = matchMedia('(prefers-color-scheme: dark)');
let previewTheme: Settings['theme'] = 'system';
function applyTheme(theme: Settings['theme']) {
  const resolved = resolveTheme(theme, systemTheme.matches);
  document.documentElement.dataset.theme = resolved;
  element<HTMLImageElement>('brand-icon').src = `/icons/${resolved}.png`;
  for (const button of document.querySelectorAll<HTMLButtonElement>('[data-theme]')) {
    const selected = button.dataset.theme === theme;
    button.setAttribute('aria-pressed', String(selected));
  }
}
systemTheme.addEventListener('change', () => applyTheme(snapshot?.settings.theme ?? previewTheme));
let saving = false;
let snapshot: Snapshot | null = null;
let pollRunning = false;
let draggingVolume = false;
let previewTimer: ReturnType<typeof setTimeout> | undefined;

function error(message: unknown) { const el = element('error'); el.textContent = String(message); el.hidden = false; }
function render(next: Snapshot) {
  const presetChanged = snapshot?.settings.preset !== next.settings.preset;
  snapshot = next;
  applyTheme(next.settings.theme);
  const state = activity(next);
  const activityEl = element('activity');
  activityEl.className = `activity ${state.tone}`;
  activityEl.querySelector('span')!.textContent = state.label;
  enabled.checked = next.settings.enabled;
  element('enabled-label').textContent = next.settings.enabled ? 'Sounds on' : 'Sounds off';
  launch.checked = next.settings.launchAtLogin;
  if (!draggingVolume && document.activeElement !== volume) { volume.value = String(next.settings.volume); updateVolumeLabel(); }
  for (const button of document.querySelectorAll<HTMLButtonElement>('[data-preset]')) {
    const selected = button.dataset.preset === next.settings.preset;
    button.classList.toggle('selected', selected); button.setAttribute('aria-pressed', String(selected));
    if (selected && presetChanged) {
      const list = button.closest<HTMLElement>('.presets')!;
      const row = button.getBoundingClientRect();
      const bounds = list.getBoundingClientRect();
      if (row.top < bounds.top + 3) list.scrollTop += row.top - bounds.top - 3;
      else if (row.bottom > bounds.bottom - 3) list.scrollTop += row.bottom - bounds.bottom + 3;
    }
  }
  element('sound-caption').textContent = 'Separate press and release recordings.';
  element('setup').hidden = next.capture.state === 'ready';
  element('setup-heading').textContent = next.capture.state === 'paused' ? 'Protected input is active' : 'Keyboard access';
  element('capture-message').textContent = next.capture.message;
  permission.hidden = next.platform !== 'macos' || next.capture.state !== 'permission';
  element('linux-guide').hidden = next.platform !== 'linux';
  element('audio-message').textContent = next.audio.message;
  element('audio-message').classList.toggle('needs-attention', next.audio.state !== 'ready');
  const notice = element('notice'); notice.textContent = next.warning ?? ''; notice.hidden = !next.warning;
  setDisabled();
}
function setDisabled() {
  enabled.disabled = launch.disabled = volume.disabled = saving || !native;
  for (const button of document.querySelectorAll<HTMLButtonElement>('[data-preset], [data-theme]')) button.disabled = saving || !native;
  if (!native) for (const button of document.querySelectorAll<HTMLButtonElement>('[data-theme]')) button.disabled = false;
  preview.disabled = saving || !native || snapshot?.audio.state !== 'ready' || !!previewTimer;
}
function updateVolumeLabel() {
  element<HTMLOutputElement>('volume-value').value = `${volume.value}%`;
  volume.style.setProperty('--volume', `${volume.value}%`);
}
async function refresh() {
  if (!native || saving || pollRunning) return;
  pollRunning = true;
  try { render(await invoke<Snapshot>('get_status')); } catch (e) { error(e); } finally { pollRunning = false; }
}
async function save(patch: Partial<Settings>) {
  if (!native || saving) return;
  saving = true; setDisabled(); element('error').hidden = true;
  try {
    const settings = await invoke<Settings>('update_settings', { patch });
    if (snapshot) render({ ...snapshot, settings, warning: null });
  } catch (e) { error(e); }
  finally { saving = false; draggingVolume = false; await refresh(); setDisabled(); }
}
enabled.addEventListener('change', () => void save({ enabled: enabled.checked }));
launch.addEventListener('change', () => void save({ launchAtLogin: launch.checked }));
volume.addEventListener('input', () => { draggingVolume = true; updateVolumeLabel(); });
volume.addEventListener('change', () => void save({ volume: Number(volume.value) }));
volume.addEventListener('blur', () => { draggingVolume = false; if (snapshot) { volume.value = String(snapshot.settings.volume); updateVolumeLabel(); } });
for (const button of document.querySelectorAll<HTMLButtonElement>('[data-preset]')) {
  button.addEventListener('click', () => void save({ preset: button.dataset.preset as Settings['preset'] }));
}
for (const button of document.querySelectorAll<HTMLButtonElement>('[data-theme]')) {
  button.addEventListener('click', () => {
    const theme = button.dataset.theme as Settings['theme'];
    if (native) void save({ theme });
    else { previewTheme = theme; if (snapshot) snapshot.settings.theme = theme; applyTheme(theme); }
  });
}
preview.addEventListener('click', async () => {
  element('error').hidden = true;
  try {
    await invoke('preview');
    app.classList.add('previewing');
    previewTimer = setTimeout(() => { app.classList.remove('previewing'); previewTimer = undefined; setDisabled(); }, 950);
    setDisabled();
  } catch (e) { error(e); }
});
permission.addEventListener('click', async () => {
  permission.disabled = true;
  try { await invoke('request_permission'); await refresh(); } catch (e) { error(e); } finally { permission.disabled = false; }
});
element('retry').addEventListener('click', async () => {
  try { await invoke('retry'); await refresh(); } catch (e) { error(e); }
});
const dialog = element<HTMLDialogElement>('credits-dialog');
element('credits').addEventListener('click', async () => {
  try {
    element('credits-text').textContent = native ? await invoke<string>('get_credits') : presets.map(p => `${p.name} · ${p.switchName}`).join('\n') + '\n\nSource: github.com/tplai/kbsim\nRecordings © Thomas Lai · MIT license';
    element('license-text').textContent = native ? await invoke<string>('get_sound_license') : 'The full license is bundled with the desktop app.';
    dialog.showModal();
  } catch (e) { error(e); }
});
element('close-credits').addEventListener('click', () => dialog.close());
dialog.addEventListener('click', e => { if (e.target === dialog) { const r = dialog.getBoundingClientRect(); if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom) dialog.close(); } });
if (native) {
  void refresh();
  void listen<Settings>('settings-changed', event => { if (snapshot && !saving) render({ ...snapshot, settings: event.payload }); });
  setInterval(() => void refresh(), 1500);
} else {
  render({ settings: { enabled: true, preset: 'clicky', volume: 40, launchAtLogin: false, theme: 'system' }, platform: 'browser', warning: 'This is the settings preview. Open the CKCS desktop app to enable sounds across your computer.', capture: { state: 'unavailable', message: 'Global keyboard sounds require the desktop app.' }, audio: { state: 'unavailable', message: 'Desktop audio is not connected in this browser preview.' } });
  element('retry').hidden = true;
}
updateVolumeLabel();
