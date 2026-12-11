# Qualification of the 1.8.0 candidate

[Français, including historical records](QUALIFICATION-STABLE.md)

Final release on 29 November 2026: [v1.8.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.8.0). The observations below concern the listed candidate builds.

Integration baseline on 29 November 2026: `174f4d26cb8910473b19b7f3fae0a0b157d453d4`. At that point, before publication, the stable release was 1.7.0. Candidate 1.8.0 combines the former 1.8 and 1.9 milestones using the current public contracts. The 16 printable ASCII character limit for headset names reflects observed MOMENTUM 5 behavior.

## Evidence and current status

| Check | Result |
|---|---|
| Integrated baseline | [CI](https://github.com/Asfax03L/momentum-5-control/actions/runs/46199969065) and [Pages](https://github.com/Asfax03L/momentum-5-control/actions/runs/46199969094) passed. Both download pages returned HTTP 200, listed six system options and pointed to stable 1.7.0. One [Flatpak workflow](https://github.com/Asfax03L/momentum-5-control/actions/runs/46199969042) failed updating the KDE SDK with `Invalid cross-device link`. |
| Exact candidate `b77a00f98c19b360b69c41e85dc7388d2f59797f` | [CI](https://github.com/Asfax03L/momentum-5-control/actions/runs/46200664029), [fuzzing](https://github.com/Asfax03L/momentum-5-control/actions/runs/46200664126), [native Linux packages](https://github.com/Asfax03L/momentum-5-control/actions/runs/46200663985), [Flatpak](https://github.com/Asfax03L/momentum-5-control/actions/runs/46200664006) and the [dry run](https://github.com/Asfax03L/momentum-5-control/actions/runs/46200385328) passed. All nine checksums and attestations matched the exact revision and workflow. |
| Windows physical and isolated checks | Direct 1.6.0 → 1.8.0 upgrade, power cycle, suspend/resume and ANC were checked on Samsung. Reconnect from Windows Settings failed and physical power cycling recovered service. The isolated 1.7.0 → 1.8.0 upgrade and uninstall passed. WinUI did not start the daemon in the clean sandbox and a direct launch restored IPC. |
| Bazzite | Upgrade, uninstall and cold D-Bus activation of the corrected Flatpak were verified in isolated harnesses. Physical Bluetooth reconnect and desktop integrations remain open. |

Follow the [test checklist](ESSAIS-CANDIDAT-1.8.0.en.md) and the [detailed candidate report](ESSAI-SAMSUNG-1.8.0.en.md). Dated historical evidence is preserved in the French report.

## Release gates

- Select the final commit after reviewing gaps. Run the [release workflow](../.github/workflows/release.yml) as a dry run before tagging.
- Inspect every distributed format, its version, inventory, SHA-256, provenance and CI on the exact commit. Follow the [verification guide](VERIFIER.en.md).
- Qualify Windows reconnect without stale state, prevention of write replay after unknown outcomes, data retention during installation and removal, and the native Linux session and portal checks applicable to the release. State any remaining limitations for optional integrations.
- Record test time, build, OS, desktop, model and firmware. Share anonymized observations and use dummy data for destructive operations on test data.
- Obtain maintainer approval before publishing. WEB-02 has a separate approval gate.

## Documentation checks after publication

- [ ] Compare the version and date on the public release with the opening lines of both roadmaps.
- [ ] Follow the published tag link from each language of the candidate report. Preserve the results and commit for each test.
- [ ] Compare platforms in the public download table with both installation guides. For [1.8.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.8.0), Windows 11 x64 was qualified. Windows 10 and ARM64 still need qualification.
