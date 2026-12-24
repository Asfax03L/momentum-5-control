# OpenHeadset Control 1.8.0 · brouillon / draft

[Français](#français) · [English](#english)

Brouillon du 29 novembre 2026, écrit avant la publication de la [v1.8.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.8.0). Draft written before v1.8.0 was published.

## Français

### En bref

OpenHeadset Control 1.8.0 améliore la gestion des réponses incomplètes du casque et la reprise de l’état après une interruption. L’état porté ou non porté et l’explication des réglages indisponibles sont intégrés aux clients KDE et GNOME. GNOME reçoit l’assistant de premier lancement, la saisie texte de l’égaliseur, l’export Equalizer APO et la sauvegarde des réglages. Sur le MOMENTUM 5, l’application borne le nom à 16 caractères ASCII imprimables conformément aux essais.

### À faire après la mise à jour

1. Garder le canal d’installation actuel. Fermer l’application avant la mise à jour. Sous Windows 11 x64, vérifier Windows App Runtime 2 et le redistribuable Microsoft Visual C++ v14 x64 si l’installateur les demande.
2. Lancer l’application après la mise à jour et vérifier les scènes, les préréglages et l’historique. Sous GNOME, modifier les touches depuis les réglages du bureau lorsqu’ils sont ouverts par le portail.
3. Les commandes historiques et les formats de données publics restent compatibles. Les sauvegardes JSON et les réponses publiques restent en version 1.

### Télécharger et vérifier

Le [centre de téléchargement](https://asfax03l.github.io/momentum-5-control/download.html) donne le choix du système. Les formats prévus sont l’installateur et le ZIP Windows, l’archive Linux, le Flatpak, les paquets DEB et RPM, les extensions Plasma et Decky et l’inventaire CycloneDX. Vérifier les sommes SHA-256 et les attestations d’origine à l’aide du [guide de vérification](VERIFIER.md). Les noms définitifs dépendront des fichiers attachés au tag validé.

### Compatibilité et limites

Les écritures qualifiées concernent le MOMENTUM 5 Wireless en 6.21.5. Consulter la [matrice de compatibilité](COMPATIBILITE.md) pour les autres configurations. Le démarrage du daemon dans Windows Sandbox et la reconnexion Windows après une déconnexion manuelle sont à qualifier avant la publication. Les essais matériels restants figurent dans la PR de qualification. [PR #98](https://github.com/Asfax03L/momentum-5-control/pull/98)

**Statut** · Brouillon à revoir contre le SHA retenu, les preuves et l’inventaire des artefacts avant d’alimenter les notes publiques. 1.7.0 reste la dernière stable.

## English

### Highlights

OpenHeadset Control 1.8.0 handles incomplete headset replies and recovers state after interruptions more reliably. KDE and GNOME show wearing state and explain unavailable settings. GNOME gains the first-run assistant, text entry for EQ, Equalizer APO export and settings backup. The app limits MOMENTUM 5 names to 16 printable ASCII characters, as observed in testing.

### After updating

1. Keep your current installation channel. Close the app before updating. On Windows 11 x64, check Windows App Runtime 2 and the Microsoft Visual C++ v14 x64 Redistributable if Setup prompts for them.
2. Launch the app after updating and check your scenes, presets and history. On GNOME, edit shortcut keys in the desktop settings opened by the portal.
3. Existing commands and public data formats remain compatible. JSON backups and public responses remain at version 1.

### Download and verify

Choose your system in the [download center](https://asfax03l.github.io/momentum-5-control/en/download.html). Planned formats include the Windows installer and ZIP, Linux archive, Flatpak, DEB and RPM packages, Plasma and Decky add-ons, and the CycloneDX inventory. Verify SHA-256 checksums and provenance attestations using the [verification guide](VERIFIER.en.md). Final filenames depend on the assets attached to the approved tag.

### Compatibility and limitations

Qualified writes apply to the MOMENTUM 5 Wireless on 6.21.5. See the [compatibility matrix](COMPATIBILITE.en.md) for other configurations. Daemon startup in Windows Sandbox and reconnect after a manual disconnect in Windows remain release checks. The qualification PR tracks remaining physical tests. [PR #98](https://github.com/Asfax03L/momentum-5-control/pull/98)

**Status** · Review this draft against the selected SHA, the evidence and the artifact list before writing the public release notes. 1.7.0 remains the latest stable release.
