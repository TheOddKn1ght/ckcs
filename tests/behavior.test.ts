import { test, expect } from 'bun:test';
import { activity, presets, resolveTheme, type Snapshot } from '../src/model';
const ready: Snapshot = { settings: { enabled: true, preset: 'clicky', volume: 40, launchAtLogin: false, theme: 'system' }, capture: { state: 'ready', message: '' }, audio: { state: 'ready', message: '' }, warning: null, platform: 'macos' };
test('readiness does not promise sounds when permission or audio is missing', () => {
  expect(activity(ready).label).toBe('Ready to type');
  expect(activity({ ...ready, capture: { state: 'permission', message: '' } }).label).toBe('Permission needed');
  expect(activity({ ...ready, audio: { state: 'unavailable', message: '' } }).label).toBe('Audio not ready');
  expect(activity({ ...ready, settings: { ...ready.settings, enabled: false } }).label).toBe('Sounds muted');
  expect(activity({ ...ready, capture: { state: 'paused', message: '' } }).label).toBe('Input protected');
});
test('recording provenance and bytes are intact', async () => {
  const manifest = await Bun.file('src-tauri/assets/provenance.json').json();
  expect(manifest.files.length).toBe(presets.length * 12);
  for (const file of manifest.files) {
    const bytes = await Bun.file(`src-tauri/assets/${file.path}`).arrayBuffer();
    const hash = new Bun.CryptoHasher('sha256').update(bytes).digest('hex');
    expect(hash).toBe(file.sha256);
  }
});

test('system appearance follows the OS, explicit choices take precedence', () => {
  expect(resolveTheme('system', true)).toBe('dark');
  expect(resolveTheme('system', false)).toBe('light');
  expect(resolveTheme('light', true)).toBe('light');
  expect(resolveTheme('dark', false)).toBe('dark');
});
