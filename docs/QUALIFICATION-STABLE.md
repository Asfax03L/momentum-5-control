# Qualification du candidat 1.8.0

[English](QUALIFICATION-STABLE.en.md)

Publication finale du 29 novembre 2026 : [v1.8.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.8.0). Les observations ci-dessous portent sur les candidats indiqués.

Référence d'intégration du 29 novembre 2026, `174f4d26cb8910473b19b7f3fae0a0b157d453d4`, après fusion des PR 92 à 97. À cette date, avant publication, la stable était la 1.7.0. Le candidat mineur 1.8.0 regroupe les fonctions des anciens jalons 1.8 et 1.9 sans changement des contrats publics relevés. La limite de nom à 16 caractères ASCII correspond à la capacité relevée sur le M5 et figure dans les notes.

### Qualification sur le candidat 1.8.0

Le commit de construction est `b77a00f98c19b360b69c41e85dc7388d2f59797f`. Rejouer la [campagne guidée](ESSAIS-CANDIDAT-1.8.0.md) sur les fichiers du [lot Actions](https://github.com/Asfax03L/momentum-5-control/actions/runs/46200385328/artifacts/15285980761).

| Résultat | Référence | Preuve |
|---|---|---|
| PASS | main intégré | [CI](https://github.com/Asfax03L/momentum-5-control/actions/runs/46199969065) et [Pages](https://github.com/Asfax03L/momentum-5-control/actions/runs/46199969094). Les deux pages HTTP 200 affichent six sélecteurs et le script pointe sur la stable v1.7.0. |
| FAIL | main intégré | [Flatpak](https://github.com/Asfax03L/momentum-5-control/actions/runs/46199969042) échoue à la mise à jour du SDK KDE avec `Invalid cross-device link`. |
| PASS | Windows local, main intégré | Test `autostart_round_trip_in_a_test_key` réussi hors sandbox. Clé dédiée absente avant et après l'exécution. |
| PASS | candidat exact | [CI](https://github.com/Asfax03L/momentum-5-control/actions/runs/46200664029), [fuzzing](https://github.com/Asfax03L/momentum-5-control/actions/runs/46200664126), [paquets Linux](https://github.com/Asfax03L/momentum-5-control/actions/runs/46200663985), [Flatpak](https://github.com/Asfax03L/momentum-5-control/actions/runs/46200664006), [construction à blanc](https://github.com/Asfax03L/momentum-5-control/actions/runs/46200385328). |
| PASS | lot candidat exact | Neuf livrables et neuf fichiers de sommes téléchargés. Les neuf SHA-256 correspondent. Les neuf attestations ont été vérifiées avec le workflow `release.yml`, la référence `refs/heads/qualification-1.8.0` et le SHA exact du candidat. |
| PASS | versions et inventaire | Les huit crates du workspace, l'installateur Windows, le paquet Decky et les métadonnées du widget indiquent 1.8.0. Les paquets DEB et RPM portent 1.8.0-1 et ont été installés en CI. L'archive CycloneDX contient huit SBOM. |
| PARTIEL / FAIL | Matériel Samsung | La migration directe 1.6.0 → 1.8.0, l'extinction/rallumage, la reprise de veille et les modifications ANC ont été observées. La reconnexion demandée via Windows a échoué puis a été rétablie par un cycle physique. [Rapport Samsung](ESSAI-SAMSUNG-1.8.0.md). |
| PARTIEL | Environnements isolés | Mise à niveau 1.7.0 → 1.8.0 et désinstallation vérifiées sous Windows Sandbox. Migration, désinstallation et activation D-Bus du Flatpak corrigé vérifiées dans des bancs Bazzite isolés. Le démarrage du daemon par WinUI, la reconnexion du casque sous Bazzite et les intégrations graphiques restent à qualifier. [Rapport d'essais](ESSAI-SAMSUNG-1.8.0.md). |

### Preuves historiques (28 novembre)

| Résultat | Environnement | Contrôle et preuve |
|---|---|---|
| PASS | GitHub CI, commit de référence | [CI 43824625758](https://github.com/Asfax03L/momentum-5-control/actions/runs/43824625758). Toutes les tâches terminées avec succès, dont Rustfmt/Clippy/tests, MSRV, confidentialité, dépendances, CLI, démonstrations WinUI/GNOME/KDE, installateurs archive Linux et Windows, mesures de ressources, Decky et confinement. |
| PASS | GitHub CI, commit de référence | [Flatpak](https://github.com/Asfax03L/momentum-5-control/actions/runs/43824625722), [fuzzing](https://github.com/Asfax03L/momentum-5-control/actions/runs/45196258159), [Pages](https://github.com/Asfax03L/momentum-5-control/actions/runs/43824625775). |
| FAIL | GitHub CI, commit précédent `b0ffdd28d137` | [Flatpak 43822536566](https://github.com/Asfax03L/momentum-5-control/actions/runs/43822536566) a échoué. Le run sur la référence est vert. |
| PASS | Windows local, sans matériel | `cargo fmt --check` et `cargo clippy --locked --all-targets -- -D warnings` avec cible Cargo temporaire. |
| FAIL | Windows local, sandbox | `cargo test --locked` rencontre un accès refusé `0x80070005` dans `system::tests::autostart_round_trip_in_a_test_key`. La CI Windows passe sur le même SHA. |
| PASS | Windows local, sandbox | Après exclusion du test de registre, 416 tests passent, 2 sont ignorés. |
| PASS | Fichiers publics v1.7.0 | Neuf fichiers téléchargés et contrôlés avec leurs neuf sommes SHA-256. Neuf vérifications `gh attestation verify` réussies avec `--signer-workflow Asfax03L/momentum-5-control/.github/workflows/release.yml --source-ref refs/tags/v1.7.0`. |
| PASS | Essai à blanc, branche `essai-publication`, version du workspace 1.7.0 | [Run 46196632770](https://github.com/Asfax03L/momentum-5-control/actions/runs/46196632770), [lot Actions](https://github.com/Asfax03L/momentum-5-control/actions/runs/46196632770/artifacts/15284555800). Windows, Linux, DEB, RPM, essai Arch, Flatpak, SBOM et assemblage terminés avec succès. Neuf fichiers et leurs neuf sommes téléchargés. Les 9 SHA-256 et les 9 attestations aboutissent avec le workflow `release.yml` et la référence `refs/heads/essai-publication`. |
| SKIP | Essai à blanc | Étape de publication Release ignorée par le workflow sur déclenchement manuel. |
| SKIP | Poste Windows | Exécution locale des clients KDE/GNOME. Preuves CI ci-dessus. |
| NOT TESTED | Bureau et casque sur la référence | Cas matériels ci-dessous. Pas de mesure CPU/RAM sur les postes réels dans cette campagne. |

## Artefacts et critères de sortie

La [v1.7.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.7.0) liste installateur et ZIP Windows x86-64, archive Linux x86-64, Flatpak x86-64, DEB amd64, RPM x86_64, ZIP Decky, widget Plasma et archive SBOM CycloneDX. Les sommes ont été recalculées sur les fichiers téléchargés, puis les attestations ont été comparées au workflow et à l'étiquette attendus.

Avant une stable, choisir le commit après revue des écarts. Tester chaque format distribué. Utiliser l'essai à blanc du [workflow release](../.github/workflows/release.yml) avant le tag. Vérifier version dans binaires, archives et paquets, validation CI sur le SHA exact, inventaire final, SHA-256 recalculés et provenance selon [VERIFIER](VERIFIER.md). Une RC publique apporte peu tant que le mainteneur peut essayer les artefacts exacts de l'essai à blanc. Proposer une RC seulement si des testeurs externes sont nécessaires et après revue du flux de publication.

Critères bloquants proposés pour les canaux principaux. Reconnexion sans donnée d'état trompeuse sur Windows, aucune écriture rejouée après résultat inconnu, installation/mise à jour/désinstallation avec conservation des données, navigation GNOME et portail sur vrai bureau, artefacts et provenance vérifiés. Les intégrations facultatives exigent une réserve explicite si elles restent non testées. Présenter le résultat, les réserves, les régressions, le contenu exact et l'inventaire binaire, puis obtenir le feu vert du mainteneur.

## Brouillon des notes FR/EN

À ajuster au commit final et à son inventaire de fichiers, puis à intégrer
par le mainteneur selon les règles de [CHANGELOG.md](../CHANGELOG.md).

**En bref.** Les clients KDE et GNOME affichent l'état de port et expliquent
certains réglages indisponibles. Le client GNOME reçoit l'assistant de premier
lancement, la saisie texte de l'égaliseur, l'export Equalizer APO, les sauvegardes
de réglages et les améliorations du panneau, des notifications et du journal.
Le service gère mieux des réponses GAIA partielles ou imprévues. Le nom est
limité à 16 caractères ASCII imprimables, longueur constatée sur le MOMENTUM 5.

**À faire après la mise à jour.** Garder le canal d'installation actuel et
fermer l'application avant mise à jour. Sous Windows 11, vérifier le runtime
x64 si l'installateur le demande. Sous GNOME, modifier les touches depuis
les réglages du bureau. Les formats de données publics restent en version 1.

**Highlights.** KDE and GNOME show wearing state and explain some unavailable
controls. GNOME gains the first-run assistant, text EQ, Equalizer APO export,
settings backups, plus quick panel, notification and event log improvements.
The service handles partial and unexpected GAIA replies more robustly.
Headset names are limited to 16 printable ASCII characters based on M5 tests.

**After updating.** Keep your current package channel and close the app
before updating. On Windows 11, check the x64 runtime if prompted. On
GNOME, edit shortcut keys in desktop settings. Public data formats stay
at version 1.

## Checklist pour le mainteneur

Consigner pour chaque ligne l'heure, le SHA ou le nom de l'artefact, l'OS, le bureau, le modèle et micrologiciel, le résultat PASS/FAIL/SKIP/NOT TESTED et une observation anonymisée. Utiliser des réglages factices pour les tests d'import, d'historique et d'effacement. Aucun identifiant Bluetooth, numéro de série ou profil auditif.

| Machine | Actions | Résultat attendu |
|---|---|---|
| Samsung, Windows 11 | Profil de test, installation propre depuis l'EXE, avec puis sans runtime dans une VM si besoin, puis mise à niveau depuis v1.7.0 | Démarrage par utilisateur, message clair si runtime manquant. Les scènes, préréglages, raccourcis et données locales survivent. Le retrait du programme ne retire pas les données et le raccourci disparaît. |
| Samsung + MOMENTUM 5 6.21.5 | Casque déjà appairé, ouvrir WinUI. Éteindre puis rallumer le casque. Refaire après veille/reprise, puis après déconnexion depuis les paramètres Bluetooth | Indication déconnectée, commandes indisponibles pendant la rupture, état réel resynchronisé et aucune mutation rejouée. Noter délai, état batterie et bruit, et un échec s'il faut reconnecter manuellement. |
| Samsung + MOMENTUM 5 | Avec les commandes déjà qualifiées, changer rapidement de mode de bruit puis relire le réglage. Revenir à l'état initial via l'interface | Valeur affichée égale à la relecture. Si le résultat d'une écriture est inconnu, pas de renvoi automatique. Signaler latences, conflits et différence entre valeur relue et effet entendu. |
| Bazzite, KDE Plasma | Installer le Flatpak utilisateur, ouvrir depuis le menu, tester le service et la reconnexion du casque. Mettre à niveau en conservant le même canal, ouvrir le widget et le panneau | Activation du service et Bluetooth fonctionnels, données conservées, pas de déréglage de la sandbox. Retrait sans option d'effacement des données. |
| Bazzite ou session GNOME distincte | Tester dans la page À propos l'association d'une touche, la liste, le signal de changement et l'ouverture des réglages du portail. Ouvrir les réglages Bluetooth depuis l'assistant | Les touches correspondent au portail, l'action produit l'effet attendu. Indiquer séparément KDE Plasma et GNOME et la version du portail. |
| Bazzite + démo / données jetables | Panneau GNOME, export et restauration, effacement du journal et de l'historique sur données factices, Waybar si disponible | Les confirmations s'affichent, seule la donnée sélectionnée change, les libellés restent compréhensibles. |
| Windows et Linux | Narrateur/Orca, navigation clavier, focus initial, contrôle indisponible, annonce de statut. Decky en vrai mode jeu sur Bazzite | Nom, valeur et état accessibles. Noter les commandes Decky et états rendus, avec l'environnement. |
| Fedora et Debian/Ubuntu de test | Vérifier installation native, mise à niveau, refus de privilèges inattendus, service utilisateur et désinstallation avec les scripts du dépôt | Versions Fedora 43/44, Debian 13/Ubuntu 26.04 couvertes par le workflow. Confirmer l'intégration dans la session de bureau et les données de test. |

## Vérification documentaire après publication

- [ ] Ouvrir la publication et comparer sa version et sa date aux premières lignes des feuilles de route FR et EN.
- [ ] Depuis le rapport du candidat dans chaque langue, suivre le lien vers l'étiquette publiée. Conserver les résultats et le commit propres à chaque essai.
- [ ] Comparer les plateformes du tableau de téléchargement public aux guides d’installation FR/EN. Pour la [1.8.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.8.0), le tableau Windows doit indiquer Windows 11 x64 qualifié et préciser que Windows 10 et ARM64 restent à qualifier.
