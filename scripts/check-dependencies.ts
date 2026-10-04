// Checks ALL resolved JS packages, including other-platform optional binaries.
// Bun's minimumReleaseAge does not re-evaluate already-locked versions.
const config = Bun.TOML.parse(await Bun.file('bunfig.toml').text()) as { install?: { minimumReleaseAge?: number; minimumReleaseAgeExcludes?: string[] } };
if (config.install?.minimumReleaseAge !== 1209600 || config.install.minimumReleaseAgeExcludes?.length) throw new Error('The 14-day release-age policy must have no exemptions.');
const lock = JSON.parse((await Bun.file('bun.lock').text()).replace(/,\s*([}\]])/g, '$1')) as { packages: Record<string, [string, ...unknown[]]> };
const packages = Object.values(lock.packages).map(tuple => { const split = tuple[0].lastIndexOf('@'); return { name: tuple[0].slice(0, split), version: tuple[0].slice(split + 1) }; });
const names = [...new Set(packages.map(p => p.name))];
const metadata = new Map<string, Record<string, string>>();
for (let i = 0; i < names.length; i += 6) {
  await Promise.all(names.slice(i, i + 6).map(async name => {
    const response = await fetch(`https://registry.npmjs.org/${encodeURIComponent(name)}`, { signal: AbortSignal.timeout(30000) });
    if (!response.ok) throw new Error(`Registry lookup failed for ${name}: ${response.status}`);
    const value = await response.json() as { time: Record<string, string> };
    metadata.set(name, value.time);
  }));
}
const now = Date.now();
const results = packages.map(p => {
  const published = metadata.get(p.name)?.[p.version];
  if (!published || !Number.isFinite(Date.parse(published))) throw new Error(`No verified release date for ${p.name}@${p.version}`);
  const ageDays = (now - Date.parse(published)) / 86400000;
  if (ageDays < 14) throw new Error(`Dependency younger than 14 days: ${p.name}@${p.version} (${ageDays.toFixed(2)} days)`);
  return { ...p, published, ageDays: Math.floor(ageDays) };
});
console.log(`Verified ${results.length} locked packages: all at least 14 days old; no exemptions.`);
if (Bun.argv.includes('--write')) await Bun.write('docs/dependency-age-audit.json', JSON.stringify({ checkedAt: new Date(now).toISOString(), minimumAgeDays: 14, packages: results }, null, 2) + '\n');
