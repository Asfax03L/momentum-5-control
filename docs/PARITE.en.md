# Desktop feature parity after the move from Slint

[Français](PARITE.md)

Status as of 24 December 2026 (version 1.9.0). ✅ available · 🟡 partial or different · — unavailable. Desktop clients talk to the service, which owns the headset connection.

## Headset settings

WinUI and KDE share the `momentum_client::Command` API. Most controls are available through `ctl`. The Plasma widget handles quick settings.

| Feature | WinUI | KDE | `ctl` | Plasma widget |
|---|---|---|---|---|
| Noise mode, ANC ↔ transparency, wind reduction | ✅ | ✅ | ✅ | ✅ |
| Spatial audio and head tracking | ✅ | ✅ | ✅ | ✅ |
| 8-band EQ, bass boost and flatten | ✅ | ✅ | ✅ | — |
| Presets, import/export of curves and A/B comparison | ✅ | ✅ | — | — |
| AutoEq or Equalizer APO profile import | ✅ | ✅ | — | — |
| Guided EQ, three groups and restoration | ✅ (1.4) | ✅ (1.4) | — interactive only | — |
| Speech Clarity and personalized profile | ✅ | ✅ | ✅ | 🟡 profile only |
| Smart Pause, auto-answer, comfort calls | ✅ | ✅ | ✅ | — |
| Pause in transparency | ✅ | ✅ | ✅ | — |
| Sidetone off, level 1 or level 2 | ✅ | ✅ | ✅ | — |
| Auto-off and battery protection | ✅ | ✅ | ✅ | — |
| Prompts, prompt volume and headset name | ✅ | ✅ | ✅ | — |
| Touch controls | ✅ | ✅ | ✅ | — |
| Multipoint and paired devices (connect and disconnect) | ✅ | ✅ | ✅ | — |
| Apply scenes | ✅ | ✅ | ✅ | 🟡 quick-panel scenes |
| Export hearing profile (private file) | ✅ | ✅ | ✅ | — |

## Desktop integration

| Feature | WinUI | KDE | Notes |
|---|---|---|---|
| Tray icon and menu | ✅ | ✅ | Shared `momentum_core::tray_menu`. |
| Tray quick panel on click | ✅ | ✅ | Shared `panneau.txt`. KWin positions it under Wayland. |
| Scene editor | ✅ | ✅ | |
| Global shortcuts | ✅ editor | ✅ KGlobalAccel | On KDE, edit them in System Settings. |
| Battery history, 24 h, 7 days, 30 days, export and clear | ✅ | ✅ | Maintained by the service. |
| Connection and audio, readings and timestamps | ✅ | ✅ | |
| Inspect system audio output | ✅ | ✅ | Read-only PipeWire inspection on Linux since 0.10. |
| Bluetooth codec selection | — | ✅ | PC setting through PipeWire, also `ctl codec`. Absent in Flatpak. |
| PC media player buttons in the quick panel | ✅ | ✅ | Windows media sessions, MPRIS on Linux; also `ctl media`. |
| Sleep timer (tray menu) | ✅ | ✅ | Pauses the PC media players; also `ctl minuterie`. |
| Usage: connected time, noise-mode share | ✅ | ✅ | Computed from the battery history and event log. |
| Scenes triggered by a program or a network | ✅ | ✅ | Checked by the service; programs are invisible in Flatpak. |
| Scenes triggered when arriving at a place | ✅ | — | Windows location; no source chosen on Linux. |
| Light and dark theme | ✅ | ✅ | Application-only Breeze colors under Plasma. |
| Autostart at login | ✅ | ✅ | Flatpak uses the desktop portal. |
| Single instance | ✅ | ✅ | |
| Battery and connection notifications | ✅ | ✅ | Emitted by the service. |
| Copy a redacted diagnostic | ✅ | ✅ | |
| Demo (`--demo`) | ✅ | ✅ | Simulated headset, no service. |
| Status bar (`ctl barre`, Waybar) | — | — | Available on Linux outside the frontend. See [Linux](LINUX.en.md). |
| Display request refusals and results | ✅ | ✅ | Request IDs, also in the Plasma widget. |

## GNOME (GTK 4 and libadwaita)

`momentum-gtk` joined in 0.12. It uses the same service, `momentum_core::viewmodel` and request tracking as KDE, the parity reference.

| KDE feature | GNOME status |
|---|---|
| Battery, noise mode, ANC ↔ transparency, wind reduction and spatial audio | ✅ |
| Tracked requests, visible refusal and failure notifications | ✅ |
| Demo (`--demo`), menu entry and single instance | ✅ |
| Head tracking, touch, Multipoint | ✅ |
| Paired devices (connect and disconnect), headset reconnect | ✅ |
| 8-band EQ, bass boost, flatten, presets, A/B, curves, EQ assistant | ✅ |
| Speech Clarity, personalized profile and profile export | ✅ |
| Smart Pause, pause in transparency, auto-answer, comfort calls, sidetone, auto-off, battery protection, prompts, volume and name | ✅ |
| Scene actions, editor and capture, program or network triggers | ✅ |
| Battery history, readings, runtime, usage and export. Connection and audio through PipeWire and codec selection | ✅ |
| PC media players in the quick panel, AutoEq import | ✅ |
| Sleep timer | —. No tray: use `ctl minuterie`. |
| About, diagnostic, bug reporting and background autostart (`--cache`) | ✅ |
| Quick panel: battery, noise mode, ANC slider, main menu, launcher action, `--panneau` and shortcut | ✅ (1.7) |
| Global shortcuts through XDG `GlobalShortcuts`: next noise mode, audio profile, window, panel and scenes | ✅ (1.7). Accepted and used on Plasma on 7 November 2026. Desktop entry renamed in 1.8. GNOME desktop pending. |
| Text entry for EQ gains and Equalizer APO export | ✅ (1.8) |
| Settings backup and restore, language, configurable notifications | ✅ (1.8) |
| Event log read/export/clear and battery history clear | ✅ (1.8). Clear operations exercised in demo only. |
| Quick-panel content, noise mode, slider, personalized profile and up to four scenes | ✅ (1.8). Uses `panneau.txt`. |
| Shortcut list with desktop-assigned keys and an action to open desktop settings | 🟡 (1.8). Keys are edited in desktop settings. Real desktop check pending. |
| Reason for an unavailable control (head tracking, spatial audio or unread value) | ✅ (1.8), also in KDE. |
| First-run assistant, available again from About | ✅ (1.8) |
| New version notification | —. Requires an HTTP client, decision pending. |
| Tray icon | —. GNOME has no standard tray, and the quick panel serves the corresponding role. |

The features have demo coverage. On 4 November 2026 (1.6.0 with a virtual display), the headset supplied real values on Home, Settings, Battery and Connection and audio. On 7 November 2026, the maintainer used the real Bazzite Plasma desktop and verified wind reduction and noise-mode readback and the global quick-panel shortcut. Theme follows GNOME. Headless CI runs `momentum-gtk --demo --essai-interface` using Broadway in job `gnome`.

The archive and user script install it with the “Momentum 5 Control (GTK)” launcher. Since 1.7.0 the DEB and RPM include it. The KDE Flatpak environment lacks libadwaita.

## Packages

| Package | Contents |
|---|---|
| Windows archive | WinUI, daemon, `ctl`, `probe`, `installer.ps1`. |
| Linux archive | KDE, GNOME (`momentum-gtk`), daemon, `ctl`, Plasma widget, KRunner and `installer-linux.sh`. |
| DEB and RPM | KDE, GNOME (since 1.7.0), daemon, `ctl`, Plasma widget and KRunner. |
| Flatpak | KDE, daemon and `ctl`. Install the Plasma widget separately. |
