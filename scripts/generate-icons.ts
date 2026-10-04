// Editable SVG sources; Tauri's existing renderer supplies desktop raster formats.
import { readdir, rm, copyFile, mkdtemp, mkdir } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
async function generate(args: string[]) {
  const child = Bun.spawn(['bun', 'run', 'tauri', 'icon', ...args], { stdout: 'inherit', stderr: 'inherit' });
  if (await child.exited) throw new Error('Icon generation failed');
}
const temp = await mkdtemp(join(tmpdir(), 'ckcs-icons-'));
try {
  await generate(['src-tauri/icons/source.svg']);
  await generate(['src-tauri/icons/source.svg', '--png', '1024', '--output', join(temp, 'app')]);
  await generate(['src-tauri/icons/tray.svg', '--png', '32', '--output', join(temp, 'tray')]);
  await copyFile(join(temp, 'app', '1024x1024.png'), 'src-tauri/icons/source.png');
  await copyFile(join(temp, 'tray', '32x32.png'), 'src-tauri/icons/tray.png');
  await mkdir('public/icons', { recursive: true });
  for (const theme of ['light', 'dark']) {
    for (const size of ['128', '512']) {
      await generate([`src-tauri/icons/${theme}.svg`, '--png', size, '--output', join(temp, theme)]);
    }
    await copyFile(join(temp, theme, '512x512.png'), `src-tauri/icons/${theme}.png`);
    await copyFile(join(temp, theme, '128x128.png'), `public/icons/${theme}.png`);
  }
  for (const name of await readdir('src-tauri/icons')) {
    if (['ios', 'android', 'icon.png', '64x64.png', 'StoreLogo.png'].includes(name) || /^Square\d+x\d+Logo\.png$/.test(name)) {
      await rm(join('src-tauri/icons', name), { recursive: true, force: true });
    }
  }
} finally { await rm(temp, { recursive: true, force: true }); }
