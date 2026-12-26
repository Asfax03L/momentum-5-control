# Download Momentum 5 Control

Published files use the `openheadset-control` prefix. On Windows, look for **Momentum 5 Control** in the Start menu (**OpenHeadset Control** up to 1.9.1).

Choose your system below. Published packages target x86-64 PCs. Headset writes have been validated for the **MOMENTUM 5 Wireless, firmware 6.21.5**. See the [compatibility table](https://github.com/Asfax03L/momentum-5-control/blob/main/docs/COMPATIBILITE.en.md) for other configurations.

[**Latest stable release**](https://github.com/Asfax03L/momentum-5-control/releases/latest)

## Choose a package

<ul class="choix-systemes" aria-label="System">
  <li><a href="#windows" data-systeme="windows">Windows 11 x86-64</a></li>
  <li><a href="#bazzite" data-systeme="bazzite">Bazzite</a></li>
  <li><a href="#fedora" data-systeme="fedora">Fedora</a></li>
  <li><a href="#debian" data-systeme="debian">Debian / Ubuntu</a></li>
  <li><a href="#arch" data-systeme="arch">Arch</a></li>
  <li><a href="#linux" data-systeme="linux">Other Linux distribution</a></li>
</ul>
<p id="conseil-systeme" hidden role="status"></p>
<p id="etat-publication" role="status"></p>

### Windows 11 x86-64 {#windows}

**Per-user installer**

Windows App Runtime 2 x64 (2.6.4.0 or later), the Visual C++ v14 x64 Redistributable and Bluetooth. Windows 10 and ARM64 still need qualification. Run the installer, then launch Momentum 5 Control from the Start menu.

<p data-paquet="exe" hidden></p>

**Portable version**

Nothing to install, not even the Microsoft components. Extract, then run `momentum-winui.exe`. Settings stay in the `Donnees` folder.

<p data-paquet="portable" hidden></p>

**Windows archive**

Alternative. Extract the archive and follow the guide to run the bundled script. The same Windows prerequisites apply to the archive.

<p data-paquet="zip" hidden></p>

### Bazzite {#bazzite}

**Per-user Flatpak**

Recommended on Bazzite. Install it with `flatpak install --user ./FILE.flatpak`. Runtime dependencies come from Flathub.

<p data-paquet="flatpak" hidden></p>

### Fedora {#fedora}

**RPM package**

On Fedora, install with `sudo dnf install ./FILE.rpm`.

<p data-paquet="rpm" hidden></p>

### Debian / Ubuntu {#debian}

**DEB package**

On Debian or Ubuntu, install with `sudo apt install ./FILE.deb`.

<p data-paquet="deb" hidden></p>

### Arch {#arch}

Follow the [documented Arch method](https://github.com/Asfax03L/momentum-5-control/blob/main/docs/SOUMISSIONS.en.md#aur) to build a package. The repository contains a PKGBUILD. You can also use the Linux archive.

### Other Linux distribution {#linux}

**Linux archive**

Extract the archive and follow the user installer instructions. The guide lists the dependencies required by the graphical apps.

<p data-paquet="archive" hidden></p>

- [Detailed installation guide](https://github.com/Asfax03L/momentum-5-control/blob/main/docs/INSTALLATION.en.md)
- [Verify SHA-256 checksums, the SBOM and build provenance](https://github.com/Asfax03L/momentum-5-control/blob/main/docs/VERIFIER.en.md)

## Experimental versions

The full release list may include releases marked as pre-releases by GitHub. Use the stable release for everyday installation.

[Older versions and other formats](https://github.com/Asfax03L/momentum-5-control/releases)
