<div align="center">

<img src="assets/logo/openheadset.svg" alt="Momentum 5 Control logo" width="120">

# Momentum 5 Control

**Control your Sennheiser MOMENTUM 5 headphones from your PC.**<br>
Noise control, equalizer, scenes and battery on Windows 11 and Linux, without the phone app.

[![CI](https://github.com/Asfax03L/momentum-5-control/actions/workflows/ci.yml/badge.svg)](https://github.com/Asfax03L/momentum-5-control/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/Asfax03L/momentum-5-control?label=release)](https://github.com/Asfax03L/momentum-5-control/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Asfax03L/momentum-5-control/total?label=downloads)](https://github.com/Asfax03L/momentum-5-control/releases)
[![Platforms](https://img.shields.io/badge/platforms-Windows%2011%20%7C%20Linux-informational)](#install)
[![License](https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue)](#license)

**English** · [Français](README.fr.md)

[**Download center**](https://asfax03l.github.io/momentum-5-control/en/download.html) ·
[User guide](docs/GUIDE.en.md) ·
[FAQ](docs/FAQ.en.md) ·
[Website](https://asfax03l.github.io/momentum-5-control/en/) ·
[Discussions](https://github.com/Asfax03L/momentum-5-control/discussions)

</div>

> [!IMPORTANT]
> **Unofficial project, not affiliated with Sennheiser or Sonova.** The protocol
> was reconstructed from public documentation and from captures of the official
> app. Only commands that were captured and then validated on the headphones are
> sent. The app never updates the firmware, never does a factory reset and never
> removes a pairing.

| Windows 11 · WinUI 3 | KDE Plasma · Kirigami | GNOME · libadwaita |
|---|---|---|
| ![Home page on Windows](docs/captures/windows-home-dark-en.jpg) | ![Home page on KDE Plasma](docs/captures/kde-home-dark-en.jpg) | ![Home page on GNOME](docs/captures/gnome-home-dark-en.jpg) |

<sub>Screenshots taken in demo mode (`--demo`: simulated headphones). Every page of
WinUI in English: [demonstration gallery](docs/CAPTURES-WINUI.en.md). [Interface guide](docs/INTERFACES.en.md).</sub>

## Why Momentum 5 Control

- **A native app on each desktop.** WinUI 3 on Windows, Kirigami on KDE Plasma,
  libadwaita on GNOME. One Rust core and one background service behind all of them.
- **You see what the headphones report.** Each setting shows the value read back
  from the headphones, never an assumed one.
- **Private.** No account, no telemetry. Everything stays on your PC. The
  diagnostic you attach to a bug report hides names, addresses and the serial number.
- **Careful by design.** A command is sent only after it was captured in the
  official app and validated on real headphones. Anything else stays read-only.

## Features

| | |
|---|---|
| 🎧 **Noise** | Adaptive, Custom and Off modes, ANC ↔ transparency slider, anti-wind, spatial audio and head tracking |
| 🎚️ **Sound** | 8-band equalizer, bass boost, presets, curve import (AutoEq included) and export, A/B comparison, guided EQ assistant, Speech Clarity, personal sound profile |
| 🎬 **Scenes** | A set of settings applied in one click, by a keyboard shortcut, when the headphones connect, at a fixed time, when a program starts or on a network |
| 🔋 **Battery** | Level, 30-day chart, measured battery life, usage time, “low battery” and “100 % while plugged in” notices |
| 📞 **Calls and comfort** | Smart Pause, pause in transparency, auto-answer, comfort calls, sidetone, voice prompts, auto power-off, battery protection, headphones name |
| 🔗 **Connections** | Devices paired with the headphones, Multipoint, reconnection, Bluetooth codec choice on Linux |
| 🖥️ **Desktop** | Tray icon and quick panel, PC media players and sleep timer, global shortcuts, Plasma widget, KRunner search, Waybar module, Decky plugin for game mode, `ctl` command line |
| 🌍 **Languages** | English and French, in every app |

## Install

Published files use the `openheadset-control` prefix. On Windows, look for **Momentum 5 Control** in the Start menu (**OpenHeadset Control** up to 1.9.1).

Choose your operating system in the [download center](https://asfax03l.github.io/momentum-5-control/en/download.html), or browse all files on the [latest stable release](https://github.com/Asfax03L/momentum-5-control/releases/latest).
Each file comes with a SHA-256 checksum and a provenance attestation. See the [verification guide](docs/VERIFIER.en.md).

| System | File |
|---|---|
| Windows 11 x86-64 | `…-windows-x86_64-installateur.exe` — per-user installer, no administrator rights; needs Windows App Runtime 2 x64 (2.6.4.0 or later) and the Microsoft Visual C++ v14 x64 Redistributable |
| Windows 11 x86-64, no installation | `…-windows-x86_64-portable.zip` — extract and run; Microsoft components included, settings kept in its folder |
| Bazzite and other read-only systems | `…-x86_64.flatpak` — `flatpak install --user …` |
| Debian, Ubuntu | `openheadset-control_…_amd64.deb` |
| Fedora | `openheadset-control-….x86_64.rpm` |
| Other Linux | `…-linux-x86_64.tar.gz`, then `./installer-linux.sh` |

The headphones must be paired with the PC and connected. Your phone can stay
connected at the same time (Multipoint). The executables are not code-signed:
Windows SmartScreen may ask you to confirm.

Step by step, from source, and how to uninstall:
[docs/INSTALLATION.en.md](docs/INSTALLATION.en.md).

## Compatibility

| Headphones | Firmware | Settings |
|---|---|---|
| MOMENTUM 5 Wireless (`M5AEBT`) | 6.21.5 | ✅ Writes validated on the headphones, on Windows 11 and Bazzite 44 |
| MOMENTUM 5, other firmware | — | 🔒 Read-only until verified |
| Other GAIA headphones (MOMENTUM 4, ACCENTUM…) | — | 🔒 Read-only, never tried |

Command by command: [docs/COMPATIBILITE.en.md](docs/COMPATIBILITE.en.md).
Do you own another model or firmware? A
[compatibility report](https://github.com/Asfax03L/momentum-5-control/issues/new/choose)
helps a lot.

## Command line

Most settings are also available from a terminal:

```bash
ctl etat                 # state: battery, noise mode, codec…
ctl mode adaptatif       # noise mode: arret | adaptatif | personnalise
ctl niveau 50            # 0 = max ANC, 50 = neutral, 100 = max transparency
ctl scene Travail        # apply a scene
ctl --json etat          # one JSON object, for scripts
```

The command names are French words. All commands:
[CLI reference](docs/CTL.en.md), or `ctl --help`.

## Documentation

[Documentation index](docs/README.md)

| Topic | English | Français |
|---|---|---|
| Using the app | [Guide](docs/GUIDE.en.md) · [FAQ](docs/FAQ.en.md) | [Guide](docs/GUIDE.md) · [FAQ](docs/FAQ.md) |
| Installation | [INSTALLATION.en.md](docs/INSTALLATION.en.md) | [INSTALLATION.md](docs/INSTALLATION.md) |
| Compatibility | [COMPATIBILITE.en.md](docs/COMPATIBILITE.en.md) | [COMPATIBILITE.md](docs/COMPATIBILITE.md) |
| Contributing | [CONTRIBUTING.md](CONTRIBUTING.md) | [CONTRIBUTING.fr.md](CONTRIBUTING.fr.md) |
| Security | [SECURITY.md](SECURITY.md) · [Security design](docs/SECURITE.en.md) | [SECURITY.fr.md](SECURITY.fr.md) · [SECURITE.md](docs/SECURITE.md) |
| The apps, page by page | [Interface guide](docs/INTERFACES.en.md) | [INTERFACES.md](docs/INTERFACES.md) |
| Linux: Flatpak, packages, service, Waybar | [Linux guide](docs/LINUX.en.md) | [LINUX.md](docs/LINUX.md) |
| Command line | [CLI reference](docs/CTL.en.md) | [CTL.md](docs/CTL.md) |
| Protocol notes for the MOMENTUM 5 | [MOMENTUM 5](docs/MOMENTUM5.en.md) | [MOMENTUM5.md](docs/MOMENTUM5.md) |
| Architecture and developer guide | [Architecture](docs/ARCHITECTURE.en.md) · [Developer guide](docs/DEVELOPPEMENT.en.md) · [Feature parity](docs/PARITE.en.md) | [Architecture](docs/ARCHITECTURE.md) · [Guide développeur](docs/DEVELOPPEMENT.md) · [Parité](docs/PARITE.md) |
| Versioning and release verification | [Versioning](docs/VERSIONS.en.md) · [Verification](docs/VERIFIER.en.md) | [Versions](docs/VERSIONS.md) · [Vérification](docs/VERIFIER.md) |
| Changelog and roadmap | [Roadmap](docs/ROADMAP.en.md) | [CHANGELOG.md](CHANGELOG.md) · [ROADMAP.md](docs/ROADMAP.md) |

The technical guides are available in English and French. French remains the source language for code comments, the historical changelog, and original hardware records. Questions and issues in English are welcome.

## Build from source

You need Rust (the tested version is pinned in `rust-toolchain.toml`).

```bash
# Windows: the WinUI app, in demo mode (no headphones needed)
cargo run --release --bin momentum-winui -- --demo
```

```bash
# Linux: service, command line, KDE app and GNOME app
cargo build --release -p momentum-daemon -p momentum-cli -p momentum-kirigami -p momentum-gtk
```

The Linux apps need Qt 6 with Kirigami (KDE) and GTK 4 with libadwaita (GNOME).
Details: [docs/INSTALLATION.en.md](docs/INSTALLATION.en.md).

## Contributing

Bug reports, compatibility reports and pull requests are welcome, in English or
in French: see [CONTRIBUTING.md](CONTRIBUTING.md). Questions go to
[Discussions](https://github.com/Asfax03L/momentum-5-control/discussions).
Please report a security issue privately: [SECURITY.md](SECURITY.md).

## License

Your choice of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). No
third-party code is copied: everything is reimplemented from documented or
observed facts ([sources](docs/COMPATIBILITE.en.md#sources)).

Sennheiser and MOMENTUM are trademarks of their respective owners. This project
is independent and is not endorsed by them.
