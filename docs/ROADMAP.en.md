# Roadmap

[Français](ROADMAP.md)

Latest stable: [v1.10.1](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.10.1), 27 December 2026: security fix on Linux, sound recovery and startup choice on Windows. [v1.10.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.10.0) brings: new displayed name; one-click update, portable version, USB listening, scenes by place and BTD 700 key on Windows; reliable Flatpak on older systems. [v1.9.1](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.9.1) redesigns the Windows quick panel. [v1.9.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.9.0) brings pause in transparency, PC-side features and reliability fixes. The former 1.8 and 1.9 milestones described below shipped together in [v1.8.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.8.0). See the [changelog](../CHANGELOG.md).

**Checks still open on 27 December 2026.** Sound recovery with a Bluetooth driver other than Intel, physical reconnect on Bazzite, a GNOME desktop session, Narrator and Orca listening tests, and Decky in game mode ([1.8.0 candidate report](ESSAI-SAMSUNG-1.8.0.en.md)). For 1.9.0, also the headset on KDE and GNOME, MPRIS players, and a scene triggered by a network change. For 1.10.0, also a real arrival at a place, sound through the cable in USB-only listening, and the first one-click update.

## Qualification rules

- Send a command only after capture from the official app and headset validation with readback. Each new command requires explicit maintainer approval.
- Firmware updates, factory reset, removal of pairing, voice-pack installation and command-ID scans are forbidden.
- Readback establishes the reported value. Report an audible effect only after listening.
- Other models and firmware stay read-only until every supported write has been verified.

## Current state

| Area | Evidence |
|---|---|
| MOMENTUM 5 firmware 6.21.5 | Features that pass through the headset are read. Safe writes are listed in [compatibility](COMPATIBILITE.en.md). |
| Windows 11 and KDE Plasma | WinUI and Kirigami were tested with the headset. KDE also offers the widget and KRunner integration. |
| GNOME | Same pages and features as KDE except the update notice and the sleep timer. Tried with the headset on KDE Plasma. GNOME desktop testing remains. |
| CLI, Waybar and Decky | `ctl` is available. Decky was tested outside game mode. |
| Distribution | Windows installer, Flatpak, DEB, RPM, AUR preparation and archives, with build provenance and SBOM. |

## Former 1.8 milestone: headset checks and session robustness

| Work | Evidence and outstanding checks |
|---|---|
| EQ after headset power-off | Verified on 7 November 2026 that the PC-written curve survived power-off. See the [M5 notes](MOMENTUM5.en.md). |
| Headset name limit | On 7 November 2026, 16 characters read back and 17 rejected. Limit reduced from 32 to 16. |
| GTK client on a real desktop | On Plasma on 7 November 2026, changed settings read back on the headset and a global shortcut worked. The portal required a matching launcher name, `org.openheadset.ControlGnome.desktop`. |
| Windows reconnection | Power cycling and suspend/resume passed on the Samsung. Cause found and fixed on 27 December 2026: the sound is restored in about 25 seconds without power cycling ([details](INTERFACES.en.md)). |
| Wearing status in KDE and GNOME | Shared `home_presentation` now renders the charge and wearing line using the same reading as WinUI. |
| Robustness | `MockTransport` tests cover no response, notification before response, unknown error, stray bytes and truncated frame. An unknown error code is retained and the session stays usable. Missing subscription acknowledgement and slow noise-mode changes are still pending. |
| Public vectors | On 7 November 2026, all 37 frame and stream vectors from [jarek102/ohr](https://github.com/jarek102/ohr) were matched using `examples/comparer_vecteurs.rs`; the vectors were not copied. |

## Former 1.9 milestone: GNOME parity and usability

The software changes shipped in 1.8.0. See the [work log](CHANTIER.md) and [feature parity](PARITE.en.md).

| Work | Evidence and outstanding checks |
|---|---|
| GTK feature parity | EQ text input and Equalizer APO, settings backup and restore, language, notifications, event log, quick panel, shortcut list and first-run assistant implemented and demo-tested by 15 November. The real desktop shortcut list and decision on update notices remain. |
| Unavailable features | Reasons for head tracking without spatial audio, spatial audio unavailable with the personalized profile, and unread values shown in KDE and GNOME. WinUI already did this. |
| Status bars | Waybar module and style tested with Waybar 0.15. Omarchy uses the same module and has not been tested on an installation. No module supplied for Noctalia, whose documentation could not be reviewed. |
| Screen readers | Maintainer test with Narrator and Orca pending. |
| Decky | Test from real Bazzite game mode pending. |

## Research, subject to separate approval

| Topic | Current evidence |
|---|---|
| Pause music in transparency (`1800`/`1801`) | Captured from Smart Control Plus 1.6.4 on M5 (4 December 2026): write `1800 [00/01]`, read `1801`. ✅ PC write validated on 4 December 2026 (read back through `1801`); available in `ctl`, the three interfaces and `ctl essais`. |
| Low-latency mode (`0817`/`0818`) | `0818` read. Not offered for the M5 in Smart Control Plus 1.6.4 (4 December 2026), so no write can be captured. |
| Separate transparency level (`1802`/`1803`) | Seen on in-ear models. A third party observed coupling to `1A03` on M5. Read-only research. |
| BTD 700 USB status | Read on Windows (five queries, no writes), from three concordant third-party HID descriptions; confirmed on a 3.11.0 key on 26 December 2026. Linux would need a udev rule. Key firmware is out of scope. |

## Blocked or dropped

- EQ from public measurements and EasyEffects export need filter shape information and license verification.
- “Charge complete” value `02` has never been observed. The wired 100% notice is used instead.
- Changing audio-mode priority through the official app restarts the headset and often stalls. Writes are not exposed.
- Prompt language changes install voice packs and are forbidden.
- Windows widgets, Xbox Game Bar and executable code signing require a signing identity.
- Flathub and WinGet submissions were dropped on 4 November 2026. See the [catalog notes](SOUMISSIONS.en.md).

## Previous releases

| Version | Date | Highlights |
|---|---|---|
| 1.10.1 | 27 December 2026 | Security fix on Linux (zbus); Windows: headphone sound restored without power cycling, startup choice kept. |
| 1.10.0 | 26 December 2026 | “Momentum 5 Control” name everywhere; Windows: one-click update, portable version, USB listening, scenes by place, BTD 700 key; Flatpak on KDE 6.12 and Ubuntu 24.04. |
| 1.9.1 | 26 December 2026 | Redesigned Windows quick panel. |
| 1.9.0 | 26 December 2026 | Pause in transparency; PC media players, sleep timer, AutoEq import, program and network scenes, usage; noise settings confirmed three times faster; Windows, KDE and GNOME reliability. |
| 1.8.0 | 29 November 2026 | Windows prerequisites, Flatpak activation, GNOME parity and service robustness. |
| 1.7.0 | 4 November 2026 | GNOME quick panel, global shortcuts and packages, Windows system battery, 100% notice. |
| 1.6.0 | 4 November 2026 | GNOME client, Linux codec selection, system battery. |
| 1.5.0 | 1 November 2026 | Sidetone, Waybar module and pre-transmission refusal of unsafe commands. |
| 1.4.0 | 29 October 2026 | Guided EQ assistant. |
| 1.3.0 | 29 October 2026 | Slider, preset and A/B reliability. |
| 1.1.0 | 25 October 2026 | Measured runtime, event log, preference-based notifications and automatic scenes. |
| 1.0.0 | 25 October 2026 | Stable versioning and security policies. |

See the [historical roadmap](historique/ROADMAP-1.x.md) and the [French roadmap](ROADMAP.md#historique) for pre-1.0 stages and links to completed plans.
