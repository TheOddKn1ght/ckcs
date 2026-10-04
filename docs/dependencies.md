# Dependency policy

JavaScript installs and scripts use Bun only. `bunfig.toml` enforces
`minimumReleaseAge = 1209600` (14 days), with an explicitly empty exemption list.
Direct package versions are pinned; `bun.lock` locks transitives and integrity
hashes. Install with `bun install --frozen-lockfile --ignore-scripts`.

Only four JS packages are direct dependencies:

| Package | Upstream | Purpose |
| --- | --- | --- |
| @tauri-apps/api | tauri-apps/tauri | Official desktop command/event bridge |
| @tauri-apps/cli | tauri-apps/tauri | Official build and packaging tooling |
| typescript | microsoft/TypeScript | Type checking |
| vite | vitejs/vite | Development and static frontend bundling |

Transitives are limited to the framework's tooling: Rollup and its platform
binaries, esbuild and its platform binaries, PostCSS, nanoid, picomatch, fdir,
tinyglobby, source-map-js, picocolors, DefinitelyTyped’s ESTree types, the macOS
fsevents watcher, and the official Tauri CLI’s optional napi-rs LZMA binary. No lifecycle scripts were allowed during install;
Bun uses the packaged official platform binaries. No framework UI kit, analytics,
remote font, updater, shell plugin, or runtime network client is added.

The release-age policy is not a claim that dependencies are vulnerability-free.
`bun run check:dependencies` verifies registry publication dates for ALL locked
JS packages, including optional binaries for other platforms. This also checks
already-locked releases, which Bun itself does not age-filter again.
`bun test` uses a local mock registry to prove that a one-day-old release is
rejected and a 30-day-old release is accepted. No public fixture package is
installed. `dependency-age-audit.json` captures the implementation-time audit.

## Rust

Cargo is used only for Rust. `Cargo.lock` pins registry sources and checksums;
CI checks, tests, and builds use `--locked`. Bun's release-age policy does not
apply to Cargo. Tauri is pinned to the 2.11 release family to match the
age-approved JavaScript API.

Direct dependencies and their upstream sources were checked:

| Package | Upstream | Purpose |
| --- | --- | --- |
| tauri / tauri-build | tauri-apps/tauri | Native app, webview, tray, build metadata |
| tauri-plugin-autostart | tauri-apps/plugins-workspace | User-controlled startup registration |
| tauri-plugin-single-instance | tauri-apps/plugins-workspace | Avoid duplicate hooks/playback |
| serde / serde_json | serde-rs/serde, serde-rs/json | Preferences and command serialization |
| cpal | RustAudio/cpal | Native audio output |
| hound | ruuda/hound | Decode bundled PCM WAV files |
| crossbeam-queue | crossbeam-rs/crossbeam | Bounded nonblocking audio-event queue |
| evdev | cmr/evdev | Linux passive input-device reads |
| libc | rust-lang/libc | Set Linux device reads to nonblocking |
| windows-sys | microsoft/windows-rs | Official Windows keyboard API bindings |

macOS input uses a small local FFI wrapper around Apple frameworks. All direct
Rust packages use permissive licenses (MIT, Apache-2.0, or both). Source review
covered the selected API surfaces and native build/integration paths, not a
complete security audit of all transitive code. Native framework dependencies
necessarily include platform build scripts. New dependencies must be justified,
source-reviewed, and locked; do not bypass the JS age policy to resolve version
mismatches. The lockfile also holds Tauri's internal crates at compatible versions
(runtime 2.11.3, runtime-wry 2.11.4, build/macros/codegen/plugin 2.6.3,
utils 2.9.3). Update this family together: newer internal releases changed APIs
despite compatible Cargo ranges. CI actions are pinned to upstream commits with read-only repository
permissions.

## Sound assets

Original recordings are bundled from a pinned Thomas Lai / kbsim commit with
its MIT notice, individual source paths, and SHA-256 provenance. FFmpeg was
already installed locally and used only for conversion; it is not an app or
build dependency. No upstream app code was executed or incorporated.
