# Hardware campaign for the 1.8.0 candidate

[Français](ESSAIS-CANDIDAT-1.8.0.md)

Use the [Actions artifact set](https://github.com/Asfax03L/momentum-5-control/actions/runs/46200385328/artifacts/15285980761) from `b77a00f98c19b360b69c41e85dc7388d2f59797f` and its checksum files. For each case record the test ID, date, SHA, filename, operating system and result (PASS, FAIL or NOT TESTED). Read the model and firmware in About before changing settings. The steps that write settings apply only to the MOMENTUM 5 on 6.21.5. Keep raw records on the workstation. Share only the values needed for the test and omit identifiers and hearing profiles.

## Samsung Galaxy Book6 Pro, Windows 11

1. **W01 — Clean install.** Use a test profile or x64 VM. Verify the installer checksum. With Windows App Runtime 2 x64 absent, check that refusal leaves the installation untouched and that opening Microsoft Learn requires a choice. Install the signed Microsoft runtime, rerun Setup and start the app from the menu. Check that the interface and service both start. For the corrected installer, separately verify the Visual C++ v14 x64 prerequisite and rerun after installing it.
2. **W02 — Upgrade.** In the test profile, install 1.7.0. Create a dummy scene and EQ preset, note the preferences and shortcuts, and back up those files. Close the app, install the candidate over it, then verify launch and data retention. Record whether the runtime was already present.
3. **W03 — Physical reconnect.** With an already paired headset, open the app and record battery and noise mode. Power-cycle the headset and time the return of real readings. Repeat after PC suspend/resume and after Bluetooth disconnect in Windows Settings. If a manual reconnect is needed, distinguish opening Settings, GAIA recovery and audio recovery.
4. **W04 — Ordering and unknown outcomes.** Record the initial noise mode. Request two already qualified modes in quick succession and verify readback. To cover interruption during a write, disconnect in the test profile and check the reported outcome. If the UI reports an unknown outcome, read the setting immediately after reconnecting. Any replayed write or invented value is FAIL. If the unknown outcome was not reached, mark it NOT TESTED. Restore the original mode through the interface.
5. **W05 — Uninstall.** In Settings > Apps uninstall the candidate. Verify launcher removal and retention of test data. Launch again after deliberately reinstalling.

## Bazzite on the desktop PC

1. **L01 — User Flatpak.** Verify the bundle and install 1.7.0 in an isolated session. Create dummy scenes, shortcuts and preferences, then install the candidate with `flatpak install --user ./openheadset-control-v1.8.0-x86_64.flatpak`. Verify the bundled `ctl --version` and data retention. Use one channel at a time because they share the service name.
2. **L02 — D-Bus and reconnect.** Open the Flatpak once to allow activation. Record `busctl --user introspect org.openheadset.Control /org/openheadset/Control` and check that `flatpak run --command=ctl io.github.asfax03l.openheadset-control --service-requis --json etat` sees the headset. Repeat power-off, disconnection and reconnection and confirm that the UI resynchronizes.
3. **L03 — Integrations.** Check the candidate KDE quick panel and separately installed Plasma widget. Test the native package or archive session files on their own for KRunner, on a bus without a competing Flatpak service. Check Waybar and Decky separately where applicable.
4. **L04 — Uninstall.** Uninstall the test Flatpak without the data removal option. Verify that its settings directory survives and that the settings are available after reinstalling.
5. **G01 — Real GNOME session.** Use an isolated Fedora Workstation VM with GNOME Shell and a fresh profile. Install the candidate RPM. Use the GTK app to bind and edit a shortcut through the portal, then check the list, change signal and system settings action. Headset tests remain NOT TESTED without a dedicated Bluetooth adapter. A GTK session under KDE only verifies GTK and the Plasma portal.

## Open checks

See the [candidate test report](ESSAI-SAMSUNG-1.8.0.en.md) for W01–W05, L01–L04 and G01. Tests with Narrator and Orca, Decky in Game Mode, audible comparisons and the final check of actual user data require suitable environments. Add the release date and AppStream entry after selecting the release commit, then rebuild the tagged revision. Candidate AppStream metadata still lists the previous public version.
