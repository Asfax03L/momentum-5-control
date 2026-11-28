# Resource budget

[Français](RESSOURCES.md)

The service runs continuously and the UI often stays in the tray. CI measures both and fails when a reading exceeds its threshold.

## Method

- Use a **release build** idle for 30 s. No clicks or settings changes.
- Run `momentum-daemon` on a private session bus with no headset. Discovery runs and finds none.
- Run `momentum-kirigami --demo` with `QT_QPA_PLATFORM=offscreen` on the same private bus.
- Run `momentum-winui --demo` with the simulated headset and no service.
- Measure resident memory (`VmRSS` on Linux, working set on Windows) and total CPU time since process start, including startup, in user and system mode.

The commands are `scripts/mesurer-ressources.sh <binaires> [durée]` on Linux and `scripts/mesurer-ressources.ps1 -Binaires <binaires>` on Windows. CI runs them in `ressources` (Fedora 44) and `winui-demarrage` (Windows) and records the table in the run Summary.

## Thresholds

The thresholds are approximately triple the first readings, rounded, to flag substantial increases.

| Process | Memory | CPU time (30 s) |
|---|---|---|
| `momentum-daemon` without headset | 40 MiB | 3 s |
| `momentum-kirigami --demo` | 450 MiB | 15 s |
| `momentum-winui --demo` | 400 MiB | 20 s |

## Measurements

| Date | Version | System | Process | Memory | CPU time |
|---|---|---|---|---|---|
| 23 October 2026 | 0.10.0+ | Bazzite (Fedora 44, Qt 6.11) | `momentum-daemon` without headset | 5.7 MiB | 0.00 s |
| 23 October 2026 | 0.10.0+ | Bazzite (Fedora 44, Qt 6.11) | `momentum-kirigami --demo` | 104 MiB | 0.36 s |
| 23 October 2026 | 0.10.0+ | Fedora 44 CI | `momentum-daemon` without headset | 5.6 MiB | 0.00 s |
| 23 October 2026 | 0.10.0+ | Fedora 44 CI | `momentum-kirigami --demo` | 89 MiB | 0.42 s |
| 23 October 2026 | 0.10.0+ | Windows CI (windows-latest) | `momentum-winui --demo` | 96 MiB | 0.48 s |

WinUI figures come from GitHub's Windows CI VM. The release process records these measurements for each version.
