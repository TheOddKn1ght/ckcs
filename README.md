# CKCS

CKCS adds mechanical keyboard sounds as you type. It runs in the macOS menu bar
and includes 46 presets. The menu controls sound, volume, preview, and launch at
login. Audio and preferences stay on your Mac. CKCS keeps no typing history.

CKCS supports macOS 13 and later on Apple silicon and Intel. Build with the
Apple Command Line Tools for Xcode 16 or newer.

```sh
./scripts/build-app.sh
open dist/CKCS.app
```

Allow CKCS under **System Settings → Privacy & Security → Input Monitoring** to
hear sounds while typing in other apps. Restart CKCS if macOS asks you to.

[Build and verification](docs/build.md) · [Recording credits](Resources/CREDITS.md)
