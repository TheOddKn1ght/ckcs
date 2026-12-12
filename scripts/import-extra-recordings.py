"""Convert pinned CC0/MIT recordings from other open-source projects to bundled mono PCM.
Requires an installed FFmpeg. Run after import-recordings.py; kbsim entries are kept.
Usage: python3 scripts/import-extra-recordings.py <mechanify> <switchtone> <clatterbox>
Each argument is a clean checkout at the pinned commit. Only audio files are read.
"""
import array, hashlib, json, pathlib, subprocess, sys, tempfile, wave
ROOT = pathlib.Path(__file__).resolve().parents[1]
REPOS = {
    'mechanify': ('https://github.com/abraraltaf92/mechanify', '502e480431dd6bde12821eabfc38acd5b1d35491'),
    'switchtone': ('https://github.com/gabrimatic/switchtone', 'bff9bd0c5ba75733ed4333ba276bf126993c2b17'),
    'clatterbox': ('https://github.com/zordhalo/clatterbox', '0b6049a7a1ce267c84f9c49d18b3ae2292914ea1'),
}
NAMES = [f'press/GENERIC_R{i}' for i in range(5)] + ['press/SPACE', 'press/ENTER', 'press/BACKSPACE',
         'release/GENERIC', 'release/SPACE', 'release/ENTER', 'release/BACKSPACE']
def switchtone(folder, license, author, origin):
    d = f'Resources/Sounds/{folder}'
    files = [f'{d}/key-down-{i}.wav' for i in (1, 4, 7, 10, 13)] + [f'{d}/space-down-1.wav', f'{d}/enter-down-1.wav',
             f'{d}/backspace-down-1.wav', f'{d}/key-up-1.wav', f'{d}/space-up-1.wav', f'{d}/enter-up-1.wav', f'{d}/backspace-up-1.wav']
    return 'switchtone', files, license, author, origin
def mechanify(profile, presses, releases, author, origin):
    d = f'Resources/Profiles/{profile}'
    # Profiles have no dedicated special-key recordings; Space, Enter, and Backspace use further presses.
    files = [f'{d}/down/{p}.wav' for p in presses] + [f'{d}/up/{r}.wav' for r in releases]
    return 'mechanify', files, 'CC0-1.0', author, origin
# clatterbox Tactile has no Space press (another generic press is used) and one shared release.
d = 'src-tauri/resources/packs/tactile'
PRESETS = {
    'linearred': switchtone('linear', 'MIT', 'Sony Corporation', 'https://zenodo.org/records/16564409'),
    'clickyblue': switchtone('clicky', 'MIT', 'Sony Corporation', 'https://zenodo.org/records/16564409'),
    'condenser': switchtone('tactile', 'CC0-1.0', 'Dustin_Davis', 'https://freesound.org/s/399603/'),
    'mxclear': mechanify('Cherry MX Clear', [f'press-{i:02}' for i in range(1, 9)], [f'release-{i:02}' for i in range(1, 5)], 'humi74', 'https://freesound.org/s/412926/'),
    'mxred': mechanify('Cherry MX Red', [f'press-{i:02}' for i in range(1, 9)], [f'release-{i:02}' for i in range(1, 5)], 'handygaber', 'https://freesound.org/s/499773/'),
    'gateronblack': mechanify('Gateron Black', [f'press-{i:02}' for i in range(1, 7)] + ['press-01-p97', 'press-02-p103'], [f'release-{i:02}' for i in range(1, 5)], 'el_boss', 'https://freesound.org/s/643559/'),
    'kc1000': mechanify('Classic', [f'press-{i:02}' for i in range(1, 9)], [f'release-{i:02}' for i in range(1, 5)], 'unicaegames', 'https://opengameart.org/node/122745'),
    'desk': ('clatterbox', [f'{d}/down-0{i}.mp3' for i in range(1, 7)] + [f'{d}/enter-down-01.mp3', f'{d}/backspace-down-01.mp3'] + [f'{d}/up-01.mp3'] * 4,
             'CC0-1.0', 'StavSounds, Foxfire-, alpinemesh, yottasounds', 'https://freesound.org/people/StavSounds/packs/42151/'),
}
checkouts = dict(zip(REPOS, map(pathlib.Path, sys.argv[1:4])))
for repo, (_, commit) in REPOS.items():
    head = subprocess.run(['git', '-C', str(checkouts[repo]), 'rev-parse', 'HEAD'], capture_output=True, text=True, check=True).stdout.strip()
    if head != commit: sys.exit(f'{repo} is at {head}, expected {commit}')
for repo, files, *_ in PRESETS.values():
    for f in files:
        if not (checkouts[repo]/f).is_file(): sys.exit(f'Missing {repo}/{f}')
manifest_path = ROOT/'Resources/provenance.json'
manifest = json.loads(manifest_path.read_text())
manifest['files'] = [f for f in manifest['files'] if f['path'].split('/')[1] not in PRESETS]
with tempfile.TemporaryDirectory(prefix='ckcs-recordings-') as temp:
    for preset, (repo, files, license, author, origin) in PRESETS.items():
        for name, upstream in zip(NAMES, files, strict=True):
            raw = (checkouts[repo]/upstream).read_bytes()
            wav = pathlib.Path(temp)/'output.wav'
            if wav.exists(): wav.unlink()
            subprocess.run(['ffmpeg', '-hide_banner', '-loglevel', 'error', '-i', str(checkouts[repo]/upstream), '-ac', '1', '-ar', '48000', '-c:a', 'pcm_s16le', str(wav)], check=True)
            with wave.open(str(wav), 'rb') as reader:
                pcm = array.array('h', reader.readframes(reader.getnframes()))
            if sys.byteorder != 'little': pcm.byteswap()
            first = next((i for i, v in enumerate(pcm) if abs(v) > 65), 0)
            pcm = pcm[max(0, first-48):]
            if sys.byteorder != 'little': pcm.byteswap()
            output = ROOT/f'Resources/sounds/{preset}/{name}.wav'
            output.parent.mkdir(parents=True, exist_ok=True)
            with wave.open(str(output), 'wb') as writer:
                writer.setnchannels(1); writer.setsampwidth(2); writer.setframerate(48000); writer.writeframes(pcm.tobytes())
            manifest['files'].append({'path': str(output.relative_to(ROOT/'Resources')), 'repository': REPOS[repo][0],
                'commit': REPOS[repo][1], 'source': upstream, 'license': license, 'author': author, 'origin': origin,
                'sourceSha256': hashlib.sha256(raw).hexdigest(), 'sha256': hashlib.sha256(output.read_bytes()).hexdigest()})
manifest_path.write_text(json.dumps(manifest, indent=2)+'\n')
print(f"Imported {len(PRESETS) * len(NAMES)} additional recorded samples.")
