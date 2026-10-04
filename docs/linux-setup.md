# Linux keyboard access (X11 and Wayland)

CKCS passively reads Linux evdev keyboard devices. It never grabs a device,
remaps a key, or prevents another application from receiving input. Because
this works below the display server, the same backend supports X11 and Wayland.

Device access is required. The application never changes system permissions.
Do not run it as root.

## Check existing access

CKCS reports a permission error when it cannot read the keyboard devices.
Use **Retry connection** after your administrator has checked your
distribution's existing input-device policy. CKCS does not install permission
rules, change group membership, or alter system configuration.

Reading raw keyboard devices can expose sensitive keystrokes. Access to these
devices is a security decision for your administrator, separate from installing
CKCS. Device access and session policies differ by distribution; a working
Wayland session alone does not guarantee raw device access.

## Desktop requirements

Development needs WebKitGTK 4.1, ALSA headers, and an AppIndicator implementation.
Ubuntu/Debian installation:

```sh
sudo apt-get install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev patchelf
```

For Arch, EndeavourOS, and Manjaro, follow the
[Arch build instructions](build.md#arch-and-arch-based-distributions), including
the `pacman` package list and AppImage build command.

GNOME may need an AppIndicator extension to show the tray menu. You can reopen
settings by launching CKCS again; the single-instance handler opens the existing
window. Application audio uses the default output, typically routed through
PipeWire's ALSA compatibility layer or PulseAudio's ALSA plugin.

CKCS checks for keyboards every two seconds and reconnects after permission
changes or hotplug. Unreadable devices are shown in the setup status. Device
access at the evdev layer does not automatically pause for password fields;
use **Sounds enabled** in the tray when you want silence.
