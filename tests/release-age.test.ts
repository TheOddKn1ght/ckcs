import { test, expect } from 'bun:test';
import { mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';
function fixtureTarball(): Buffer {
  const data = Buffer.from(JSON.stringify({ name: 'ckcs-age-old', version: '1.0.0' }));
  const header = Buffer.alloc(512);
  header.write('package/package.json'); header.write('0000644\0', 100); header.write('0000000\0', 108); header.write('0000000\0', 116);
  header.write(data.length.toString(8).padStart(11, '0') + '\0', 124); header.write('00000000000\0', 136); header.fill(32, 148, 156);
  header.write('0', 156); header.write('ustar\0', 257); header.write('00', 263);
  const sum = header.reduce((a, b) => a + b, 0); header.write(sum.toString(8).padStart(6, '0') + '\0 ', 148);
  return gzipSync(Buffer.concat([header, data, Buffer.alloc((512 - data.length % 512) % 512 + 1024)]));
}
// A local registry proves Bun actually enforces the policy, without installing
// any untrusted package or relying on which public release happens to be new.
test('Bun rejects a release younger than 14 days and accepts an older release', async () => {
  const dir = await mkdtemp(join(tmpdir(), 'ckcs-release-age-'));
  const now = Date.now();
  const tarball = fixtureTarball();
  const server = Bun.serve({ port: 0, hostname: '127.0.0.1', fetch(request) {
    if (new URL(request.url).pathname.endsWith('.tgz')) return new Response(tarball, { headers: { 'Content-Type': 'application/gzip' } });
    const name = new URL(request.url).pathname.includes('recent') ? 'ckcs-age-recent' : 'ckcs-age-old';
    const time = new Date(now - (name.endsWith('recent') ? 86400000 : 30 * 86400000)).toISOString();
    return Response.json({ name, 'dist-tags': { latest: '1.0.0' }, versions: { '1.0.0': { name, version: '1.0.0', dist: { tarball: `http://127.0.0.1:${server.port}/fixture.tgz` } } }, time: { '1.0.0': time, created: time, modified: time } });
  } });
  try {
    const policy = await Bun.file('bunfig.toml').text();
    await writeFile(join(dir, 'bunfig.toml'), `${policy}\nregistry = "http://127.0.0.1:${server.port}"\ncache = false\n`);
    for (const name of ['ckcs-age-recent', 'ckcs-age-old']) {
      await writeFile(join(dir, 'package.json'), JSON.stringify({ name: 'fixture', dependencies: { [name]: '1.0.0' } }));
      const child = Bun.spawn([process.execPath, 'install', '--dry-run', '--ignore-scripts'], { cwd: dir, stdout: 'pipe', stderr: 'pipe', env: { ...process.env, BUN_CONFIG_NO_CLEAR_TERMINAL: '1' } });
      const [code, out, err] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
      if (name.endsWith('recent')) { expect(code).not.toBe(0); expect(out + err).toMatch(/age|matching|resolve|recent/i); }
      else { if (code !== 0) throw new Error(out + err); expect(code).toBe(0); }
      await rm(join(dir, 'bun.lock'), { force: true });
    }
  } finally { server.stop(true); await rm(dir, { recursive: true, force: true }); }
}, 30000);
