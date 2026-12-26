# Installation

*[Version française](INSTALLATION.md)*

How to install Momentum 5 Control on Windows or Linux, from a release or from
source. Linux details (Flatpak, packages, service): [Linux guide](LINUX.en.md).

## Before you start

- An x86-64 PC with Bluetooth, running Windows 11 or Linux.
- The headphones **paired and connected** to the PC, in the Bluetooth settings
  of the system. Momentum 5 Control does not pair anything itself.
- Your phone can stay connected to the headphones at the same time: the
  MOMENTUM 5 accepts the PC in Multipoint.

## From a release (no Rust needed)

Choose a package in the [download center](https://asfax03l.github.io/momentum-5-control/en/download.html). All files are also listed in the [latest stable release](https://github.com/Asfax03L/momentum-5-control/releases/latest).
CI publishes them for each `v*` tag, with a SHA-256 checksum, a provenance
attestation and the dependency inventory ([how to verify](VERIFIER.en.md)). The executables are not code-signed: Windows SmartScreen may ask you
to confirm.

| System | File | How |
|---|---|---|
| Windows 11 x86-64 | `openheadset-control-vX.Y.Z-windows-x86_64-installateur.exe` | Run it. Per-user install, no administrator rights. Uninstall from Settings > Apps |
| Windows, portable version | `openheadset-control-vX.Y.Z-windows-x86_64-portable.zip` | Extract, then run `momentum-winui.exe`. Nothing to install; settings stay in its `Donnees` folder |
| Windows, without the installer | `openheadset-control-vX.Y.Z-windows-x86_64.zip` | Extract, then run `installer.ps1` |
| Bazzite and other read-only systems | `openheadset-control-vX.Y.Z-x86_64.flatpak` | `flatpak install --user openheadset-control-vX.Y.Z-x86_64.flatpak` |
| Debian, Ubuntu | `.deb` package | Install with your package manager |
| Fedora | `.rpm` package | Install with your package manager |
| Other Linux | `openheadset-control-vX.Y.Z-linux-x86_64.tar.gz` | Extract, then run `./installer-linux.sh` |

The Windows app needs Windows App Runtime 2 x64, version 2.6.4.0 or newer:
with a 2.0.x version the interface shows an error and does not start the
service. The interface, daemon and
CLI also require the [Microsoft Visual C++ v14 x64 Redistributable](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist).
If the redistributable is missing, verify the Microsoft signature as shown
below, install it, then run Setup again.
Windows 11 x86-64 has been tested with the headset. The [Microsoft SDK](https://learn.microsoft.com/windows/apps/windows-app-sdk/support)
also covers some Windows 10 releases. Momentum 5 Control still needs
qualification on Windows 10 and ARM64.

If the x64 runtime is missing, download the stable x64 installer from
[Microsoft Learn](https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads).
Verify its signature in the download folder before opening it.

```powershell
Get-AuthenticodeSignature -LiteralPath .\WindowsAppRuntimeInstall-x64.exe |
    Format-List Status, SignerCertificate
```

Adjust the filename to match the download. The status must be `Valid` and
the signer must be Microsoft Corporation. Stop if either differs. Once
the runtime is installed, run Momentum 5 Control setup again.

If an update fails, quit Momentum 5 Control. To restore an earlier version,
use its verified installer and keep a copy of your settings. Older
versions may reject newer settings. See the [versioning policy](VERSIONS.en.md).

## Windows, from source

You need Rust 1.95 or newer (the tested version is pinned in
`rust-toolchain.toml`).

```bash
powershell -ExecutionPolicy Bypass -File scripts\installer.ps1
```

The script installs, without administrator rights, in
`%LOCALAPPDATA%\Programs\momentum-ctl-win`: the **WinUI 3** app
(`momentum-winui.exe`), the service `momentum-daemon.exe` that the app starts
when needed, and `ctl.exe`.

What the script does:

- It takes the executables next to it (release archive) or, without them,
  builds the release version.
- It registers the app at Windows startup (it starts hidden: tray icon only),
  adds “Momentum 5 Control” to the Start menu and starts the app.
- It checks and prepares everything before it stops the installed version. The
  replaced version is kept (`momentum-ctl-win.ancien`) and restored if the new
  app does not start.
- Without Windows App Runtime 2, nothing is changed (`-SansRuntime` installs
  anyway).

To remove everything: `scripts\installer.ps1 -Desinstaller`.

To try the app without installing it:

```bash
cargo run --release --bin momentum-winui
```

A headphones icon appears near the clock (if needed, in the hidden icons, arrow
**^**). With `--page son` (or `scenes`, `batterie`, `audio`, `reglages`,
`apropos`), the window opens on that page. With `--cache`, it starts hidden.
With `--demo`, it shows simulated headphones and sends nothing.

## Linux, from source

You need Rust 1.89 or newer (1.92 for the GNOME app), `dbus` and `pkg-config`;
Qt 6 and Kirigami for the KDE app; GTK 4.14 and libadwaita 1.5 for the GNOME
app. On Bazzite, build inside a distrobox. The package lists are in
[LINUX.md](LINUX.en.md).

```bash
cargo build --release -p momentum-cli -p momentum-daemon -p momentum-kirigami
```
```bash
sh scripts/installer-linux.sh
```

The script installs for the current user, without `sudo`: binaries in
`~/.local/bin`, the logo in the icon theme, “Momentum 5 Control” entries in
the application menu, and the service with its systemd user unit and its D-Bus
activation. A missing file stops the script before any change. Replaced
binaries are kept (`*.ancien`) and restored if a copy fails.

To remove everything: `sh scripts/installer-linux.sh --desinstaller`. Settings,
scenes and history are kept.

For the GNOME app, also build `-p momentum-gtk` before you run the script.
