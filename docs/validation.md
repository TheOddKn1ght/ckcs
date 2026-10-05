# Validation — 2026-10-04

## Passed locally (macOS, Apple Silicon)

- Bun 1.4.2 installation with a project-local 14-day minimum release age,
  no exemptions, and dependency scripts disabled.
- Frozen Bun lockfile install.
- Registry publication-date audit: **78 locked JS packages**, including
  all optional platform binaries, meet the minimum release age.
- `bun audit`: no known vulnerabilities reported for the 78 JS packages
  at the time of this run. This is not a full dependency security audit.
- TypeScript type check and Vite production frontend build.
- **4 Bun tests**: status/readiness behavior, integrity
  hashes of all 144 bundled recordings, and an isolated local-registry test
  proving rejection of a one-day-old release and acceptance of a 30-day-old
  release under the actual Bun configuration.
- Rust formatting and Clippy with warnings treated as errors.
- **13 Rust tests**: press/release matching, held-repeat suppression,
  simultaneous keys, mute/preset changes while held, capture resets,
  sample variation, overlapping audio, volume/mute, softer release,
  preview while muted, sample-rate conversion, bounded voices, stale-event
  rejection, recording decoding/distinct key samples, settings validation,
  preference persistence/replacement, old preference migration, twelve-preset/theme
  serialization, and corrupt-file preservation.
- Native optimized macOS `.app` build with Cargo's locked resolution.
- Native diagnostic run: saved settings loaded, audio output reached
  **ready**, capture correctly reported missing Input Monitoring permission,
  no startup preference was enabled, and the process exited automatically.
- Windows and Linux **keyboard-backend compile checks** from the Mac against
  official Rust target libraries (`x86_64-pc-windows-gnu` and
  `x86_64-unknown-linux-gnu`). These checked the actual shared core/settings
  and platform input sources in an isolated temporary harness using the
  same locked crate versions. They are not full cross-platform Tauri builds.
- Browser inspection of layout, disabled desktop-only controls in the browser
  preview, and the sound-credits modal opening/closing. Screenshot:
  `settings-light.png` and `settings-dark.png`; theme selection and matching
  header icons verified in the browser preview. The 12-preset list scrolls within
  its section, keeping appearance and volume controls accessible. Screenshot:
  `presets-expanded.png`.
- Native AppKit helper verified in an isolated macOS process: light → dark →
  light changes produce distinct icon image data and restore the original image.

## Built app

`src-tauri/target/release/bundle/macos/CKCS.app`

Unsigned local test build.
Copy it to your preferred application location and grant CKCS Input Monitoring
in macOS System Settings. The application does not automatically grant itself
this permission.

The six additional presets retain upstream MIT licensing and include 72 additional
recorded samples with SHA-256 provenance. No dependency or lockfile changes were needed.
The 14-day Bun policy remains enabled with no exemptions.

## Remaining hands-on checks

The latest rebuilt app reports missing Input Monitoring permission. Therefore
actual physical typing-to-speaker latency, capture across applications,
press/release sound under rapid real typing, tray toggling, startup registration,
Secure Input recovery, and device unplug/replug recovery remain unverified
end to end. Native theme controls and live OS appearance
changes also require hands-on verification; the code compiles and the initial
appearance is exercised by the native diagnostic. Unit tests cover their core pairing/mixing behavior.

Windows and Linux desktop runtime, full native bundles, physical-device
reconnection, and Wayland device access remain unverified locally. CI contains
full build/test/package jobs for macOS, Windows, and Linux; these jobs have
not been dispatched in this workspace.

Linux works with existing readable keyboard devices. Persistent permission-rule
instructions were omitted after automatic approval review rejected their
addition because of session-wide access to sensitive keystrokes. CKCS detects
missing permissions, provides a retry action, and never installs rules,
changes group membership, or runs as root.

## Cherry MX Blue — 2026-10-05

- Added the thirteenth preset using the same pinned MIT kbsim source.
- MX Blue supplies five generic press recordings and one generic release.
  Space, Enter, and Backspace reuse its generic recordings, matching the source
  pack. Provenance includes 156 playback files, including these fallback copies.
- All 4 Bun tests and 13 Rust tests passed. Checks include recording hashes,
  audio decoding/fallbacks, and preset/theme preference serialization.
- TypeScript check, Vite production build, and locked optimized macOS `.app`
  build passed. No dependencies were added.
- Physical typing/playback and Windows/Linux runtime were not exercised in this run.
