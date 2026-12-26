# WEB-01 qualification report

[Français](WEB-01.md)

29 November 2026. Native baseline `174f4d26cb8910473b19b7f3fae0a0b157d453d4`. The prototype is distributed separately. [Build and headset checks](../web-01/README.en.md).

## Build and equivalence

| Check | Result | Evidence |
|---|---|---|
| Core and `wasm32-unknown-unknown` adapter | PASS | Project Rust toolchain, `wasm-bindgen` 0.2.130. Core unchanged. Page module ≈ 36.7 kB (≈ 14.5 kB gzip). |
| Page build | PASS | TypeScript and Vite 8.4.0. Files generated on disk and served over loopback. |
| Adapter Clippy and Rust tests | PASS | Three tests cover fixed reads and partial replies, unsupported identity, and rejection of unsolicited or premature replies. |
| Public framing vectors | PASS | 19 matches each in the native CLI comparator, native adapter and WASM in Node. Zero differences. Four other kinds of vectors are outside that comparison. The contributor guide lists the file and digest. |
| Dependencies | PASS | `cargo deny` passed advisory, license, bans and sources checks. npm reported zero vulnerabilities for the build dependency graph. |
| Native applications | PASS for software tests | Native manifests, sources and workflows are unchanged on WEB-01. The Web app uses a standalone Cargo workspace. [Baseline CI](https://github.com/Asfax03L/momentum-5-control/actions/runs/46199969065) |

## Browsers

| Browser and environment | Software result | Physical MOMENTUM 5 |
|---|---|---|
| Edge 158.0.4370.45 on Windows, isolated headless profile | PASS. Web Serial, secure loopback and inter-tab lock available. An injected port covered fragmented replies, permission denied and end of stream. Three reads matched expectations and the simulated port closed after stream locks were released. | NOT TESTED. Includes the Bluetooth chooser, RFCOMM service and comparison with native values. |
| Vivaldi 8.3.4191.47 on Samsung | INCONCLUSIVE. The isolated headless profile yielded no usable DOM result. | NOT TESTED |
| Chrome on Samsung, if present | NOT TESTED | NOT TESTED |
| Native Edge, Chrome or Vivaldi on Bazzite | NOT TESTED | NOT TESTED |
| Chromium browsers from Flatpak on Bazzite | NOT TESTED | NOT TESTED |
| macOS, other browsers and mobile | NOT TESTED | NOT TESTED outside the priority scope |

Real headset power-off, standby, tab closure, daemon ownership of the port and physical contention between two tabs remain open. The simulated disconnect injected an end-of-stream event.

Four files from `127.0.0.1:4173` matched the local production build byte for byte. The Samsung native reference was MOMENTUM 5, firmware 6.21.5, battery 70%. The native daemon was still active at the last check. The physical test requires confirmed port release and selection of the headset in Edge.

## Security and privacy

The send path is restricted to three documented Sennheiser GET requests with empty payloads and fixed IDs. The chooser filter and `getInfo()` require the GAIA service. The adapter identifies the headset before reading battery level. Diagnostics omit device names, addresses, serial numbers, profiles and frames. The browser never instructs the daemon to stop.

Edge observed four resource URLs, all within the local origin. The CSP limits scripts, styles and connections to that origin and permits the WASM module. The app has no persistent storage. Browser background traffic was outside this check.

## Decision

**NO-GO for WEB-02.** Open the custom service on the real M5, compare all three values with the native client, confirm port release, then cover contention and recovery on Samsung and Bazzite. WEB-02 requires separate maintainer approval.
