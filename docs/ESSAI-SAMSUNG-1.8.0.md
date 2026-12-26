# Essai Samsung du candidat 1.8.0

[English](ESSAI-SAMSUNG-1.8.0.en.md)

Document du 29 novembre 2026, écrit avant la publication de la [v1.8.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.8.0).

29 novembre 2026. Samsung Galaxy Book6 Pro, Windows 11 x64, build 26300. MOMENTUM 5, micrologiciel 6.21.5 confirmé par l'interface et l'IPC. Les heures ci-dessous sont les heures locales des observations, sans précision sur l'instant exact des appuis physiques.

## Installation et reprise des données

| Contrôle | Observation |
|---|---|
| Avant | CLI 1.6.0, entrée de désinstallation historique 1.5.0. Aucun client ni daemon actif avant installation. Démarrage automatique désactivé. |
| Sauvegarde | 20 fichiers sur le Bureau, dont préférences et historiques. Le dossier actif `%LOCALAPPDATA%\momentum-ctl-win` était absent. Les 20 fichiers de la sauvegarde ont été copiés puis comparés par SHA-256. La sauvegarde d'origine a été conservée. Une copie complémentaire des trois binaires de repli a été créée. |
| Runtime | Windows App Runtime 2 x64 présent, dont 2.7.0.0. |
| Source | [Artefact Windows 15285122845](https://github.com/Asfax03L/momentum-5-control/actions/runs/46200385328/artifacts/15285122845), workflow 46200385328, commit `b77a00f98c19b360b69c41e85dc7388d2f59797f`. |
| SHA-256 archive Actions | `2723135a78752b2a494f01c6f8c34050c8576528931a2212cc7addead58e4232`. |
| SHA-256 du fichier exécuté | `openheadset-control-v1.8.0-windows-x86_64-installateur.exe` · `49dd7b44e85ba58f959eaf3ce12425340d0d7707b2d1cd5862a36488808212c3`, conforme au fichier de sommes du même run. Attestation GitHub validée pour le dépôt, le workflow `release.yml`, la branche et le SHA. |
| Installation | Retour 0. SmartScreen traité par le mainteneur sur le poste. L'installation s'est faite par-dessus les binaires 1.6.0. |
| Après | Interface À propos et CLI 1.8.0, entrée de désinstallation 1.8.0. Les trois binaires installés sont identiques à ceux de l'archive candidate. Le daemon installé répond via IPC. Démarrage automatique resté désactivé. Un lancement à l'ouverture de session n'a pas été rejoué. |
| Données | 20 sur 20 identiques avant lancement. Thème, assistant, raccourcis, panneau, scènes et préréglages présents et identiques après lancement. Les 222 lignes initiales (en-tête inclus) de l'historique de batterie et les 98 du journal restent présentes après les essais. |

Cette opération est la migration directe **1.6.0 vers 1.8.0 avec restauration préalable de la sauvegarde suite à l'absence du dossier actif**.

## Windows

| Cas | Résultat | Preuve |
|---|---|---|
| W01 · absence de Windows App Runtime 2 | PASS en silencieux | Windows Sandbox x64, build 26100. L'installateur refuse avec le code 1 et laisse le dossier d'installation absent. Après ajout du runtime Microsoft 2.0.1.0, la relance retourne 0 et crée le raccourci. Le refus dans le dialogue interactif reste NON TESTÉ. |
| W01 · premier démarrage sans redistribuable Visual C++ | FAIL sur le candidat d'origine | L'installateur retourne 0, mais `ctl --version` échoue avec `0xC0000135`. Les trois exécutables importent `VCRUNTIME140.dll`, absente du dossier système x64 du bac à sable. |
| W01 · refus sans Visual C++ de l'installateur corrigé | PASS en silencieux | Dans une nouvelle image x64, Windows App Runtime 2.0.1.0 est installé et `VCRUNTIME140.dll` est absente. L'installateur corrigé retourne 1, consigne le prérequis Visual C++ et ne crée ni le dossier d'installation ni le raccourci. |
| W01 · premier démarrage avec les deux prérequis | PASS pour la CLI et la fenêtre WinUI | Après installation dans le bac à sable du redistribuable Microsoft Visual C++ v14 x64 (14.52.37029.0, signature Microsoft validée), la CLI indique 1.8.0, WinUI s'ouvre, le raccourci et l'entrée de démarrage sont présents. Le lancement automatique du daemon par WinUI et sa réponse IPC n'ont pas été observés dans la fenêtre de mesure du bac à sable. |
| W01 · relance de l'installateur corrigé avec les deux prérequis | PASS pour la CLI et la fenêtre WinUI | Dans l'image qui a refusé l'installation, le redistribuable Microsoft s'installe avec le code 0. Le même exécutable attesté retourne 0, installe le raccourci et rapporte `ctl 1.8.0`. WinUI s'ouvre. |
| W01 · lancement du daemon par WinUI dans le bac à sable | FAIL | Après ouverture de WinUI, aucun processus ni journal du daemon, et la CLI retourne « service introuvable ». Le même daemon lancé directement répond au canal IPC, version 1 du protocole, `connecte=false`. La cause du défaut de lancement par WinUI dans le bac à sable reste à établir. |
| W02 · mise à niveau officielle 1.7.0 vers 1.8.0 | PASS | Installateurs officiels vérifiés, exécutés par-dessus dans Windows Sandbox. La CLI indique 1.7.0 puis 1.8.0. La scène et le préréglage EQ factices gardent leurs empreintes SHA-256. |
| W03 · extinction/rallumage | PASS | IPC déconnecté à 11:03:07, état ancien retiré, puis retour des lectures à 11:03:37 après rallumage. 70 %, mode Personnalisé. Les heures n'isolent pas le délai depuis l'appui physique. |
| W03 · veille/reprise | PASS | Événements Windows Kernel-Power 506 à 11:04:50 et 507 à 11:05:23. Après réveil, IPC connecté, 70 %, mode Personnalisé. |
| W03 · Déconnecter/Connecter dans Windows | FAIL | Déconnexion observée à 11:06:34. Le mainteneur a signalé l'échec de « Connecter ». Le service confirmait un état déconnecté malgré la présence des entrées PnP. Cycle physique de récupération, état relu à 11:08:01. Cause non établie. |
| W04 · deux changements et restauration | PASS | CLI : Adaptatif demandé et relu, puis Arrêt demandé et relu, puis Personnalisé restauré. Objet de bruit final identique à celui d'origine et WinUI affiche Personnalisé. |
| W04 · interruption d'une mutation et absence de replay | NON TESTÉ | Aucun résultat inconnu n'a été provoqué pendant une mutation. |
| W05 · désinstallation en profil isolé | PASS | Le désinstalleur retire binaires, raccourci, entrée de démarrage et inscription dans Applications installées. Réinstallation 1.8.0 réussie, scène et préréglage EQ inchangés. Un second passage avec le daemon lancé directement dans le bac à sable a confirmé l'arrêt de ce processus par le désinstalleur. |

Le paquet Inno corrigé et le script ZIP vérifient le prérequis Visual C++ avant toute modification. Le refus a été vérifié sur l'installateur du [nouvel essai à blanc](https://github.com/Asfax03L/momentum-5-control/actions/runs/46253752815), commit `e82bfeba94a447b039efcf6dee805805147cb5c6`, artefact Windows `15306814103`. SHA-256 de l'exécutable `23d9a1199d3e7f8427631e743ba09434898e2e45b5405b414431041953729d44`. L'empreinte de l'archive Actions et l'attestation de l'exécutable ont été vérifiées avant exécution dans le bac à sable.

Le nouveau test de l'installateur en [CI Windows](https://github.com/Asfax03L/momentum-5-control/actions/runs/46290343180/job/141432296459), sur `835c798`, confirme que WinUI démarre le daemon, que la CLI reçoit un état IPC et que la désinstallation arrête les deux processus. Le test a tourné après mise à niveau sur un runner. Le défaut constaté sur l'image Windows Sandbox reste ouvert.

## Linux et GNOME

Le second relevé en lecture seule a confirmé Bazzite 45 x86_64, KDE sur Wayland, Flatpak 1.18.4 et le runtime KDE 6.11. Le client existant indique `ctl 1.7.0`. Son daemon est actif, répond à l'IPC JSON et expose `org.openheadset.Control1`. Le MOMENTUM 5 était appairé mais déconnecté lors du relevé. Le widget Plasma et le fichier de service KRunner sont présents dans le profil.

| Cas | Résultat sur le candidat | Preuve ou limite |
|---|---|---|
| L01 · Flatpak utilisateur et migration | PASS | Dans le banc isolé, `ctl --version` a indiqué 1.7.0 avant la mise à niveau et 1.8.0 après. La scène, le préréglage EQ, le raccourci et la préférence de thème factices ont gardé chacun la même empreinte SHA-256 et sont lisibles dans le Flatpak. |
| L02 · activation et réponse D-Bus | FAIL à froid sur le candidat d'origine. PASS pour le correctif sur bus privé. | Une trace du Flatpak confirme que la seconde requête `Snapshot` précède l'acquisition de `org.openheadset.Control`. Le daemon corrigé expose l'API sous ce nom avant d'enregistrer l'identifiant d'activation Flatpak. Cinq démarrages à froid ont réussi sur Bazzite avec les binaires Linux reconstruits et quatre avec le [Flatpak corrigé](https://github.com/Asfax03L/momentum-5-control/actions/runs/46254392083/artifacts/15307835922). Trois de ces quatre essais Flatpak ont utilisé la procédure automatisée ajoutée à la CI. La session graphique reste à vérifier. |
| L02 · casque et reconnexion physique | NON TESTÉ | Le banc n'avait pas accès au bus système ni à BlueZ. Le casque et la resynchronisation après reconnexion restent à vérifier. |
| L03 · Intégrations | NON TESTÉ | Widget et fichier KRunner repérés. Leur présence ne vérifie ni les commandes ni le chargement du candidat. Waybar et Decky restent à qualifier selon l'environnement. |
| L04 · Désinstallation | PASS | Désinstallation sans suppression des données, application absente de l'installation isolée, puis réinstallation du candidat. Les quatre fichiers factices sont restés identiques et lisibles après réinstallation. |
| G01 · GNOME | NON TESTÉ | KVM présent. Aucun environnement Fedora Workstation avec GNOME n'a été identifié. |

Le [bundle candidat](https://github.com/Asfax03L/momentum-5-control/actions/runs/46200385328/artifacts/15285875900) provient du même commit que l'installateur Windows. SHA-256 des bundles : `68ac237bf77ca5948d1973fcb8cee4b258a76accb8c0598a29be0b53522f9fba` pour 1.7.0 et `f24d08282dcb33fbd6cad69ebba54a53eca754bd4cd2932b9fdfcbb1884fb188` pour 1.8.0.

Le banc utilisait Bubblewrap, un dépôt Flatpak utilisateur et un bus D-Bus dédiés. Le runtime KDE 6.11 déjà installé au niveau système était visible en lecture seule. Le portail de documents était indisponible faute de FUSE dans le banc. Le dossier temporaire a été supprimé après les essais. Le service natif répondait avec le même PID et le profil habituel ne contenait toujours aucune installation du Flatpak.

Le [workflow Flatpak](https://github.com/Asfax03L/momentum-5-control/actions/runs/46255268255) a passé les trois activations à froid et le contrôle Flathub sur `0762576`.

## Décision

Les deux migrations Windows, le contrôle du prérequis Visual C++ et la mise à niveau Flatpak sont vérifiés. **Publication en attente** de la qualification du démarrage du daemon sur une image vierge, de la reconnexion Windows et des essais physiques Bazzite/GNOME. La version publique reste 1.7.0. La décision WEB-02 suit le [rapport WEB-01](https://github.com/Asfax03L/momentum-5-control/blob/web-01-lecture-seule/docs/WEB-01.md).
