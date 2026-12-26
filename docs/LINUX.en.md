# Momentum 5 Control on Linux (KDE Plasma and Bazzite)

[Français](LINUX.md)

The CLI, KDE app and service were tried on the MOMENTUM 5 on Bazzite 44, KDE Plasma and Wayland. `ctl` reads through BlueZ. The KDE frontend combines Qt 6, Kirigami, Breeze, tray and shortcuts. The `momentum-daemon` service owns the connection and exposes `org.openheadset.Control1`. The service starts on the first D-Bus request using the user unit `momentum-daemon.service`. The installer removes the old Slint tray (`momentum-tray`, v0.7.0 and older).

KDE uses a native Wayland window, verified by process sockets. Plasma obtains its icon from the matching `.desktop` file. The StatusNotifierItem tray icon reflects noise mode and shows the name, battery and mode. Closing the window hides it, starting again shows the existing window, and enabling autostart uses `momentum-kirigami --cache`. Global shortcuts Ctrl+Alt+N (next noise mode), Ctrl+Alt+P (personalized profile/EQ) and Ctrl+Alt+M (open window) are editable via System Settings > Shortcuts > OpenHeadset Control. Home, EQ, Scenes, Battery, Connection and audio, Settings and About are detailed in [Desktop interfaces](INTERFACES.en.md). `momentum-kirigami --demo` uses a simulated headset without the service.

```bash
systemctl --user status momentum-daemon
```
```bash
busctl --user introspect org.openheadset.Control /org/openheadset/Control
```

### Connection and audio through PipeWire

The page reads `pw-dump -N` on another thread (3 s and 16 MiB limit) when opened, on manual refresh, and every 15 s while visible. It matches BlueZ outputs by the current headset's fingerprint from the service. There is no name matching or address display or persistence. A2DP, HFP/HSP, LE Audio, codec and effective `default.audio.sink` stay unknown when absent. Configured and effective output metadata are distinct.

The page indicates when the headset is not selected by default, uses a call profile, or is missing from the visible graph. Inspection changes no profile, volume or routing. PipeWire describes this PC. The headset's codec and sample rate can refer to another source in Multipoint. A reported codec does not establish active audio or lossless transmission.

An old service without a fingerprint needs a normal upgrade. The frontend will not restart it. If `pw-dump` is missing (`pipewire-bin` on Debian/Ubuntu, `pipewire-utils` on Fedora), or the socket is inaccessible, the page reports this and preserves independently known headset and stream information. It never logs the dump or stderr. Demo does not read PipeWire. [pw-dump](https://docs.pipewire.org/page_man_pw-dump_1.html) · [BlueZ keys](https://docs.pipewire.org/group__spa__keys.html) · [Metadata](https://docs.pipewire.org/page_module_metadata.html)

## Flatpak on Bazzite

Install the released x86-64 bundle for your user. Replace `vX.Y.Z` with the version you downloaded. This works without sudo or a distrobox on Bazzite.

```bash
flatpak install --user openheadset-control-vX.Y.Z-x86_64.flatpak
```

The package includes KDE, the on-demand D-Bus service and `ctl`. The app ID since v0.13.0 is `io.github.asfax03l.openheadset-control`, previously `org.openheadset.Control`.

```bash
flatpak run io.github.asfax03l.openheadset-control
```
```bash
flatpak run --command=ctl io.github.asfax03l.openheadset-control etat
```

### Update the Flatpak

Quitting the app (tray icon menu > Quit) is not enough: the service keeps running the old version. Stop it too, install the new file, then reopen the app:

```bash
flatpak kill io.github.asfax03l.openheadset-control
```
```bash
flatpak install --user --reinstall openheadset-control-vX.Y.Z-x86_64.flatpak
```
```bash
flatpak run io.github.asfax03l.openheadset-control
```

### Flatpak permissions

Sandbox permissions cover Wayland, Bluetooth, BlueZ through the system bus, D-Bus names `org.openheadset.Control` and `org.openheadset.ControlWindow`, tray registration with the unique connection name (no `org.kde.*` ownership since v0.13.0), KDE shortcuts, notifications, PC media players (`org.mpris.MediaPlayer2.*`, playback buttons and timer, since 1.9.0), NetworkManager (system bus, network name for automatic scenes, since 1.9.0), PipeWire `xdg-run/pipewire-0:ro` and Documents. Builds and runtime have no network access. `:ro` applies to the mount path. Operations on the socket can still be bidirectional. The client uses `pw-dump` only, retains the needed fields and exposes no graph names or identifiers. Flatpak has no `--socket=pipewire` permission. CI verifies runtime `pw-dump --help` and the declared permission. Local graph visibility depends on the host. See [Flatpak permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html) and [PipeWire access](https://docs.pipewire.org/page_access.html).

Flatpak stores settings under `~/.var/app/io.github.asfax03l.openheadset-control/`, uses the desktop portal for autostart and edits shortcuts through System Settings. Use only one installation channel because only one service can own `org.openheadset.Control`. Flatpak exports activation under its app ID, and the daemon also owns `org.openheadset.Control`. Host clients such as the widget and a standalone `ctl` find the running daemon. To start it, open the app once or use `flatpak run --command=momentum-daemon io.github.asfax03l.openheadset-control`.

### Migrate settings

Run `packaging/flatpak/migrer-reglages.sh` outside the sandbox before the new app creates defaults, with the application closed. It copies presets, scenes, shortcuts, quick panel, theme, battery history and profile from the old Flatpak under `~/.var/app/org.openheadset.Control/` or the script/native install under `~/.local/share`. Files already present are kept. `--essai` previews the copy. If there are two sources, the script displays their file counts and dates and waits for an explicit `--depuis flatpak` or `--depuis local`.

```bash
curl -fsSLO https://raw.githubusercontent.com/Asfax03L/momentum-5-control/v0.13.0/packaging/flatpak/migrer-reglages.sh
```
```bash
sh migrer-reglages.sh --essai
```
```bash
sh migrer-reglages.sh
```

Alternatively, export settings to Documents from the old installation and import from the Flatpak in Settings or through `ctl reglages exporter` and `ctl reglages importer`. Battery history requires `--avec-batterie`.

### Local Flatpak build

Use `flatpak-builder` and the Flathub KDE 6.11 environment. Locking Cargo sources requires Python 3 and network access. The build itself runs with no network.

```bash
sh packaging/flatpak/sources-cargo.sh
```
```bash
flatpak-builder --user --install --force-clean build-flatpak packaging/flatpak/io.github.asfax03l.openheadset-control.yml
```

See the [Flathub preparation](historique/FLATHUB.md).

## Debian and Fedora packages

The x86-64 packages include the KDE app, the GNOME app (since 1.7.0), the service, CLI and completions, widget, icons and AppStream. DEB builds on Debian 13 and is tested on Debian 13 and Ubuntu 26.04. RPM also builds on Debian 13, so that it requires no exact Qt version, and is tested on Fedora 44/45. The package manager installs Qt 6, Kirigami, KDE style, D-Bus and BlueZ dependencies.

Choose Flatpak on Bazzite. Before switching channels, use the existing channel's uninstall method. Shared D-Bus naming prevents running native, Flatpak and script-installed services together. Package removal retains personal data. Download the package and its `.sha256` from the same release and replace `X.Y.Z` with the version you downloaded.

```sh
paquet=openheadset-control_X.Y.Z-1_amd64.deb
sha256sum -c "$paquet.sha256"
```

Debian 13 or Ubuntu 26.04:

```sh
sudo apt install ./openheadset-control_X.Y.Z-1_amd64.deb
```

Fedora (CI covers 44 and 45):

```sh
sudo dnf install ./openheadset-control-X.Y.Z-1.x86_64.rpm
```

Files install under `/usr`. Package hooks start no service, set no autostart and do not modify home directories. Refresh user units and launch from the menu or run:

```sh
systemctl --user daemon-reload
momentum-kirigami
```

D-Bus starts `/usr/bin/momentum-daemon` on demand. Add the Plasma widget from the desktop. Data remains in `~/.local/share/momentum-ctl-win`.

### Update a package

Install the new file with the same command, then restart the service in your session, without `sudo`:

```sh
systemctl --user daemon-reload
systemctl --user try-restart momentum-daemon.service
```

Then quit the app (KDE: tray icon menu > Quit; GNOME: Ctrl+Q) and open it again. Closing the window is not enough: the old version would stay in memory. If the Plasma widget is shown, log in again to load its new version.

### Remove a package

Removal uses `sudo apt purge openheadset-control` or `sudo dnf remove openheadset-control`. The RPM removal hook uses `rmdir` for empty package directories under `/usr`, leaving local files and services alone.

### Build without host installation

Use Podman or use Docker without the `:z` suffixes.

```sh
podman build -t ohc-deb -f packaging/deb/Containerfile packaging/deb
podman run --rm -v "$PWD:/src:z" ohc-deb sh packaging/linux/construire.sh deb
podman build -t ohc-rpm -f packaging/rpm/Containerfile packaging/rpm
podman run --rm -v "$PWD:/src:z" ohc-rpm sh packaging/linux/construire.sh rpm
```

Use separate checkouts for separate `target/` trees. Artifacts and digests are in `target/paquets/deb/` and `target/paquets/rpm/`. Containerfiles pin cargo-deb and cargo-generate-rpm without adding Rust dependencies to the app. The native-package workflow checks installation, linked libraries, demo Qt/QML loading and removal with dummy data preserved. Both packages must pass before a tagged release includes them and their digests.

## Install with the user script

```bash
cargo build --release -p momentum-cli -p momentum-kirigami -p momentum-daemon
```
```bash
sh scripts/installer-linux.sh
```

The script checks required files before installing without sudo. It copies binaries to `~/.local/bin` with `*.ancien` backups for restoration on copy failure, icon to `~/.local/share/icons/hicolor`, launchers to `~/.local/share/applications`, and installs the widget, user systemd unit and D-Bus activation under `~/.local/share/dbus-1/services`. It removes the old Slint tray. Launch from the menu or use `momentum-kirigami`. Uninstall with `sh scripts/installer-linux.sh --desinstaller`; local settings, scenes and history remain.

Historical tests on MOMENTUM 5 firmware 6.21.5, Bazzite 44, KDE Plasma Wayland:

- 20 October 2026. `ctl etat` read state through the BlueZ client profile without forcing a channel and audio kept playing. Wind reduction was toggled and restored, with readback.
- 21 October 2026. Same checks in Flatpak and through the widget's `Command`.
- 22 October 2026. Numbered requests confirmed application and readback, and the headset was found without a name filter.

## GNOME frontend

`momentum-gtk` uses GTK 4.14+ and libadwaita 1.5+. It offers Home, My sound, Scenes, Settings, Battery, Connection and audio and About. On 4 November 2026 with 1.6.0 and a virtual screen, it displayed actual headset values, including audio and PipeWire codec. On 7 November on a real Plasma desktop on Bazzite, wind reduction and noise mode were read back after changes, and the global quick-panel shortcut worked. See [parity](PARITE.en.md) for limits. The archive script installs the “OpenHeadset Control (GTK)” entry.

```bash
cargo build --release -p momentum-gtk
```

Use `momentum-gtk --demo` for a simulated headset.

## Plasma search (KRunner)

From Plasma search, enter “anc off”, “transparence”, “anc adaptatif”, “anti-vent on”, “scène Transport” (or the scene name), or “batterie”. The service exposes `/runner` (`org.kde.krunner1`) and handles commands with the same refusals as the UI, reported in a notification. The script, DEB, RPM and AUR install `krunner/dbusplugins/openheadset-control-krunner.desktop`. Flatpak cannot export this declaration.

## System battery

Before the settings channel opens, the header can show the BlueZ battery marked “(système)”. This read sends no traffic to the headset. The original Linux report left the Windows counterpart to evaluate. [Versioning policy](VERSIONS.en.md) records its later introduction on Windows in 1.7.

## Bluetooth codec

`ctl codec` lists PipeWire codecs and `ctl codec aac` selects one, which may briefly interrupt audio. This is an explicit PC-side setting with readback. It requires a running service and `pactl`, absent in Flatpak. KDE and GNOME show the list on Connection and audio.

## Status bar (Waybar, Hyprland, Omarchy)

`ctl barre` prints one Waybar `custom` JSON object with state already known to the running service. It neither opens a Bluetooth connection nor starts the service.

| Field | Contents |
|---|---|
| `text` | Battery such as “82 %” or “—” if absent. |
| `percentage` | Numeric battery, missing if absent. |
| `alt` | `adaptatif`, `personnalise`, `arret`, `deconnecte` or `service-arrete`. |
| `tooltip` | Multiline battery, noise, wind, wearing and read details. |
| `class` | `connecte`, noise mode, `faible`, `en-charge`, `deconnecte`, `service-arrete`, `batterie-systeme`. |

### Waybar

Copy `"custom/casque"` from [waybar-module.jsonc](../assets/linux/barres/waybar-module.jsonc) into `~/.config/waybar/config.jsonc` alongside other modules, and add it to a module list such as `"modules-right"`. Copy [waybar-style.css](../assets/linux/barres/waybar-style.css) into `~/.config/waybar/style.css` and restart Waybar. The module shows noise mode icons and opens the window on left click and quick panel on right click. The style highlights low battery and charging and dims a disconnected headset.

Short version without per-mode icons:

```jsonc
// ~/.config/waybar/config.jsonc
"custom/casque": {
  "exec": "ctl barre",
  "return-type": "json",
  "interval": 30,
  "format": "🎧 {}",
  "on-click": "momentum-kirigami"
}
```

With `{icon}`, Waybar 0.15 requires `"format": "{icon} {text}"`. Tests on 15 November 2026 used Waybar 0.15 in virtual Sway on Fedora 44 with headset absent, then fixture output for connected and low battery. The short version was tested 1 November. For Flatpak, use `flatpak run --command=ctl io.github.asfax03l.openheadset-control barre`.

### Omarchy and other bars

Omarchy uses Waybar and the same configuration. Community documentation suggests `omarchy-restart-waybar`. An Omarchy installation test is pending. Other bars can poll the service, for example for text only:

```sh
ctl barre | jq -r .text
```

No Noctalia module ships. Version 5's custom button does not display command output, and the scripted-widget documentation could not be verified on 15 November 2026. Testing a real installation is pending.

## Game mode (Decky Loader)

On Bazzite or Steam Deck game mode, the Decky ZIP shows battery, noise mode, wind reduction and scenes through `ctl --json --service-requis`. It uses the same service and refusals as the UI. See the [Decky guide](../decky/LISEZMOI.md).

## Plasma widget

The Plasma 6 QML widget `plasma/org.openheadset.control.plasmoid` uses `org.kde.plasma.workspace.dbus`. It polls `Snapshot` every 3 s while open, every 2 minutes otherwise, and shortly after events. It sends JSON `Command` requests. `DBusServiceWatcher` watches the service, which can be started on request. State and wind reduction toggle and restoration were tested on Bazzite 44, Plasma 6.7 and M5.

## Build on Bazzite

Use a Fedora distrobox such as `momentum-dev` on the read-only system. Install Rust via `rustup`. The service and CLI need `gcc gcc-c++ pkgconf-pkg-config dbus-devel`. KDE needs `qt6-qtbase-devel qt6-qtdeclarative-devel kf6-kirigami-devel kf6-qqc2-desktop-style`. Fedora 44 matches Bazzite 44's Qt 6.11 and Kirigami 6.31 for this build.

## Transport and service

BlueZ exposes service UUIDs rather than SDP names. `ctl` looks for paired and connected devices named momentum or sennheiser (or `--device`) with the observed M5 GAIA UUID `A2129FF3-081B-4C45-8AFE-469D9C4842EC`. The default BlueZ client profile uses `ConnectProfile` and SDP to pick a GAIA record, channel 11 or 12. `--canal 12` or 11 selects RFCOMM directly. Data is under `~/.local/share/momentum-ctl-win`. See [service security](SECURITE.en.md) for the permissions and confinement of data and `~/Documents`.

## Dual boot pairing

Windows and Linux share an adapter address but keep separate pairing keys. The headset remembers one key per adapter address. Pairing under either OS can affect the other's connection. The French reference records two manual options, re-pairing as an initial check, or sharing the Windows key with BlueZ through a tool such as `bt-dualboot` and editing `/var/lib/bluetooth` with sudo only after the initial check. No pairing change is part of this project test plan. Never share pairing keys or identifiers.

## Historical first-stage read-only test

1. Copy the historical `ctl-linux-x86_64` CI artifact into `~/.local/bin/`, then mark it executable.

   ```bash
   chmod +x ~/.local/bin/ctl
   ```

2. Connect an already paired headset from KDE Bluetooth Settings and check that music plays. Check for the GAIA service without writing to the headset.

   ```bash
   bluetoothctl devices Paired
   ```
   ```bash
   bluetoothctl info XX:XX:XX:XX:XX:XX
   ```

   Look for `a2129ff3-081b-4c45-8afe-469d9c4842ec` in the UUID list. Keep addresses and serial numbers private.

3. Read state. On failure, inspect verbose output locally and try the documented fixed channel.

   ```bash
   ctl etat
   ```
   ```bash
   ctl -v etat
   ```
   ```bash
   ctl -v etat --canal 12
   ```

4. Check whether music continues during and after the read. Record sanitized outputs. Write tests require successful reads and a separately agreed next step.

At this historical stage there was no shared tray or window, selection of the GAIA SDP record by BlueZ was unverified, and channel 12 had worked on Windows. Another program registering the same profile can make BlueZ refuse it and return an error.

### Request Bluetooth reconnection

`ctl reconnecter`, the disconnected Home view, tray and Plasma widget ask the service. It matches the remembered `casque.txt` fingerprint against paired BlueZ objects. `Device1.Connect` may connect auto-connectable profiles. It does not set profile or audio routing. Check Connection and audio afterward. The service does not initiate pairing or scanning. If no headset is remembered, connect it manually from Bluetooth Settings first. Flatpak reuses its existing BlueZ permission.
