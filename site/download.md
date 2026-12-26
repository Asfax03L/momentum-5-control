# Télécharger Momentum 5 Control

Les fichiers publiés portent le préfixe `openheadset-control`. Sous Windows, cherchez **Momentum 5 Control** dans le menu Démarrer (**OpenHeadset Control** jusqu’à la 1.9.1).

Choisissez votre système ci-dessous. Les paquets distribués ciblent les PC x86-64. Les écritures sur le casque sont qualifiées pour le **MOMENTUM 5 Wireless, micrologiciel 6.21.5**. Consultez la [liste de compatibilité](https://github.com/Asfax03L/momentum-5-control/blob/main/docs/COMPATIBILITE.md) pour les autres cas.

[**Dernière publication stable**](https://github.com/Asfax03L/momentum-5-control/releases/latest)

## Choisir un paquet

<ul class="choix-systemes" aria-label="Système">
  <li><a href="#windows" data-systeme="windows">Windows 11 x86-64</a></li>
  <li><a href="#bazzite" data-systeme="bazzite">Bazzite</a></li>
  <li><a href="#fedora" data-systeme="fedora">Fedora</a></li>
  <li><a href="#debian" data-systeme="debian">Debian / Ubuntu</a></li>
  <li><a href="#arch" data-systeme="arch">Arch</a></li>
  <li><a href="#linux" data-systeme="linux">Autre distribution Linux</a></li>
</ul>
<p id="conseil-systeme" hidden role="status"></p>
<p id="etat-publication" role="status"></p>

### Windows 11 x86-64 {#windows}

**Installateur par utilisateur**

Windows App Runtime 2 x64 (2.6.4.0 minimum), redistribuable Visual C++ v14 x64 et Bluetooth. Windows 10 et ARM64 restent à qualifier. Lancez l’installateur, puis ouvrez Momentum 5 Control depuis le menu Démarrer.

<p data-paquet="exe" hidden></p>

**Version portable**

Rien à installer, pas même les composants de Microsoft. Décompressez, puis lancez `momentum-winui.exe`. Les réglages restent dans le dossier `Donnees`.

<p data-paquet="portable" hidden></p>

**Archive Windows**

Alternative. Décompressez l’archive, puis suivez le guide pour utiliser le script fourni. Les mêmes prérequis Windows s’appliquent à l’archive.

<p data-paquet="zip" hidden></p>

### Bazzite {#bazzite}

**Flatpak par utilisateur**

Recommandé sur Bazzite. Installez-le avec `flatpak install --user ./FICHIER.flatpak`. Les dépendances du runtime viennent de Flathub.

<p data-paquet="flatpak" hidden></p>

### Fedora {#fedora}

**Paquet RPM**

Sur Fedora, installez avec `sudo dnf install ./FICHIER.rpm`.

<p data-paquet="rpm" hidden></p>

### Debian / Ubuntu {#debian}

**Paquet DEB**

Sur Debian ou Ubuntu, installez avec `sudo apt install ./FICHIER.deb`.

<p data-paquet="deb" hidden></p>

### Arch {#arch}

Suivez la [méthode Arch documentée](https://github.com/Asfax03L/momentum-5-control/blob/main/docs/SOUMISSIONS.md#aur) si vous souhaitez construire un paquet. Un PKGBUILD existe dans le dépôt. L’archive Linux est également disponible.

### Autre distribution Linux {#linux}

**Archive Linux**

Décompressez l’archive puis suivez les instructions de l’installateur utilisateur. Les dépendances d’interface sont indiquées dans le guide.

<p data-paquet="archive" hidden></p>

- [Guide d’installation détaillé](https://github.com/Asfax03L/momentum-5-control/blob/main/docs/INSTALLATION.md)
- [Vérifier les SHA-256, le SBOM et les attestations de provenance](https://github.com/Asfax03L/momentum-5-control/blob/main/docs/VERIFIER.md)

## Versions expérimentales

La liste complète peut contenir des préversions signalées par GitHub. Pour l’installation courante, utilisez la publication stable.

[Anciennes versions et autres formats](https://github.com/Asfax03L/momentum-5-control/releases)
