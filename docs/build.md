# Build CKCS

Build on the operating system you want to run CKCS on. Run the commands from
the CKCS folder, where `package.json` is located.

Install [Bun](https://bun.sh/docs/installation) 1.4.2 or newer and
[Rust through rustup](https://rustup.rs/). Reopen your terminal after installation.
The examples use Rust 1.99.0, matching CI. Sounds and icons are already included;
you do not need Python or FFmpeg.

## macOS

1. Install Apple's command-line tools if they are missing:

   ```sh
   xcode-select --install
   ```

2. In the CKCS folder, build the app:

   ```sh
   rustup toolchain install 1.99.0 --profile minimal
   rustup override set 1.99.0
   bun install --frozen-lockfile --ignore-scripts
   bun run desktop:build -- --bundles app --ci -- --locked
   ```

3. Open `src-tauri/target/release/bundle/macos/CKCS.app`, or copy it to
   Applications and open that copy. Enable CKCS under **System Settings →
   Privacy & Security → Input Monitoring**, then restart CKCS.

These local builds are unsigned. After rebuilding, macOS may require removing
the old Input Monitoring entry and adding the new app again.

## Linux

### Ubuntu / Debian

These commands target Ubuntu 24.04 or Debian 12 and newer. Install build libraries:

```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config curl wget file \
  libwebkit2gtk-4.1-dev libgtk-3-dev libssl-dev libxdo-dev \
  libayatana-appindicator3-dev librsvg2-dev libasound2-dev patchelf
```

In the CKCS folder, build:

```sh
rustup toolchain install 1.99.0 --profile minimal
rustup override set 1.99.0
bun install --frozen-lockfile --ignore-scripts
bun run desktop:build -- --bundles deb,appimage --ci -- --locked
```

The `.deb` is in `src-tauri/target/release/bundle/deb/`; the `.AppImage` is in
`src-tauri/target/release/bundle/appimage/`. Install the `.deb` through your
package manager, or make the AppImage executable and open it. The standalone
binary is `src-tauri/target/release/ckcs` and requires the system libraries.

### Arch and Arch-based distributions

For Arch Linux, EndeavourOS, and Manjaro, update the system and install the build
libraries from your distribution's repositories:

```sh
sudo pacman -Syu --needed base-devel pkgconf curl wget file \
  webkit2gtk-4.1 gtk3 openssl appmenu-gtk-module libappindicator-gtk3 \
  librsvg xdotool alsa-lib patchelf
```

In the CKCS folder, build an AppImage:

```sh
rustup toolchain install 1.99.0 --profile minimal
rustup override set 1.99.0
bun install --frozen-lockfile --ignore-scripts
bun run desktop:build -- --bundles appimage --ci -- --locked
chmod +x src-tauri/target/release/bundle/appimage/*.AppImage
```

Open the `.AppImage` in `src-tauri/target/release/bundle/appimage/`.
You can also run the standalone binary, `src-tauri/target/release/ckcs`, on the
machine with these libraries installed. Use the AppImage rather than the Debian
package on Arch-based systems. Arch builds have not been exercised locally.

The package list follows [Tauri's Arch prerequisites](https://v2.tauri.app/start/prerequisites/#linux),
with [ALSA](https://archlinux.org/packages/extra/x86_64/alsa-lib/) for CKCS audio
and [patchelf](https://archlinux.org/packages/extra/x86_64/patchelf/) for packaging.

### Other Linux distributions and keyboard access

For other distributions, use [Tauri's Linux prerequisites](https://v2.tauri.app/start/prerequisites/#linux)
and install the ALSA development library and `patchelf` too.
Keyboard-device access is separate from building; follow
[the Linux access guide](linux-setup.md). Run CKCS as your normal user.

## Windows

1. Install [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/).
   Select **Desktop development with C++**, including the Windows SDK.
2. Ensure [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)
   is installed. In the Rust installer, choose the **MSVC** host toolchain.
3. Open a new PowerShell window in the CKCS folder and build:

   ```powershell
   rustup toolchain install 1.99.0-msvc --profile minimal
   rustup override set 1.99.0-msvc
   bun install --frozen-lockfile --ignore-scripts
   bun run desktop:build -- --bundles nsis --ci -- --locked
   ```

4. Open the installer `.exe` in `src-tauri\target\release\bundle\nsis\`.
   The standalone program is `src-tauri\target\release\ckcs.exe`.

## Optional checks and development

```sh
bun run typecheck
bun test
bun run test:rust
```

For the live desktop development app, run `bun run desktop:dev`. Stop it before
opening the packaged app. `bun run dev` opens only the settings preview.

The first build needs internet access to download dependencies and packaging
tools. The built app works offline. Keep `bun.lock`, `src-tauri/Cargo.lock`, and
`bunfig.toml`: installs use locked versions and the 14-day release-age policy
has no exemptions. Do not substitute another JavaScript package manager.

Platform prerequisites follow [Tauri's official guide](https://v2.tauri.app/start/prerequisites/).
The macOS build is verified locally. Windows and Linux full builds and runtime
behavior remain unverified locally; CI has jobs for both platforms.
