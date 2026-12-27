# Feuille de route

[English](ROADMAP.en.md)

Dernière stable : [v1.10.1](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.10.1), 27 décembre 2026 : correction de sécurité sous Linux, retour du son et démarrage avec Windows. La [v1.10.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.10.0) apporte : nouveau nom affiché, mise à jour en un clic, version portable, écoute en USB, scènes par lieu et clé BTD 700 sous Windows, Flatpak fiable sur les systèmes anciens. La [v1.9.1](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.9.1) redessine le panneau rapide de Windows. La [v1.9.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.9.0) apporte la pause en transparence, des fonctions côté PC et des corrections de fiabilité. Les anciens jalons 1.8 et 1.9 décrits plus bas ont été livrés ensemble dans la [v1.8.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.8.0). Les changements figurent dans le [journal des versions](../CHANGELOG.md).

**Essais encore ouverts au 27 décembre 2026.** Reconnexion du son avec un pilote Bluetooth autre qu'Intel, reconnexion physique sous Bazzite, session GNOME, écoute avec Narrateur et Orca et mode jeu Decky ([rapport du candidat 1.8.0](ESSAI-SAMSUNG-1.8.0.md)). S'y ajoutent pour la 1.9.0 le casque sous KDE et GNOME, les lecteurs MPRIS et une scène déclenchée par un changement de réseau ; pour la 1.10.0, une arrivée réelle à un lieu, le son par le câble en écoute USB, et la première mise à jour en un clic.

## Règles qui ne changent pas

- Une commande n'est envoyée au casque qu'après avoir été **capturée** dans
  l'application officielle, puis **validée sur le casque** avec relecture.
  Toute commande nouvelle demande l'accord explicite du mainteneur.
- **Jamais** : mise à jour du micrologiciel, réinitialisation d'usine,
  suppression d'un appairage, installation d'un pack de voix, balayage
  d'identifiants de commande.
- Un réglage relu n'est pas une preuve d'effet audible : un effet sonore est
  écrit comme « entendu » seulement après une écoute, sinon « non vérifié ».
- Un autre casque ou micrologiciel reste en lecture seule tant que chaque
  écriture n'y a pas été vérifiée.

## Où en est le projet

| Domaine | État |
|---|---|
| Protocole du MOMENTUM 5 (micrologiciel 6.21.5) | Toutes les fonctions de Smart Control Plus qui passent par le casque sont lues ; celles qui sont sûres sont validées en écriture ([compatibilité](COMPATIBILITE.md)) |
| Windows 11 (WinUI 3) | Complet, essayé sur le casque |
| KDE Plasma (Kirigami, widget, KRunner) | Complet, essayé sur le casque |
| GNOME (libadwaita) | Mêmes pages et mêmes fonctions que KDE, sauf l'avis de nouvelle version et la minuterie de sommeil ; essayé avec le casque sur un bureau KDE Plasma, pas encore sous GNOME lui-même |
| Ligne de commande, Waybar, Decky | `ctl` complet ; Decky essayé hors du mode jeu |
| Distribution | Installateur Windows, Flatpak, `.deb`, `.rpm`, AUR (non soumis), archive ; publications attestées avec SBOM |

## Ancien jalon 1.8 — Vérifications sur le casque et robustesse

Objectif : prouver sur le matériel ce qui ne l'est pas encore, sans nouvelle
commande.

| Travail | Pourquoi | Comment |
|---|---|---|
| ✅ **Égaliseur après extinction** | Un autre projet observe sur le M5 qu'une courbe réglée par l'application revient après extinction, mais qu'une courbe envoyée par un second appareil peut ne durer que la session | Fait le 07/11/2026 : la courbe écrite depuis le PC survit à l'extinction ([fiche](MOMENTUM5.md#égaliseur-après-extinction-07112026)) |
| ✅ **Longueur du nom du casque** | Une source indique 16 octets sur le M5 ; nous acceptions 32 caractères ASCII | Fait le 07/11/2026 : 16 caractères relus, 17 refusés ; limite ramenée à 16 |
| ✅ **Client GNOME sur un vrai bureau** | Raccourcis globaux (portail `GlobalShortcuts`) et changements de réglage jamais essayés hors démonstration | Fait le 07/11/2026 sur KDE Plasma : réglages changés et relus sur le casque, raccourci accepté puis utilisé. Défaut trouvé et corrigé : le portail exige une entrée de menu nommée d'après l'application (`org.openheadset.ControlGnome.desktop`) |
| **Reconnexion sous Windows** | Extinction/rallumage et veille/reprise réussis sur le Samsung | ✅ Cause trouvée et réparée le 27/12/2026 : le son est rétabli en 25 secondes environ sans rallumer le casque ([détail](INTERFACES.md)) |
| ✅ **État porté / non porté dans KDE et GNOME** | Lu et validé, affiché seulement par WinUI | Fait : ligne « charge · port » de l'accueil, même présentation commune (`home_presentation`) |
| ✅ **Robustesse de la session** | Cas relevés par d'autres projets : connexion sans réponse, notification avant la réponse, code d'erreur inconnu, octets parasites, trame coupée | Fait : tests simulés sur `MockTransport` ; un code d'erreur inconnu est gardé brut et la session reste utilisable. Reste : accusé d'abonnement absent, changement de mode lent |
| ✅ **Comparaison avec des vecteurs publics** | Vérifier nos décodages de trames contre une source indépendante | Fait le 07/11/2026 : les 37 vecteurs de trames et de flux de [jarek102/ohr](https://github.com/jarek102/ohr) sont reproduits sans écart (`examples/comparer_vecteurs.rs`, vecteurs non copiés) |

## Ancien jalon 1.9 — Parité GNOME et confort

Lot logiciel livré dans la 1.8.0. Journal du chantier : [CHANTIER.md](CHANTIER.md).

| Travail | Détail | État |
|---|---|---|
| ✅ **Ce qui manquait au client GNOME** | Saisie des gains en texte, export Equalizer APO, sauvegarde et restauration des réglages, langue, notifications au choix, journal local, contenu du panneau rapide, liste des raccourcis, assistant de premier lancement ([parité](PARITE.md)) | Fait le 15/11/2026, essayé sans écran. Reste : la liste des raccourcis sur un vrai bureau ; l'avis de nouvelle version, à décider |
| ✅ **Dépendances de l'audio spatial expliquées** | Suivi de tête sans audio spatial, profil personnalisé incompatible : l'interface dit pourquoi un réglage est grisé | Fait le 15/11/2026 dans KDE et GNOME (WinUI le faisait déjà) |
| 🟡 **Barres d'état** | Exemples à partir de `ctl barre` | Waybar : module et style prêts à copier, essayés avec Waybar 0.15 ([Linux](LINUX.md#barre-détat-waybar-hyprland-omarchy)). Omarchy : même module, non essayé sur place. Noctalia : rien de fourni, sa documentation n'a pas pu être relue |
| **Écoute au lecteur d'écran** | Narrateur (Windows) et Orca (Linux), par le mainteneur ; défauts traités comme des bogues | À faire |
| **Extension Decky** | Essai dans le vrai mode jeu de Bazzite | À faire |

## Professionnalisation et étude Web

- [Audit du dépôt et plan d'installation](AUDIT-PROFESSIONNALISATION.md).
- [Inventaire FR/EN](TRADUCTIONS.md) et [qualification du candidat 1.8.0](QUALIFICATION-STABLE.md).
- [Étude Web Serial et WASM](ETUDE-WEB.md). Toute phase de mise en œuvre demande l'accord du mainteneur.

## Recherche (chaque commande nouvelle demande un feu vert)

Pistes vues dans des captures ou d'autres projets, **à valider sur le matériel**
avant toute écriture :

| Piste | Source | État ici |
|---|---|---|
| Pause de la musique en transparence (`1800`/`1801`) | Capture Smart Control Plus 1.6.4 sur M5, 04/12/2026 | ✅ Écriture `1800 [00/01]` validée depuis le PC le 04/12/2026 (relue par `1801`) ; dans `ctl`, les trois interfaces et `ctl essais` |
| Mode faible latence (`0817`/`0818`) | Carte de commandes de l'application | `0818` lu ; absent de Smart Control Plus 1.6.4 pour le M5 (04/12/2026), donc aucune écriture capturable |
| Niveau de transparence séparé (`1802`/`1803`) | Modèles intra-auriculaires ; couplage avec `1A03` observé sur M5 par un autre projet | À lire seulement |
| État USB de la clé BTD 700 | Trois projets tiers concordants, par USB HID | Lecture sous Windows (cinq questions, aucune écriture), confirmée sur une clé en 3.11.0 le 26/12/2026. Linux demanderait une règle udev. Le micrologiciel de la clé reste exclu |

## Bloqué, avec la raison

| Fonction | Raison |
|---|---|
| Égaliseur d'après des mesures publiques, export EasyEffects | La forme des filtres du casque (largeur, type) n'est pas documentée ; la licence des mesures est à vérifier |
| Avis « charge terminée » | Le casque n'a jamais envoyé de valeur « fin de charge » (`02` jamais observé) ; l'avis 100 % câble branché en tient lieu |
| Priorité du mode audio (haute résolution, sans perte) | L'application officielle redémarre le casque et reste souvent bloquée ; écriture non exposée |
| Langue des invites | La changer installe un pack de voix (interdit) |
| Widgets Windows 11, Xbox Game Bar, signature des exécutables | Demandent une identité signée (payante) |

## Abandonné

- Soumissions à **Flathub** (refus des soumissions faites par un agent d'IA)
  et à **winget** : abandonnées le 04/11/2026. Les paquets restent publiés sur
  la page Releases ; les fichiers de préparation restent dans `packaging/`.

## Historique

Les étapes de la série 0.x et des versions 1.0 à 1.7, avec leurs décisions :
[historique/ROADMAP-1.x.md](historique/ROADMAP-1.x.md). Plans terminés :
[consolidation](historique/CONSOLIDATION.md),
[réglages (lot 2)](historique/LOT2-REGLAGES.md),
[assistant EQ (lot 3)](historique/LOT3-ASSISTANT-EQ.md),
[scènes et IPC](historique/PLAN-SCENES-IPC.md),
[accueil WinUI](historique/WINUI-ACCUEIL.md),
[Flathub](historique/FLATHUB.md).

| Version | Date | Apport principal |
|---|---|---|
| 1.10.1 | 27/12/2026 | Sécurité sous Linux (zbus) ; Windows : son du casque rétabli sans le rallumer, choix du démarrage gardé |
| 1.10.0 | 26/12/2026 | Nom « Momentum 5 Control » partout ; Windows : mise à jour en un clic, version portable, écoute en USB, scènes par lieu, clé BTD 700 ; Flatpak KDE 6.12 et Ubuntu 24.04 |
| 1.9.1 | 26/12/2026 | Panneau rapide de Windows redessiné |
| 1.9.0 | 26/12/2026 | Pause en transparence ; lecteurs du PC, minuterie, import AutoEq, scènes par programme ou réseau, utilisation ; réglages de bruit confirmés trois fois plus vite ; fiabilité Windows, KDE et GNOME |
| 1.8.0 | 29/11/2026 | Prérequis Windows, activation du Flatpak, parité GNOME et robustesse du service |
| 1.7.0 | 04/11/2026 | GNOME : panneau rapide, raccourcis globaux, paquets ; batterie système sous Windows ; avis 100 % |
| 1.6.0 | 04/11/2026 | Client GNOME complet ; choix du codec sous Linux ; batterie annoncée par le système |
| 1.5.0 | 01/11/2026 | Retour de voix (sidetone) ; module Waybar ; commandes dangereuses refusées avant envoi |
| 1.4.0 | 29/10/2026 | Assistant EQ guidé |
| 1.3.0 | 29/10/2026 | Curseurs, préréglages et comparaison A/B fiabilisés |
| 1.1.0 | 25/10/2026 | Autonomie mesurée, journal local, notifications au choix, scènes automatiques |
| 1.0.0 | 25/10/2026 | Version stable : politique de versions et de sécurité |

Étapes de développement avant la 1.0 :

| Phase | Contenu | État |
|---|---|---|
| 1 | Protocole GAIA V3 pur, `MockTransport`, tests sur captures | ✅ |
| 2 | `probe` : diagnostic Bluetooth en lecture seule | ✅ |
| 3 | Réglages du bruit et de l'audio spatial (`ctl`) | ✅ validé sur M5 |
| 4 | Icône dans la barre système, notifications, reconnexion | ✅ validé sur M5 |
| 5 | Fenêtre d'égaliseur | ✅ validé sur M5 |
| A–D | Fenêtre principale complète : Accueil, Mon son, Réglages, À propos | ✅ validé sur M5 |
| E | Raccourcis clavier globaux, notifications Windows, archive publiée | ✅ validé sur le PC (v0.2.0) |
| F | Expériences sur le casque : volume des invites, nom, connexions | ✅ validé sur M5 (v0.3.0) |
| G | Espace de travail Cargo : cœur, service, outils, interfaces séparés | ✅ (v0.7.0) |
| H | Linux : `ctl` et icône par BlueZ, KDE Plasma sous Wayland | ✅ validé sur M5 (v0.7.0) |
| I | Interface Momentum 5 Control (thèmes, disposition adaptative, démo) | ✅ validé sur M5 (v0.7.0) |
| J | Client natif KDE Qt 6 / Kirigami (Linux), logo, entrées de menu ; client du service, icône de la zone de notification, raccourcis KDE | ✅ essayé sur M5 (v0.8.0) |
| K | Service `momentum-daemon` et API D-Bus, `ctl` client du service (Linux) | ✅ essayé sur M5, lecture et écriture (v0.8.0) |
| L | Logo sous Windows : exécutable, menu Démarrer, notifications, icône d'état | ✅ (v0.8.0) |
| M | Service sous Windows (canal nommé) et client WinUI 3 (`windows-reactor`) | ✅ essayé sur M5 (v0.8.0) |
| N | Fonctions de l'icône Slint reprises par WinUI et KDE, puis retrait de Slint | ✅ essayé sur M5 (v0.8.0) |
| O | Consolidation (revue du 21/10) : demandes suivies, identité du casque, installateurs et publication sûrs, Flatpak, widget Plasma | ✅ essayé sur M5 (v0.9.0) |
| P | KDE : panneau rapide, widget Plasma enrichi (demandes suivies, scènes), icône sur zbus 6 | ✅ essayé sur M5 (v0.9.1) |
| Q | Confort et audio Linux : scène depuis l'état, export et import des réglages, reconnexion par le Bluetooth du système, diagnostic PipeWire, `ctl --json`, complétions et `man`, paquets `.deb` et `.rpm` | ✅ essayé sur M5 sous Bazzite (v0.10.0) |
| R | Sécurité et qualité : service Linux durci, provenance et SBOM des publications, `ctl essais`, tests d'interface, couverture, budget de ressources | ✅ suite d'essais rejouée sur M5 (v0.11.0) |
| S | Client GNOME (GTK 4, libadwaita), première étape : page Accueil, demandes suivies, `--demo` ; parité définie avec le client KDE | 🟡 état du M5 lu (v0.12.0) ; écritures essayées en démonstration |
| T | Distribution : Flatpak construit sans réseau (sources figées), identifiant `io.github.asfax03l.openheadset-control`, permissions revues, migration des réglages ; soumission à Flathub préparée | 🟡 installation, mise à jour, migration et désinstallation essayées sur Bazzite (v0.13.0) ; Flathub non soumis |
| U | Paquets natifs : installateur Windows (Inno Setup, par utilisateur), `.deb` et `.rpm` mis à jour par-dessus la version précédente, `PKGBUILD` (AUR), widget `.plasmoid` ; winget, AUR et KDE Store préparés | 🟡 installateur essayé sur Windows 11 avec le M5 (v0.14.0) ; paquets Linux essayés en conteneurs ; catalogues non soumis |
| V | Intégration au bureau : recherche KRunner (« anc off », « scène Transport »), liste de raccourcis Windows (scènes) et pastille de batterie, extension Decky Loader pour le mode jeu ; tout par l'API du service | 🟡 KRunner essayé sur le M5 (Bazzite) et scènes de la liste de raccourcis sur le M5 (Windows 11), v0.15.0 ; extension Decky essayée hors du mode jeu |
| W | Langues et accueil : interfaces en anglais (choix de la langue), accessibilité (noms lus par les lecteurs d'écran, parcours clavier, contrastes), assistant de premier lancement, rapport de bogue prérempli, guide et FAQ, site GitHub Pages | 🟡 vérifié en CI (UI Automation, KDE hors écran) dans les deux langues (v0.16.0) ; écoute au Narrateur et à Orca à faire |
| X | Version stable : politique de versions (`docs/VERSIONS.md`), politique de sécurité (`SECURITY.md`), avis de nouvelle version désactivé par défaut, décisions écrites sur les points ouverts | ✅ v1.0.0 |
| Y | Fonctions avancées : autonomie mesurée (aussi par mode de réduction de bruit), journal local des événements, notifications au choix (dont « casque allumé sans son »), scènes automatiques (connexion, heure fixe), export pour Equalizer APO | ✅ v1.1.0 ; scènes automatiques essayées sur le M5 (Bazzite) |

