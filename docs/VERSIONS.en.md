# Versioning policy

[Français](VERSIONS.md)

Starting with **1.0.0**, Momentum 5 Control follows [semantic versioning](https://semver.org/): `MAJOR.MINOR.PATCH`.

- **PATCH** (1.0.1) contains fixes only, with no new features or changes to public interfaces.
- **MINOR** (1.1.0) adds features while keeping existing 1.x uses working.
- **MAJOR** (2.0.0) changes a public interface below in a backward-incompatible way. When possible, the change is announced in `CHANGELOG.md` at least one minor release ahead.

## What 1.0 means

- The write commands exposed by the service and the interfaces are tested on the headset (MOMENTUM 5 with the firmware listed in the README). New UI workflows can be checked in demo mode and CI. The release notes distinguish these checks from listening tests and hardware qualification.
- Files, the command line, and the API listed below are stable throughout 1.x.
- The [roadmap](ROADMAP.en.md) defines the scope. Firmware updates, factory reset, new hearing tests and removal of Bluetooth pairings are outside that scope.

## Public interfaces (stable in 1.x)

1. **Files in the data directory**: `scenes.txt`, `prereglages.txt`, `raccourcis.txt`, `panneau.txt`, `apparence.txt`, `langue.txt`, `mises-a-jour.txt`, `assistant.txt`, `notifications.txt` (1.1), `batterie.csv`, `journal.csv` (1.1), `casque.txt`. Version 1.y reads files written by the same or an earlier 1.x version. A minor release may add keys or settings. Downgrades may be incompatible. Version 1.0 reads files from 0.16 as-is.
2. **Settings backup** (JSON `version: 1`). Version 1.y imports `version: 1` backups made by the same or an earlier 1.x version. As with data files, an older version may reject a newer backup containing a setting such as an automatic scene. An incompatible format would use version 2, with a clear rejection from older versions.
3. **`ctl`**. Command and option names, `--json` output at version `1`, and exit codes are stable. Existing JSON keys keep their name and meaning, and new keys may be added. Exit status is `0` for success, `1` for refusal or cancellation, `2` for an unapplied action or invalid arguments, and `3` for an unknown result. Human-readable output may change.
4. **Service D-Bus API** (Linux). Bus name `org.openheadset.Control`, interface `org.openheadset.Control1` at `/org/openheadset/Control`. Methods `Command`, `Submit`, `Snapshot`, `Scenes`, signal `Event`, properties `Connected`, `Battery`, `Name`. A breaking change would use `Control2`, offered alongside `Control1` for at least one minor release.

## Internal interfaces

GUI layout and text, translations, logs, diagnostic text, `probe` output, the Windows named pipe between the service and clients from the same installation, and internal Rust crates (unpublished on crates.io) may change in any release.

## Presets since 1.3.0

The original `nom = gains` format remains valid. Topologies are stored in comments. A newer version retains curves from older files, then asks for an explicit association with the documented M5 frequencies and current limits before applying a curve. WinUI and KDE can associate it without writing to the headset. An older version may remove the comments on save, which requires associating the presets again in the newer version.

## EQ assistant since 1.4.0

The EQ assistant keeps the preset format and adds no API commands. Initial copies are independent curves saved in `assistant-eq/` and can be imported with the existing flow. Settings export omits them and the app keeps them until the user removes them.

## Sidetone since 1.5.0

The `sidetone` field joins `ctl` JSON output and the service state. The original `ctl etat --json` output keeps its shape. `ctl barre` follows the Waybar `custom` module format and uses that format's versioning conventions.

## System battery and codec since 1.6.0

When the service cannot reach the headset, it also reports the battery level supplied by the system. `ctl barre` displays it with “(système)” and the `batterie-systeme` class. The original `ctl etat --json` output keeps its shape. `ctl codec` reads and changes the PipeWire profile, and its text output is unversioned.

## Since 1.7.0

`notifications.txt` gains the `batterie-pleine` key (default `oui`) for a notification when the headset reports 100% while plugged in. A file without this key keeps its other choices. On Windows, the service can now report the system battery level when the headset is unreachable, as on Linux since 1.6.0. The GNOME client accepts `--panneau` and `--cache`.

## Since 1.10.0

In `scenes.txt`, `auto` also accepts `lieu:LATITUDE,LONGITUDE,RADIUS`. An older version ignores these scenes, and refuses to save a scene or back up the settings while they exist. On Linux they are kept but never triggered.

## Since 1.9.0

`panneau.txt` gains the `lecteurs` key (default `oui`) for the PC media player buttons. A file without this key keeps its other choices. In `scenes.txt`, `auto` also accepts `application:NOM` and `reseau:NOM`. An older version ignores these scenes, and refuses to save a scene or back up the settings while they exist. It also rejects a backup whose `panneau.txt` contains `lecteurs`.

`ctl` gains `pause-transparence`, `media` and `minuterie`, and the `--json` output of settings gains the `pause_transparence` key. After `mode`, `niveau`, `anti-vent`, `nom` and `volume-invites`, `etat` holds only the values read back, as the documentation already stated, and the others are `null`. The `ctl etat --json` output keeps its shape. In text mode, `ctl connexions` and `ctl nom` exit with code `1` when the headphones are absent. `ctl scene` exits with `2` or `3` when the read-back contradicts the request or could not be done. `--device` is also checked while the service is running: an empty name, one shared by several headphones, or one that does not match the connected headphones is rejected.

The D-Bus API keeps its methods, signal and properties. The JSON state and commands gain the pause in transparency setting.

## Headset firmware

New firmware may change a command's behavior. That capability becomes read-only until it passes hardware validation again. This is handled as a patch.

## Maintained releases and security

Only the latest 1.x minor release receives fixes. Security fixes ship as patches. See the [security policy](../SECURITY.md) for reporting and response times.

Releases ship when the required checks pass. New writes require hardware testing. Release notes record software checks and the limits of hardware checks separately.
