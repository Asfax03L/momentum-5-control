# Service security

[Français](SECURITE.md)

The desktop interfaces send requests through `momentum-daemon`, the sole owner of the headset connection. This document describes the daemon's access and isolation.

## Required access

| Need | Linux | Windows |
|---|---|---|
| Receive frontend requests | D-Bus session bus | Named pipe `\\.\pipe\openheadset-control-<SID>` |
| Reach the headset | System bus (BlueZ) and an RFCOMM channel passed by BlueZ | WinRT Bluetooth API |
| Keep battery history, remembered headset and scenes | `~/.local/share/momentum-ctl-win` | `%LOCALAPPDATA%\momentum-ctl-win` |
| Export a hearing profile | `~/Documents` | User's Documents folder |
| Notifications | Session bus | Windows notifications |
| Scenes tied to a program or a network, only if a scene asks for it (1.9.0) | `/proc` (running programs), system bus (NetworkManager) | Process list, Windows network profiles |
| Scenes tied to a place, only if a scene asks for it (after 1.9.1) | — | Location from Windows, once a minute, with its permission; Windows may use the network to compute it |

The service requires no IP network access or elevated privileges. For these scenes, it compares the observed names with the rules every 20 seconds. It keeps only the matches, in memory, and writes no program or network name to its logs. The full Linux unit hides the rest of the home directory since v0.15.1. See the Ubuntu exception below. The Windows service runs with the current user's ordinary access.

## Linux systemd hardening

`assets/linux/momentum-daemon.service` is used by `installer-linux.sh` and the DEB/RPM packages. Only the executable path differs.

- **Files**: `ProtectSystem=strict` makes the system read-only. `ProtectHome=tmpfs` overlays the home directory. The data directory and `~/Documents` are writable through `BindPaths`. The session bus socket (`%t/bus`) and the executable installed by script are bound as well. The executable is read-only. `ExecStartPre=+` creates the data directory before the sandbox starts. The unit uses `PrivateTmp`, `PrivateDevices` and `UMask=0077`.
- **Audit correction (24 October 2026, A02)**: v0.11.0–v0.15.0 used `ProtectHome=read-only`. It prevented writes while allowing reads. The v0.11.0 release notes incorrectly claimed those files were hidden. v0.15.1 hides them with `ProtectHome=tmpfs`.
- **Network**: `RestrictAddressFamilies=AF_UNIX AF_BLUETOOTH` allows D-Bus and Bluetooth while blocking IP.
- **Privileges**: `NoNewPrivileges`, an empty `CapabilityBoundingSet=`, `RestrictSUIDSGID`, `RestrictNamespaces`, `LockPersonality`, `MemoryDenyWriteExecute` and `RestrictRealtime`.
- **Kernel**: `ProtectKernelTunables`, `ProtectKernelModules`, `ProtectKernelLogs`, `ProtectControlGroups`, `ProtectClock`, `ProtectHostname`, `ProtectProc=invisible` and `ProcSubset=pid`.
- **Running programs**: `ProtectProc=invisible` does not hide them from a user service, according to the CI confinement test (Ubuntu 24.04, systemd 255, 24 December 2026). The service can therefore read the process list, like any program in the session. Scenes tied to a program depend on it, and CI checks that a witness program stays visible.
- **System calls**: `SystemCallArchitectures=native`, `SystemCallFilter=@system-service` excluding `@privileged` and `@resources`.

With systemd 259 on Bazzite (23 October 2026), the static `systemd-analyze --user security` score improved from **9.4 (UNSAFE)** to **1.5 (OK)**. The `service-durci` CI task recalculates it on each PR (limit 2.5) and runs an execution check (A06). The user service starts through its unit and responds on the bus. `scripts/essai-confinement.sh` uses the same settings to verify that a personal file is unreadable and unwritable, that the data directory is readable and writable and Documents is writable, that `/etc` is unwritable, and that both buses are accessible.

The hardened unit was tried with the M5 (6.21.5) on Bazzite. Connection, state read and turning wind reduction off then back on with readback were checked on 23 October 2026 with `ProtectHome=read-only` and on 25 October with `ProtectHome=tmpfs`. On 25 October, the confinement script also verified the file, directory and bus checks listed above.

### Ubuntu 24.04 and later (AppArmor)

Ubuntu restricts user namespaces with `kernel.apparmor_restrict_unprivileged_userns=1`. CI on 25 October 2026 (Ubuntu 24.04, systemd 255) observed two effects:

- Five options prevented the user unit from starting: empty `CapabilityBoundingSet=`, `PrivateDevices`, `ProtectKernelModules`, `ProtectKernelLogs` and `ProtectClock`. Consequently, v0.11.0–v0.15.0 failed to start on Ubuntu, through both archive and DEB. D-Bus activates it via systemd. Earlier tests did not start the unit itself (A06).
- systemd silently skipped filesystem confinement directives including `ProtectSystem`, `ProtectHome` and `PrivateTmp`.

Since v0.15.1, `momentum-daemon-apparmor.conf` drops the five incompatible options. The archive installer adds it when the restriction is active, and the shared Debian/Ubuntu DEB includes it. `NoNewPrivileges`, address family restrictions, syscall filtering, `RestrictNamespaces`, `MemoryDenyWriteExecute` and `LockPersonality` still apply. The service can still read the home directory as a user process on Ubuntu with this restriction. Fedora, Bazzite, Arch and Debian apply the full unit when the restriction is absent.

When full confinement is active, export the hearing profile with `ctl exporter-profil` or the UI to `~/Documents`. The unit permits `~/.local/share/momentum-ctl-win`; using a custom `XDG_DATA_HOME` requires running the service outside systemd. Flatpak uses its own sandbox permissions from `packaging/flatpak`, reviewed in milestone 0.13.

## Windows named pipe and service access

The pipe includes the user's SID and accepts that user only (`D:P(A;;GA;;;<SID>)`). It blocks remote clients via `PIPE_REJECT_REMOTE_CLIENTS` and requires the first instance via `FILE_FLAG_FIRST_PIPE_INSTANCE`. The daemon runs unelevated.

### AppContainer or low integrity study

Milestone 0.11 considered two options. Both still require hardware testing.

| Area | Low integrity | AppContainer |
|---|---|---|
| Launch | Frontend lowers the service token | Container profile and capability list |
| Files | Writes limited to locations labeled low integrity such as `%LOCALAPPDATA%Low`. Move or label the data directory. | Writes limited to the container directory. Move the data directory. |
| Pipe | Medium-integrity clients can connect. Review ACL. | Grant container SID access in ACL. |
| Windows Bluetooth | WinRT access at low integrity is undocumented and needs testing. | `bluetooth` capability needs validation outside MSIX. |
| Notifications | Requires verification | Requires verification |
| Effort | Medium | High unless an MSIX provides the container |

The study proposes waiting for a signing decision. An MSIX could declare an AppContainer and its `bluetooth` capability without custom startup code. Current deployments keep the user-scoped pipe and unelevated service.

## Frontend network access

The daemon does not use the network. WinUI and KDE can check for a newer version when the user enables the setting in `mises-a-jour.txt`, which is off by default. At launch they send a GET to `api.github.com/repos/Asfax03L/momentum-5-control/releases/latest` with `User-Agent: Momentum-5-Control` and no headset data. GitHub receives the IP address. `momentum_core::update_check` accepts a published stable release from this repository and opens its page on request. On Windows, the “Update now” button downloads that release’s installer: exact name and address, with the size and SHA-256 hash announced by GitHub, otherwise nothing runs. It runs with the user’s rights. The hash protects against a damaged or swapped file, not against a compromised GitHub account: the executable is unsigned, and the provenance attestation is checked by hand ([VERIFIER.en.md](VERIFIER.en.md)). Nothing is downloaded or installed without that click. Demo mode and the network-restricted Flatpak do not use this checker.

## Report a vulnerability

Use the private form in the repository's Security tab under “Report a vulnerability”. See the [security policy](../SECURITY.md) for supported versions and response times.
