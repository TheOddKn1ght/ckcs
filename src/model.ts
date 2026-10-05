export type Preset = 'clicky' | 'tactile' | 'deep' | 'cream' | 'topre' | 'buckling' | 'alpaca' | 'bluealps' | 'redink' | 'mxblack' | 'mxbrown' | 'turquoise' | 'mxblue';
export type Theme = 'system' | 'light' | 'dark';
export function resolveTheme(theme: Theme, systemDark: boolean): 'light' | 'dark' { return theme === 'system' ? (systemDark ? 'dark' : 'light') : theme; }
export interface Settings { enabled: boolean; preset: Preset; volume: number; launchAtLogin: boolean; theme: Theme }
export interface Health { state: 'starting' | 'ready' | 'permission' | 'paused' | 'unavailable' | 'waiting'; message: string }
export interface Snapshot { settings: Settings; capture: Health; audio: Health; warning: string | null; platform: string }
export const presets: { id: Preset; name: string; switchName: string; description: string }[] = [
  { id: 'clicky', name: 'Clicky', switchName: 'Kailh Box Navy', description: 'Sharp, high-pitched clicks.' },
  { id: 'tactile', name: 'Tactile', switchName: 'Drop Holy Panda', description: 'Rounded, mid-pitched sound.' },
  { id: 'deep', name: 'Deep', switchName: 'Gateron Ink Black', description: 'Low-pitched, muted sound.' },
  { id: 'cream', name: 'Cream', switchName: 'NovelKeys Cream', description: 'Dry, crisp linear sound.' },
  { id: 'topre', name: 'Topre', switchName: 'Topre', description: 'Soft, rounded taps.' },
  { id: 'buckling', name: 'Buckling', switchName: 'Buckling Spring', description: 'Bright, resonant clicks.' },
  { id: 'alpaca', name: 'Alpaca', switchName: 'Alpacas', description: 'Light linear taps.' },
  { id: 'bluealps', name: 'Blue Alps', switchName: 'SKCM Blue Alps', description: 'Distinct, crisp clicks.' },
  { id: 'redink', name: 'Red Ink', switchName: 'Gateron Red Ink', description: 'Clean linear taps.' },
  { id: 'mxblack', name: 'MX Black', switchName: 'Cherry MX Black', description: 'Firm linear taps.' },
  { id: 'mxblue', name: 'MX Blue', switchName: 'Cherry MX Blue', description: 'Bright, sharp clicks.' },
  { id: 'mxbrown', name: 'MX Brown', switchName: 'Cherry MX Brown', description: 'Light tactile taps.' },
  { id: 'turquoise', name: 'Tealios', switchName: 'Turquoise Tealios', description: 'Smooth linear taps.' },
];
export function activity(snapshot: Snapshot): { label: string; tone: string } {
  if (snapshot.capture.state === 'permission') return { label: 'Permission needed', tone: 'attention' };
  if (snapshot.audio.state !== 'ready') return { label: 'Audio not ready', tone: 'attention' };
  if (!snapshot.settings.enabled) return { label: 'Sounds muted', tone: 'muted' };
  if (snapshot.capture.state === 'ready') return { label: 'Ready to type', tone: 'ready' };
  if (snapshot.capture.state === 'paused') return { label: 'Input protected', tone: 'muted' };
  return { label: 'Keyboard not ready', tone: 'attention' };
}
