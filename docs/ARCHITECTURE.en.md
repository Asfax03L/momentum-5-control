# Momentum 5 Control architecture

[Français](ARCHITECTURE.md)

Since v0.8.0, a Rust service owns the headset connection and native applications talk to the service. The design was selected on 20 October 2026.

## Workspace

| Path | Responsibility |
|---|---|
| `crates/momentum-core/` | GAIA V3 encoding and stream decoding in `src/protocol/`; `Transport`, `MockTransport`, WinRT and BlueZ RFCOMM in `src/transport/`; request/reply and notifications in `client.rs`; device state and validated settings in `device.rs`; common presentation in `viewmodel.rs` and `ui.rs`. Tests use verified ACCENTUM/M4 and M5 fixtures. |
| `crates/momentum-service/` | Worker owns the Bluetooth connection. System notifications, shortcuts, autostart and single-instance support on Windows. |
| `crates/momentum-client/` | `Command`, `Event`, `Snapshot` and transport clients. |
| `crates/momentum-daemon/` | Service entry point. D-Bus on Linux and a named pipe on Windows. |
| `crates/momentum-cli/` | `ctl` for settings and `probe` for read-only diagnostics. |
| `frontends/` | [Native clients](../frontends/README.md) for Windows (WinUI 3), KDE Plasma (Qt 6/Kirigami) and GNOME (GTK 4/libadwaita). |
| `scripts/` | `installer.ps1` and `installer-linux.sh`. |

The service holds the single GAIA connection. Frontends and `ctl` send requests and receive state and events through a shared API. On Windows, blocking WinRT calls run in a dedicated headset thread with an `mpsc` channel instead of Tokio. Discovery, connection and transmission have deadlines of 10 s, 15 s and 5 s respectively.

Every write comes from a capture of the official app and is subsequently tested on the headset. At connection, model (`1206`) and firmware (`1201`) are read. If the model does not start with `M5AEBT` or the firmware differs from 6.21.5, the service and `ctl` use read-only mode and the interface explains why. Supporting another firmware for writes requires validation of each write. The service enforces an allowlist and readback. The core supplies the shared presentation rules.

Readback covers what a command can change. One request takes about 31 ms (M5, Windows, 23 December 2026). Noise mode, the ANC slider and anti-wind read the noise block again (3 requests); when in doubt, the whole state is read (20 requests). The full refresh, every minute, runs in steps so that a request can go in between.

## Native applications and history

In v0.7.0 the Slint tray and KDE app each embedded a worker. They competed for the connection and repeated system integration. In v0.8.0, Linux gained a shared `momentum-client` API, user systemd unit and D-Bus activation, then Windows gained the corresponding user-scoped named pipe (21 October 2026). Slint was retired. The release began shipping both Windows and Linux archives. The Linux installer can run from the archive and the legacy tray was removed by the installers.

- **KDE Plasma** uses Kirigami/Breeze, QML, native Wayland, StatusNotifierItem and DBusMenu (zbus), D-Bus notifications, KGlobalAccel and XDG autostart. A minimal C++ shim fills a cxx-qt gap for the tray icon. The window hides on close. The historical shortcut defaults are Ctrl+Alt+N, P and M. Headset devices, scenes, battery history, redacted diagnostic, `org.openheadset.ControlWindow` single instance, theme and demo are available. PipeWire state comes from `pw-dump` on a separate thread with bounded time and size. The optional `Connected.headset_id` and `Snapshot.headset_id` fields let the client match the headset's fingerprint with BlueZ graph data. The fingerprint is cleared on disconnection.
- **Windows** uses WinUI 3 via `windows-reactor` (0.100 in the original rollout), NavigationView, Mica, toasts, `Shell_NotifyIcon`, `RegisterHotKey`, `raccourcis.txt` and `--cache` for hidden autostart. It starts the service on demand. It supports Home, Equalizer, Settings, About, Scenes, the battery view (24 h, 7 days, 30 days), quick panel, audio output information, theme and demo. Windows App Runtime 2.x is required. The original implementation could build via GNU. Follow the current README and CI for the supported development toolchain.
- **GNOME** joined later. See [parity](PARITE.en.md) and the [interface reference](INTERFACES.en.md) for features and qualification limits.

For current standalone CLI behavior when the service is absent, see [the CLI reference](CTL.en.md). [Versioning policy](VERSIONS.en.md) defines which interfaces are public.

## D-Bus API (Linux)

The session bus name is `org.openheadset.Control`. The interface is `org.openheadset.Control1` on `/org/openheadset/Control`.

| Member | Contract |
|---|---|
| `Submit(s, t) → t` | A JSON `momentum_client::Command` and the connection number observed by the UI (`Snapshot.session`, 0 for current). Returns a request ID. Refused immediately with a D-Bus error if the headset is absent or read-only, or the connection changed. Nothing is sent in those cases. |
| `Command(s)` | Same operation without the ID, retained for scripts. |
| `Snapshot() → s` | JSON `momentum_client::Snapshot`: name, state, EQ, headset information, devices and last incident. |
| `Scenes() → s` | `{"names": [...], "panel": [...]}` with scenes from `scenes.txt` and quick-panel scenes from `panneau.txt`. Used by the Plasma widget. |
| `Event(s)` signal | Each JSON `momentum_client::Event`. Every request ends with one `Done { id, outcome, details }`. An unsuccessful scan yields `NotFound(reason)`. |
| Properties | `Connected` (b), `Battery` (i, -1 if unknown), `Name` (s), with `PropertiesChanged`. |

Results (`momentum_core::request::Outcome`, reviews F01, F03, F06 and F07) include `Applied` after acknowledgement and matching readback, `AlreadySatisfied`, `Acknowledged` for actions confirmed later by notifications such as connecting a device, `Refused`, `NotApplied` when readback differs, `Cancelled` when a request never went out, and `Unknown` when connection was lost after sending. An unknown write is never sent again automatically.

A new `Connected { session }` has a new connection number. The service refuses stale requests and clears the previous EQ, device information and device list. Clients track their own requests with `momentum_client::tracker::Tracker`. Bluetooth addresses of paired devices remain inside the service. The architecture notes originally describe clients identifying them by position and name. Check the current API before adding a client.

Example:

```sh
busctl --user get-property org.openheadset.Control /org/openheadset/Control org.openheadset.Control1 Battery
```

## Named pipe API (Windows)

The pipe `\\.\pipe\openheadset-control-<SID>` is scoped to the current user, requires a first instance and rejects remote clients. Each connection accepts one JSON request (`momentum_client::wire`).

| Request | Response |
|---|---|
| `Snapshot` | Current state and number of the last event. |
| `Events { after }` | Numbered events after `after` (`None` for the current number). `reset` if the UI is too far behind (512 events retained). |
| `Submit { command, session }` | `Submitted { id }` or an `Error` explaining the same refusals as Linux. Outcome in `Done { id, … }`. |
| `Command(…)` | `Ok` or `Error`; retained for compatibility and returns no request ID. |

Frontends poll for events every 150 ms. `momentum_client::Client` exposes the same client interface on both systems.

## System reconnect request

`Command::ReconnectHeadset` is a system action with no GAIA frame. `Submit` assigns an ID and produces one `Done`. The action remains available without an active or writable GAIA session. A dedicated thread and request lock prevent blocking the service or attempting simultaneous reconnections. No request is replayed.

The service reads the remembered fingerprint from `casque.txt`. Without a remembered headset it returns `Refused` without calling the system. Linux inspects cached paired BlueZ devices across adapters (up to 5 s), requires one matching fingerprint, then calls [`org.bluez.Device1.Connect`](https://github.com/bluez/bluez/blob/master/doc/org.bluez.Device.rst) (up to 20 s). The service does not scan, pair, disconnect, set profiles or routing, or introduce another UUID. Failure after the call gives `Unknown` because BlueZ may already have connected a profile, and a client timeout may leave that operation running.

On Windows, the dedicated thread initializes COM in STA and opens [`ms-settings:bluetooth`](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings) with [`ShellExecuteW`](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shellexecutew). The user completes the connection in Settings. Opening Settings does not confirm an audio or GAIA connection.

`Outcome::SystemRequested(message)` records the system action only. Each client displays the message for its own request, even when `Done` precedes `Submitted`. `ctl` waits up to 40 s and returns 0 for a system request performed, 1 for refusal, or 3 for unknown. This result leaves the snapshot derived from actual state. Clients must be updated with the service. An older service visibly refuses the new command.

Coverage includes pure simulated Bluetooth selection, the real `bluer` adapter against fake BlueZ on a private bus in a separate process, fake D-Bus service cases for absence, other clients' results and refusals, and concurrent and early results. The simulated GAIA transport is unaffected. Fixed system error messages avoid disclosing identifiers.
