"""Convert the pinned kbsim archive to bundled mono PCM. Requires an installed FFmpeg.
Usage: python3 scripts/import-recordings.py /path/to/kbsim.tar.gz
Only recordings and their license are read; upstream code is never executed.
"""
import hashlib, io, json, pathlib, subprocess, sys, tarfile, tempfile, wave
ROOT = pathlib.Path(__file__).resolve().parents[1]
COMMIT = 'ba103f3b0afa9dab80447aa2e7e2ed80b6bd80e4'
PRESETS = {'clicky': 'boxnavy', 'tactile': 'holypanda', 'deep': 'blackink', 'cream': 'cream', 'topre': 'topre', 'buckling': 'buckling', 'alpaca': 'alpaca', 'bluealps': 'bluealps', 'redink': 'redink', 'mxblack': 'mxblack', 'mxbrown': 'mxbrown', 'turquoise': 'turquoise', 'mxblue': 'mxblue'}
def source_path(source, phase, name):
    # Upstream MX Blue has generic recordings only, including for special keys.
    if source == 'mxblue' and name in ['SPACE', 'ENTER', 'BACKSPACE']:
        name = 'GENERIC_R0' if phase == 'press' else 'GENERIC'
    return f'src/assets/audio/{source}/{phase}/{name}.mp3'

manifest = {'repository': 'https://github.com/tplai/kbsim', 'commit': COMMIT,
            'license': 'MIT', 'conversion': 'FFmpeg: mono 48 kHz signed 16-bit PCM; leading silence trimmed at 0.002 amplitude with 1 ms padding', 'files': []}
with tarfile.open(sys.argv[1], 'r:gz') as archive, tempfile.TemporaryDirectory(prefix='ckcs-recordings-') as temp:
    prefix = f'kbsim-{COMMIT}/'
    # Validate complete recording sets before writing any bundled assets.
    for source in PRESETS.values():
        for phase in ['press', 'release']:
            names = [f'GENERIC_R{i}' for i in range(5)] if phase == 'press' else ['GENERIC']
            for name in names + ['SPACE', 'ENTER', 'BACKSPACE']:
                archive.getmember(prefix + source_path(source, phase, name))
    license_bytes = archive.extractfile(prefix + 'LICENSE.md').read()
    (ROOT/'src-tauri/assets/KBSIM-LICENSE.txt').write_bytes(license_bytes)
    for preset, source in PRESETS.items():
        for phase in ['press', 'release']:
            names = [f'GENERIC_R{i}' for i in range(5)] if phase == 'press' else ['GENERIC']
            for name in names + ['SPACE', 'ENTER', 'BACKSPACE']:
                upstream = source_path(source, phase, name)
                raw = archive.extractfile(prefix + upstream).read()
                mp3 = pathlib.Path(temp)/'input.mp3'; mp3.write_bytes(raw)
                wav = pathlib.Path(temp)/'output.wav'
                if wav.exists(): wav.unlink()
                subprocess.run(['ffmpeg', '-hide_banner', '-loglevel', 'error', '-i', str(mp3), '-ac', '1', '-ar', '48000', '-c:a', 'pcm_s16le', str(wav)], check=True)
                with wave.open(str(wav), 'rb') as reader:
                    import array
                    pcm = array.array('h', reader.readframes(reader.getnframes()))
                    if sys.byteorder != 'little': pcm.byteswap()
                    first = next((i for i, v in enumerate(pcm) if abs(v) > 65), 0)
                    pcm = pcm[max(0, first-48):]
                    if sys.byteorder != 'little': pcm.byteswap()
                output = ROOT/f'src-tauri/assets/sounds/{preset}/{phase}/{name}.wav'
                output.parent.mkdir(parents=True, exist_ok=True)
                with wave.open(str(output), 'wb') as writer:
                    writer.setnchannels(1); writer.setsampwidth(2); writer.setframerate(48000); writer.writeframes(pcm.tobytes())
                manifest['files'].append({'path': str(output.relative_to(ROOT/'src-tauri/assets')), 'source': upstream,
                    'sourceSha256': hashlib.sha256(raw).hexdigest(), 'sha256': hashlib.sha256(output.read_bytes()).hexdigest()})
(ROOT/'src-tauri/assets/provenance.json').write_text(json.dumps(manifest, indent=2)+'\n')
print(f"Imported {len(manifest['files'])} recorded samples.")
