# Audit de professionnalisation

Audit du 28 novembre 2026, sur [main à 40d3518](https://github.com/Asfax03L/momentum-5-control/tree/40d351873e2970b0e521f83b1a585028f4afcce9). Dernière stable publiée le 4 novembre, [v1.7.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.7.0), tag pointant sur `775d6bac2efa`. Le workspace est encore en 1.7.0.

Le clone d'audit était propre et identique à GitHub main. Une copie locale de travail propre sur `lot3-assistant-eq` (`afa8dc6`) est ancêtre de main avec 69 commits de retard, sans commit local divergent. Une copie de consultation propre était détachée sur `0869ca6`, antérieur à v1.7.0. Ces copies sont historiques pour cette mission.

| Périmètre | État initial | Preuve et décision |
|---|---|---|
| Architecture, interfaces publiques et garde-fous | CONFIRMÉ | [Architecture](ARCHITECTURE.md), [interfaces publiques](VERSIONS.md#interfaces-publiques-stables-en-1x), [sécurité](SECURITE.md). Préserver D-Bus, canal nommé, CLI, formats documentés et validation du modèle. |
| Distribution 1.7.0 | CONFIRMÉ | [Release](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.7.0) et métadonnées GitHub observent 18 actifs, soit 9 livrables et leurs SHA-256. Inventaire dans le [rapport](QUALIFICATION-STABLE.md). |
| Windows | PARTIEL | [Installateur Inno](../packaging/windows/openheadset-control.iss), [script de secours](../scripts/installer.ps1), [CI](https://github.com/Asfax03L/momentum-5-control/actions/runs/43824625758). Windows 11 et x86-64 documentés, Windows 10 non qualifié côté application. |
| Linux | PARTIEL | [Construction des paquets](../.github/workflows/paquets-linux.yml), [essai d'installation archive](../scripts/essai-installateur-linux.sh), [soumissions](SOUMISSIONS.md). Vérifier sur bureau les choix KDE/GNOME et les migrations entre canaux. |
| Site | À FAIRE | [Gabarit](../site/modele.html), [construction](../scripts/construire-site.sh), [workflow Pages](../.github/workflows/pages.yml). La navigation Téléchargement va vers la liste générique Releases. |
| Assistant et diagnostic | PARTIEL | [Cœur](../crates/momentum-core/src/assistant.rs), [Guide](GUIDE.md), [PR 88](https://github.com/Asfax03L/momentum-5-control/pull/88). L'assistant existe dans les trois interfaces. Vérifier le bouton réglages Bluetooth et la compréhension de la lecture seule sur bureau. |
| Mise à jour | PARTIEL | [Comparaison de versions](../crates/momentum-core/src/update_check.rs), [parité](PARITE.md). Avis KDE/WinUI existants, invitation à visiter la publication. Décision GNOME ouverte. |
| Vitrine FR/EN | CONFIRMÉ | [PR 89](https://github.com/Asfax03L/momentum-5-control/pull/89) et [inventaire](TRADUCTIONS.md). |
| Documentation technique FR/EN et contrôle | À FAIRE | Cartographie et ordre dans [TRADUCTIONS.md](TRADUCTIONS.md). Réutiliser les conventions et le vérificateur HTML de Pages. |
| Lots 1.8 et 1.9 | PARTIEL | [Comparaison depuis v1.7.0](https://github.com/Asfax03L/momentum-5-control/compare/v1.7.0...40d351873e2970b0e521f83b1a585028f4afcce9), [feuille de route](ROADMAP.md), [journal 1.9](CHANTIER.md). Code fusionné, réserves matérielles ouvertes. |
| Reconnexion Windows, portail GNOME réel et parcours installateurs sur les postes cibles | NON TESTÉ | Scénarios à jouer dans la [qualification](QUALIFICATION-STABLE.md). L'essai GNOME antérieur sous Plasma confirme un raccourci historique et partiel. |
| Nouvelle stable | BLOQUÉ | Qualification du commit candidat et accord final du mainteneur. |
| Dépendances Decky | PARTIEL | [Avis minimatch](https://github.com/advisories/GHSA-g3hv-75wg-m249) sur une dépendance de construction. Mise à niveau ciblée dans la [PR 95](https://github.com/Asfax03L/momentum-5-control/pull/95). |
| Futur client Web | NON TESTÉ | API documentée, découverte du service GAIA du M5 et WASM à démontrer. [Étude, sans mise en œuvre](ETUDE-WEB.md). |

## Écarts depuis la stable

- PR 78–79, présentation du dépôt, limites de l'état porté et nouvelle feuille de route.
- PR 80–82, session plus robuste, vecteurs publics, affichage de port KDE/GNOME, limite de 16 caractères et persistance EQ qualifiées dans le journal du projet, entrée de menu GNOME pour le portail. [PR 80](https://github.com/Asfax03L/momentum-5-control/pull/80) · [PR 81](https://github.com/Asfax03L/momentum-5-control/pull/81) · [PR 82](https://github.com/Asfax03L/momentum-5-control/pull/82)
- PR 83–88, gains texte et export APO, sauvegarde, langue, notifications, journal, panneau, liste des raccourcis, raisons d'indisponibilité, Waybar, assistant GNOME. [Journal détaillé](CHANTIER.md)
- PR 89, README, contribution, sécurité, installation et compatibilité bilingues, captures et retouches GNOME. [PR 89](https://github.com/Asfax03L/momentum-5-control/pull/89)

## Plan d'installation

| Étape du parcours | Friction | Action |
|---|---|---|
| Découvrir et choisir | Guide et accueil renvoient vers des noms de fichiers qui se ressemblent, y compris des intégrations facultatives | Lier le centre bilingue depuis la navigation existante. Choix manuel toujours visible. Système détecté comme indication, x86-64 explicite. |
| Télécharger et vérifier | La liste brute mélange paquets, sommes, SBOM et extensions | Associer chaque choix à un actif de la dernière stable, afficher taille et version, SHA-256 et guide de provenance. Lien GitHub stable utilisable même si l'API échoue. |
| Prérequis Windows | Le tableau annonce Windows 10/11 alors que la preuve matérielle concerne Windows 11. Inno reconnaît la présence d'un Appx `Microsoft.WindowsAppRuntime.2*` et s'arrête sinon | Distinguer la [compatibilité du SDK](https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/support) de celle de l'application. Proposer l'ouverture du [téléchargement officiel](https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/downloads). Si l'installateur lance le runtime, obtenir un consentement distinct et vérifier signature Microsoft, architecture et identité du paquet avant exécution. |
| Installer et réparer Windows | Le script de secours conserve une version précédente, Inno ne présente pas le même scénario de retour arrière. Les deux arrêtent une ancienne icône par nom, Inno accepte un préfixe sans séparateur | Isoler les processus par nom **et** chemin du projet, vérifier Inno + script sur Windows et documenter restauration des binaires via l'ancienne publication si l'installation a échoué. Préserver le dossier de données. |
| Installer Linux | Bazzite, paquets natifs et archive ont des chemins et prérequis différents | Orientez Bazzite vers Flatpak utilisateur. Afficher RPM Fedora, DEB Debian/Ubuntu, archive et méthode Arch documentée. Vérifier service utilisateur, activation D-Bus, sandbox Bluetooth, lanceurs et dépendances KDE/GNOME. |
| Premier lancement et diagnostic | L'appairage système, l'ouverture des réglages et les limitations du modèle prêtent à confusion | Mettre en avant les assistants existants, le mode démo, le registre des modèles et le diagnostic anonymisé. Tester les parcours à partir d'un profil vierge, puis corriger les lacunes constatées. |
| Mettre à jour et désinstaller | Le canal change la méthode et les données peuvent occuper des dossiers distincts | Réinstaller le même type de paquet et utiliser son gestionnaire pour le retrait. Tester les données avec des réglages factices et signaler toute migration explicite. |

Pas de soumission de catalogue dans ce chantier. L'état Flathub, WinGet, AUR et KDE Store est suivi dans [SOUMISSIONS](SOUMISSIONS.md). Un paquet AUR préparé ne constitue pas une publication AUR.

## Organisation

1. Audit, qualification de référence et étude Web dans une PR documentaire.
2. Centre de téléchargement intégré au site dans une PR indépendante.
3. Installateur Windows dans sa propre PR après validation du parcours et du contrôle de signature. Corrections Linux, assistant ou avis de version dans des PR si un défaut est reproduit.
4. Documentation anglaise et contrôle de cohérence. Une PR par ensemble cohérent si le volume gêne la revue. Les corrections de parcours se répercutent dans les deux langues.
5. Corrections de stabilité reproduites, puis qualification du commit candidat. Notes de publication bilingues à préparer dans la PR de version. Le mainteneur renseigne le CHANGELOG selon [AGENTS.md](../AGENTS.md).

## Suivi des propositions

| Proposition | Résultat de préparation | Reste |
|---|---|---|
| [PR 92, Windows](https://github.com/Asfax03L/momentum-5-control/pull/92) | Détection du runtime x64, lien officiel avec consentement, signature contrôlable par l'utilisateur, processus ciblés par dossier. Analyse syntaxique PowerShell et tâche [WinUI](https://github.com/Asfax03L/momentum-5-control/actions/runs/46196039839/job/141137341387) vertes. | Parcours réel avec et sans runtime, restauration et mises à niveau sur profil témoin. |
| [PR 93, centre de téléchargement](https://github.com/Asfax03L/momentum-5-control/pull/93) | Huit pages vérifiées. Tests JavaScript sur actifs et sommes simulés, préversion, URL incorrecte et API indisponible. Edge local a affiché les six paquets et leurs SHA-256 depuis GitHub. | Vérifier le parcours après publication du site. |
| [PR 94, documentation](https://github.com/Asfax03L/momentum-5-control/pull/94) | Versions anglaises de l'architecture, politique de versions, sécurité, ressources, vérification, guide développeur, CLI, interfaces, parité, Linux, feuille de route et catalogues. Guide anglais du protocole M5. Contrôle documentaire exécuté localement. | Les tables détaillées de captures M5 et les archives datées restent dans les sources françaises. |
| [PR 95, dépendance Decky](https://github.com/Asfax03L/momentum-5-control/pull/95) | Version corrigée pour la dépendance transitive de construction. TypeScript et Rollup passent localement, [tâche Linux Decky verte](https://github.com/Asfax03L/momentum-5-control/actions/runs/46196230822/job/141137927221). | Revue de la mise à niveau majeure transitive et du vrai mode jeu. |
| [PR 97, essai à blanc](https://github.com/Asfax03L/momentum-5-control/pull/97) | Noms d'actifs basés sur le workspace et regroupement du lot de qualification. Actionlint et [essai de la branche](https://github.com/Asfax03L/momentum-5-control/actions/runs/46196632770) verts. [Lot Actions](https://github.com/Asfax03L/momentum-5-control/actions/runs/46196632770/artifacts/15284555800) téléchargé, 9 sommes et 9 attestations vérifiées. | Refaire l'essai sur le commit qui sera qualifié. |

Ces PR partent indépendamment de `main`. Le site renvoie aux
guides de la branche principale. Les mises à jour des README Windows et
documentation touchent des sections distinctes. Rejouer la CI et vérifier
les liens sur le SHA intégrant les lots retenus avant la qualification.
