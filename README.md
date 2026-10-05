# CKCS

Recorded mechanical keyboard sounds across applications.

Tauri 2 + Rust + plain TypeScript. Supports macOS, Windows, and Linux (X11 and
Wayland). All sounds and settings stay local. No typing history, accounts,
telemetry, or runtime downloads.

## Use

Open CKCS, choose one of **13 recorded presets**, and adjust the volume.
Clicky, Tactile, Deep, Cream, Topre, Buckling, Alpaca, Blue Alps, Red Ink,
MX Black, MX Blue, MX Brown, and Tealios are included.
**Preview** previews a short sequence, even when keyboard sounds are muted.
Press and release have separate recordings; holding a key does not repeat them.
Space, Enter, and Backspace have their own recordings except in MX Blue,
which uses its generic recordings for these keys.

Closing the settings window keeps CKCS in the tray/menu bar. Use the tray menu
to mute, reopen settings, or quit. Launching CKCS again reopens the existing
settings window. **Launch at login** is opt-in and available in packaged
builds; startup launches quietly in the tray.

- **macOS:** grant Input Monitoring permission when prompted. Use the app's
  **Request keyboard access** button, then check System Settings → Privacy &
  Security → Input Monitoring. Restart CKCS if macOS requires it.
  Local unsigned rebuilds can invalidate the old grant: quit CKCS, remove its old
  Input Monitoring entry, add the current app again, enable it, and relaunch.
  Secure Input pauses sounds, and protected system screens may remain silent.
- **Windows:** runs as a normal desktop application. Protected Windows screens
  are outside capture. Synthetic/injected keyboard events are ignored.
- **Linux:** see [keyboard access setup](docs/linux-setup.md). CKCS requires
  permission to read keyboard devices and must not run as root. Tray availability
  depends on the desktop environment.

Defaults: Clicky, 40% volume, sounds enabled after keyboard access is available,
launch at login off, appearance follows the system. Choose **System**, **Light**,
or **Dark** under Appearance. The settings icon and running application icon
follow the theme; the macOS menu-bar icon uses automatic template contrast.
The Finder/package icon remains the light variant. Preferences are stored in
the platform's Tauri app config directory under `app.ckcs.desktop/settings.json`. Capture and audio automatically
retry after device/permission changes; **Retry connection** forces reconnection.

## Build

Follow the [simple build instructions for macOS, Linux, and Windows](docs/build.md).
The sounds and icons are bundled; Python and FFmpeg are not needed to build.

## Develop and validate

Requires Bun 1.4.2+, Rust 1.99+, and the [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/).
Linux also needs the system libraries documented in the setup guide.

```sh
bun install --frozen-lockfile --ignore-scripts
bun run desktop:dev
```

```sh
bun run check:dependencies
bun run typecheck
bun test
bun run check:rust
bun run test:rust
bun run build
bun run desktop:build -- --bundles app --ci -- --locked
```

`--bundles app` is the macOS bundle. Windows uses `--bundles nsis`, Linux uses
`--bundles deb,appimage`. The CI matrix checks and packages all three platforms.
Builds are unsigned and are not public releases. The settings-only browser
preview (`bun run dev`) does not play global sounds.

The executable's `--diagnostics` flag prints settings and keyboard/audio status
after three seconds, then exits. It never prints key events or typed text and
does not request permissions or change preferences.

## Dependencies and recordings

Bun enforces a **14-day minimum release age with no exemptions**. JS install
scripts are disabled. Both Bun and Cargo lockfiles are included. See
[dependency review and policy](docs/dependencies.md) and
[recording credits](src-tauri/assets/CREDITS.md).

Current validation results and the remaining hands-on platform checks are in
[validation](docs/validation.md).

Icons are editable SVGs. Regenerate platform icons with `bun run icons`.
