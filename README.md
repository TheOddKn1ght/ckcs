# CKCS

Mechanical keyboard sounds across applications. Includes 13 recorded presets and a tray menu for macOS, Windows, and Linux. Sounds and settings stay local; no typing history or telemetry.

Choose a preset and volume in the app. Closing the window keeps it in the tray.

- macOS: grant Input Monitoring permission.
- Linux: follow [keyboard access setup](docs/linux-setup.md); do not run as root.

Requires Bun 1.4.2+, Rust 1.99+, and [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
bun install --frozen-lockfile --ignore-scripts
bun run desktop:dev
```

[Build instructions](docs/build.md) · [Recording credits](src-tauri/assets/CREDITS.md) · [Dependency policy](docs/dependencies.md)
