# Desktop interfaces

[Français](INTERFACES.md)

See the [user guide](GUIDE.en.md) for step-by-step instructions. WinUI 3 on Windows (`momentum-winui`), Qt 6/Kirigami on KDE Plasma (`momentum-kirigami`), and GTK 4/libadwaita on GNOME (`momentum-gtk`) are native clients of `momentum-daemon`, which owns the headset connection. The GNOME client gained quick panel and global shortcuts in 1.7 and most KDE features in 1.8, with the version notice and the sleep timer (`ctl minuterie`) still missing. The headset was tested using the GTK client on Plasma. See [feature parity](PARITE.en.md) for the remaining GNOME desktop checks.

`ctl`, the Plasma widget, KRunner, Windows tray shortcuts and the Decky game-mode extension use the same service. The three desktops share `scenes.txt`, `raccourcis.txt`, `prereglages.txt`, `panneau.txt`, `apparence.txt` and `batterie.csv`.

These screenshots use demo headsets and simulated values.

| Client | Home | Equalizer |
|---|---|---|
| WinUI 3 | ![Windows Home in English](captures/winui-en/winui-accueil-en.png) | ![Windows equalizer in English](captures/winui-en/winui-son-en.png) |
| KDE | ![KDE Plasma Home](captures/kde-home-dark-en.jpg) | ![KDE equalizer](captures/kde-son-sombre.jpg) |
| GNOME | ![GNOME Home](captures/gnome-home-dark-en.jpg) | ![GNOME equalizer](captures/gnome-son-sombre.jpg) |

| Client | Scenes | Settings |
|---|---|---|
| WinUI 3 | ![Windows scene editor in English](captures/winui-en/winui-scenes-en.png) | ![Windows settings in English](captures/winui-en/winui-reglages-en.png) |
| KDE | ![KDE scene editor](captures/kde-scenes-sombre.jpg) | ![KDE settings](captures/kde-reglages-sombre.jpg) |
| GNOME | ![GNOME scene editor](captures/gnome-scenes-sombre.jpg) | ![GNOME settings](captures/gnome-reglages-sombre.jpg) |

The [WinUI demonstration gallery](CAPTURES-WINUI.en.md) includes all seven English pages. The French reference also shows the [Windows quick panel](captures/windows-panneau-sombre.jpg).

- **Home** shows battery, noise modes, ANC ↔ transparency, wind reduction, spatial audio and head tracking, devices paired to the headset, and Multipoint with confirmation. Connect and Disconnect are offered for eligible devices other than this PC.
- **Equalizer** offers equalizer, Speech Clarity or personalized profile mode, eight bands, built-in and user presets, curves, A/B and profile export to Documents. **Scenes** has quick actions and an editor.
- **Settings** offers Smart Pause, pause in transparency, auto-answer, comfort calls, auto-off, battery protection, prompts and volume, headset name and touch controls. Prompt language and audio-mode priority are read-only. `apparence.txt` stores light/dark preference, otherwise the theme follows the system. Under Plasma, the app uses its own Breeze color selection. The quick panel and global shortcuts are configurable.
- **Battery** shows 24 h, 7 day or 30 day history, local `batterie.csv`, CSV export and confirmed clearing. Gaps remain blank. The interface does not infer charging state, battery health or cycles. “Usage” (1.9.0) shows hours connected to this PC and the share of each noise mode.
- **Connection and audio** shows link state, last read times and read-only system audio inspection on Windows or through PipeWire on Linux. PipeWire reports profile, codec and default output. The headset's Multipoint codec remains a separate source. On Windows, “Listen over USB only” removes the headphones from Windows' Bluetooth audio devices (music, calls, playback keys) so the cable is the only output; settings still use Bluetooth. If a BTD 700 USB key is plugged in, its state is shown (link, codec, format, mode, firmware), read only.
- **About** shows model, firmware, hardware revision and a redacted diagnostic with no names, Bluetooth addresses, serial numbers, personal paths or hearing profiles. The diagnostic is shown before it is copied. The report action opens a prefilled GitHub form. Submission is done on GitHub after review. Open the guide and first-run assistant again here.
- **Language** follows the system or the French/English choice in Settings after restart. CLI and diagnostic output stay in French. **Accessibility** checks screen-reader names, keyboard operation and headings in CI, including `scripts/audit-accessibilite-winui.ps1` and `accessibilite_qml`.
- **Demo** (`--demo`) has a persistent simulated-data banner and runs without the service, Bluetooth or changes to user files.

A setting is shown as applied only after the service reads it back. The UI reports refusals. Actual readings determine the number of bands, range and available settings. Unread values appear as unavailable.

## Plasma widget

Add Momentum 5 Control to the panel or desktop from “Add Widgets”. It shows battery, noise mode, ANC ↔ transparency, wind reduction, spatial audio, head tracking, audio profile, quick-panel scenes and a button to open the app. The QML widget uses the `org.openheadset.Control1` D-Bus API and shows read-back state and each request result. A separate Start service action is available. The archive installer installs the widget. With Flatpak, install it separately from the archive:

```bash
kpackagetool6 --type Plasma/Applet --install plasma/org.openheadset.control.plasmoid
```

## Tray icon

- **Left click** opens the quick panel next to the Windows clock or at the KWin position on KDE. It shows battery and chosen noise, slider, profile and scene controls and, since 1.9.0, buttons for the PC media players. Configure it in Settings on Windows or Scenes on KDE. On Windows, Escape closes it.
- **Right click** opens five steps of ANC ↔ transparency, noise mode, wind reduction, spatial audio, Speech Clarity, personalized profile, Equalizer, headset settings, scenes, PC media players and sleep timer (1.9.0), autostart and Quit.
- **Tooltip and color** show headset name, battery and current mode. Blue means ANC, teal adaptive, orange transparency, light grey off, and grey disconnected.
- **Global shortcuts** use the Settings editor or `raccourcis.txt`. For example `scene:Nom = Ctrl+Alt+1`. Defaults are Ctrl+Alt+N for next noise mode, Ctrl+Alt+P for personalized profile or EQ, Ctrl+Alt+M to open the window. KDE uses KGlobalAccel and System Settings can change them.
- **Notifications** come from the service. Low battery fires once below 15% and rearms above 20%. Connection loss and recovery are announced.
- **Single instance**. Starting again shows the existing window. Closing hides it.
- **Service log** is `momentum-daemon.log` in the data folder (on Windows `%LOCALAPPDATA%\momentum-ctl-win`), rotated to `.old.log` above 1 MB. Ordinary `info`, `warn` and `debug` levels omit device names and addresses and redact payloads longer than three bytes. `RUST_LOG=trace` records raw frames with names and addresses. Keep such logs private.

## Equalizer

The eight bands are 90 Hz, 325 Hz, 1.5 kHz, 2.5 kHz, 4.5 kHz, 8 kHz, 13 kHz and 16 kHz. Gains range from −6 to +6 dB. There are bass boost and flatten actions. Every gain is read back, and the window also follows changes made on the phone. Built-in presets such as Rock and Jazz are app-side names for eight gains. Since 1.9.0, “Import a curve…” also accepts an AutoEq or Equalizer APO profile ([guide](GUIDE.en.md)).

## Scenes

A scene applies several settings. “Transport” is maximum ANC and wind reduction. Use the editor or create a scene in `scenes.txt`, which starts with Travail, Transport and Écoute.

```ini
[Transport]
bruit = personnalise
niveau = 0
anti-vent = on
```

Keys include `son` (`egaliseur`, `voix`, `profil`), `spatial`, `bruit` (`adaptatif`, `personnalise`, `arret`), `niveau` (0–100), `anti-vent`, `tactile`, `egaliseur` (preset name) and `basses`. The settings are limited to writes validated on M5. Priority, language and connections are excluded. An inconsistent scene reports the line number. Examples include level without customized noise mode, EQ without `son = egaliseur`, or spatial audio with the personalized profile. Requests run individually in fixed order. The first error stops the scene and reports which settings applied. Apply scenes from the page, tray menu, shortcuts or `ctl scene <nom>`.

Since 1.1, `auto = connexion` applies on each headset connection and `auto = 08:30` applies daily at that time when connected. Since 1.9.0, `auto = application:steam.exe` runs when a program starts and `auto = reseau:Wi-Fi name` when the PC joins that network, with the headset already connected. The program trigger does not work in the Flatpak. Each trigger has one scene. The Automatic list in the editor manages them. The service logs each run and reports partial automatic scenes.

To save settings already read from the headset, enter a name and use “Save the current state as a scene” in WinUI or KDE, or run:

```sh
ctl scene-enregistrer "Écoute démo"
ctl --json scene-enregistrer "Écoute démo" --remplacer
```

This writes local files using known service state. Missing values remain absent. The slider is saved only in customized noise mode. The curve and bass boost are saved only in EQ mode. The curve becomes a preset with the scene name in `prereglages.txt`. An existing name needs `--remplacer` or the replacement checkbox. Unrelated scenes, presets and comments are preserved. Replaced files get `.bak` backups. Inconsistent state or an invalid scene file causes refusal before saving. Any draft in the editor stays available.

## Settings backup and restore

WinUI and KDE provide file pickers for export and preview-before-import. This works without a headset or service. CLI equivalents:

```powershell
ctl reglages exporter mes-reglages.json
ctl reglages importer mes-reglages.json --simulation
ctl reglages importer mes-reglages.json
```

JSON has `version: 1` and a `fichiers` table with exact contents of `scenes.txt`, `prereglages.txt`, `raccourcis.txt`, `panneau.txt` and `apparence.txt`, including comments. A `null` entry leaves the target file alone. Unknown names and versions are rejected. Hearing profiles, device identifiers and other files are outside the backup.

Export refuses an existing destination. Include `batterie.csv` through `--avec-batterie` at export and import or the matching UI option. If import does not opt in, history in a backup is reported and skipped. The commands also support `--json`.

Import validates all text before writing. `--simulation` previews creations and replacements without file changes. Replaced files are stored as `nom.txt.ancien` or `batterie.csv.ancien`. Preserve an existing `.ancien` elsewhere before replacing the same file again. Identical files are not rewritten. Local changes since preview force a new simulation. Import uses temporary files and attempts restoration on error. Changes across files are not atomic.

Shortcut syntax is shared. On KDE, configure them in System Settings > Shortcuts because import does not change KDE configuration. Save drafts before export and restart the UI after import. Limits are 2 MiB per text and 16 MiB for the full JSON.

## Reconnect the headset

When disconnected, “Reconnect the headphones” appears on Home, in the WinUI/Kirigami tray menu and in the Plasma widget. Equivalent CLI commands are `ctl reconnecter` and `ctl --json reconnecter`. Reconnect requires the service and does not fall back to direct RFCOMM.

The service must have remembered a previously validated headset in `casque.txt` as a fingerprint, otherwise it refuses with an explanation. Linux asks BlueZ to connect the existing paired device. On Windows the service asks the audio driver to restore the headphone sound, and keeps trying for up to a minute. If that driver does not know the request, Bluetooth Settings open, where the user selects the headset and chooses Connect. When the headset is controlled but has no active audio output in Windows, the “Connection and audio” page offers “Reconnect the sound”.

The tracked result reports a system request. Wait for the service to show a connected headset and verify the audio output in Connection and audio. On failure or timeout, check Bluetooth Settings before trying again. Once the time is up, nothing is requested again by itself. It changes no pairing, explicit profile, routing or headset settings. The system may activate auto-connectable Bluetooth profiles. On Windows 11 with the Intel audio driver, the “Disconnect” button in Settings cuts the sound, keeps the link and no longer offers “Connect”, with or without this app (observed on 27 December 2026; first failure noted in [W03](ESSAI-SAMSUNG-1.8.0.en.md)). “Reconnect the headphones” then restores the sound without power cycling: 23 seconds in that case, 25 seconds from a fully closed link.

## `ctl` and the service

When `momentum-daemon` is running, whether launched by the frontend or by D-Bus on Linux, `ctl` uses it to share its GAIA connection. Without the service, eligible `ctl` operations connect directly. See the [CLI reference](CTL.en.md).
