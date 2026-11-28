# Catalog submissions

[Français](SOUMISSIONS.md)

**7 November 2026.** The WinGet and Flathub submissions were dropped. Packages remain available from GitHub Releases. This page records the preparations.

As of 1 November 2026 no submission had been sent. AUR and KDE Store require a maintainer account. WinGet needs maintainer acceptance of the [Microsoft CLA](https://cla.opensource.microsoft.com/) and a successful `winget install --manifest`. The [Flathub notes](historique/FLATHUB.md) record the submission rules that prevented the project from proceeding. A catalog submission publishes under the maintainer's account on an external platform and requires explicit maintainer approval.

| Catalog | Prepared files | Verification | Status |
|---|---|---|---|
| **WinGet** (Windows) | `packaging/winget/preparer.ps1` generates version, installer metadata (per-user Inno Setup, `Microsoft.WindowsAppRuntime.2`) and French listing. | `winget validate` passed. | Never submitted. |
| **AUR** (Arch, CachyOS) | `packaging/aur/PKGBUILD`, filled by `packaging/aur/preparer.sh`. | CI covers `makepkg`, `namcap`, install, frontend startup and uninstall. | Unpublished. |
| **KDE Store** (Plasma widget) | `openheadset-control-vX.Y.Z.plasmoid` attached to releases. | CI checks metadata at the archive root. Bazzite tested install, upgrade 0.13 → 0.14 and removal with `kpackagetool6` and a temporary data directory. | Unpublished. |

## winget

Prepare from a GitHub release. The script downloads the installer and hashes it.

```powershell
.\packaging\winget\preparer.ps1 -Version 0.14.0 -Sortie ..\winget-soumission
```
```powershell
winget validate --manifest ..\winget-soumission\a\Asfax03L\OpenHeadsetControl\0.14.0
```

With approval, a submission would be a PR in `microsoft/winget-pkgs` adding `manifests/a/Asfax03L/OpenHeadsetControl/0.14.0`, for example with `wingetcreate submit`. Reviewers install the package in a clean environment, so the installer has to pass without interaction (`/VERYSILENT` with installer type `inno`).

## AUR

```bash
sh packaging/aur/preparer.sh 0.14.0 ../aur-openheadset-control
```

The output contains `PKGBUILD` with the version and archive digest, and `.SRCINFO` when `makepkg` is installed. With approval, publication would require an AUR account and SSH key, then `git clone ssh://aur@aur.archlinux.org/openheadset-control.git`, copying both files and committing and pushing them.

## KDE Store

The standalone widget ships with each release as a `.plasmoid` file, a ZIP with `metadata.json` at its root. Install or upgrade manually:

```bash
kpackagetool6 --type Plasma/Applet --upgrade openheadset-control-v0.14.0.plasmoid || kpackagetool6 --type Plasma/Applet --install openheadset-control-v0.14.0.plasmoid
```

With approval, submit the `.plasmoid` from a store.kde.org account in “Plasma 6 Applets”. It would then appear in “Get New Widgets”.
