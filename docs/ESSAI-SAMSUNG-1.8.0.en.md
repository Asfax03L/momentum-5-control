# Candidate 1.8.0 test report

[Français, original observations](ESSAI-SAMSUNG-1.8.0.md)

Written on 29 November 2026, before [v1.8.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.8.0) was published.

29 November 2026. Samsung Galaxy Book6 Pro, Windows 11 x64 build 26300. The interface and IPC reported MOMENTUM 5 firmware 6.21.5. Times below are the local times of individual observations.

## Installation and data retention

- Before upgrading, the CLI reported 1.6.0. A historic uninstall entry still showed 1.5.0. The client and daemon were stopped and autostart was off.
- The active data directory was absent. All 20 files from the existing backup were restored and matched by SHA-256 before launch. The original backup and copies of the three fallback binaries were retained. Six preference files and the original 222 battery-history and 98 journal lines were checked after launch.
- Original Windows artifact `15285122845` was built by workflow `46200385328` at `b77a00f98c19b360b69c41e85dc7388d2f59797f`. SHA-256 of the Actions archive is `2723135a78752b2a494f01c6f8c34050c8576528931a2212cc7addead58e4232`.
- SHA-256 of `openheadset-control-v1.8.0-windows-x86_64-installateur.exe` is `49dd7b44e85ba58f959eaf3ce12425340d0d7707b2d1cd5862a36488808212c3`. The SHA, workflow, source reference and GitHub attestation matched. The maintainer handled SmartScreen on the Samsung. The installer returned 0.
- Windows App Runtime 2 x64 was present on the Samsung, including 2.7.0.0. About and CLI reported 1.8.0, all three installed executables matched the artifact and the daemon answered IPC. Autostart remained off. Launch on Windows sign-in was outside this test.

## Windows tests

| Test | Result | Observation |
|---|---|---|
| W01 · Windows App Runtime 2 missing | PASS in silent setup | x64 Windows Sandbox build 26100. Setup returned 1 and left the install directory absent. Microsoft Runtime 2.0.1.0 was installed in the sandbox. Setup then returned 0 and created the shortcut. Interactive refusal remains NOT TESTED. |
| W01 · Visual C++ missing | FAIL on original candidate | Setup returned 0. CLI failed with `0xC0000135`. The three executables import `VCRUNTIME140.dll`, absent from the sandbox system directory. |
| W01 · Corrected installer | PASS for prerequisite and relaunch | With Windows App Runtime present and Visual C++ absent, Setup returned 1, logged the missing dependency and left directory and shortcut absent. After signed Microsoft Visual C++ v14 x64 (14.52.37029.0) was installed, the same attested installer returned 0. The shortcut appeared, CLI reported 1.8.0 and WinUI opened. |
| W01 · WinUI starting the daemon in Sandbox | FAIL | After WinUI opened the daemon and its log were absent. CLI reported service unavailable. Starting the same daemon directly restored IPC protocol version 1, with no headset connected. Cause remains open. |
| W02 · 1.7.0 → 1.8.0 | PASS | Verified installers in Windows Sandbox. The CLI reported both expected versions. SHA-256 of dummy scene and EQ preset matched after upgrade. |
| W03 · Power cycle | PASS | IPC cleared stale state at 11:03:07 and readings returned at 11:03:37, with 70% battery and Custom mode. The exact time from physical button press was outside the measurement. |
| W03 · Suspend/resume | PASS | Kernel-Power 506 at 11:04:50 and 507 at 11:05:23. IPC reconnected with 70% battery and Custom mode. |
| W03 · Reconnect from Windows Settings | FAIL | Disconnect observed at 11:06:34. The maintainer reported that Connect failed. IPC remained disconnected. Physical power cycling recovered readings at 11:08:01. Cause remains open. |
| W04 · Two ANC writes and restoration | PASS | Adaptive, then Off, were read back. Custom was restored, including the original noise settings object, and seen in WinUI. |
| W04 · Write interrupted with unknown outcome and replay check | NOT TESTED | No write was interrupted in a way that yielded an unknown outcome. |
| W05 · Isolated uninstall and reinstall | PASS | Binaries, shortcut, autostart entry and uninstall registration were removed. Reinstall restored 1.8.0 with the two files unchanged. A second uninstall stopped a manually started daemon. |

The [corrected Windows dry run](https://github.com/Asfax03L/momentum-5-control/actions/runs/46253752815) used `e82bfeba94a447b039efcf6dee805805147cb5c6`, artifact `15306814103`. Executable SHA-256 is `23d9a1199d3e7f8427631e743ba09434898e2e45b5405b414431041953729d44`. The archive hash and executable attestation were verified before running it in Sandbox.

The new installer test on [Windows CI](https://github.com/Asfax03L/momentum-5-control/actions/runs/46290343180/job/141432296459) at `835c798` confirms that WinUI starts the daemon, the CLI receives an IPC snapshot and uninstall stops both processes. This test ran after an upgrade on a CI runner. The separate Windows Sandbox startup issue remains open.

## Linux tests

Bazzite 45 x86_64, KDE on Wayland, Flatpak 1.18.4 and KDE runtime 6.11. The existing native 1.7.0 daemon answered IPC and owned its D-Bus name. The MOMENTUM 5 was paired but disconnected during the inventory.

| Test | Result | Observation |
|---|---|---|
| L01 · Flatpak upgrade | PASS | The isolated CLI reported 1.7.0 then 1.8.0. Dummy scene, EQ preset, shortcut and theme files remained byte-identical. |
| L02 · Cold D-Bus activation | FAIL on original candidate. PASS after correction. | The original client's second `Snapshot` preceded acquisition of `org.openheadset.Control`. After acquiring that name before the Flatpak activation name, five cold starts passed with rebuilt native binaries and four with the [corrected Flatpak](https://github.com/Asfax03L/momentum-5-control/actions/runs/46254392083/artifacts/15307835922). |
| L02 · Real Bluetooth reconnect | NOT TESTED | Private bus and no access to BlueZ. |
| L03 · Desktop integrations | NOT TESTED | Plasma widget and KRunner files were present in the usual profile. Loading the candidate integrations was outside the isolated run. |
| L04 · Flatpak removal | PASS | Uninstall preserved all four files. Reinstall left them byte-identical and readable. |
| G01 · GNOME | NOT TESTED | No Fedora Workstation GNOME instance was identified. |

The harness used a dedicated Flatpak user store and session bus with Bubblewrap. The existing system runtime was read-only. The document portal was unavailable without FUSE in the test namespace. The test directory was removed and the native daemon retained the same PID. See the French report for the two verified original Flatpak checksums.

The [Flatpak workflow](https://github.com/Asfax03L/momentum-5-control/actions/runs/46255268255) at `0762576` passed three cold starts and Flathub lint.
