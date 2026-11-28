# Guide du développeur

[English](DEVELOPPEMENT.en.md)

Commencer par les [règles de contribution](../CONTRIBUTING.fr.md) et la [politique de versions](VERSIONS.md). L'option `--demo` utilise un casque simulé. Les commits, PR, commentaires de code et chaînes d'origine des interfaces sont en français. Les traductions et la documentation en anglais sont bienvenues.

| Tâche | Où commencer |
|---|---|
| Compiler ou lancer en local | [README](../README.fr.md), [installation](INSTALLATION.md), [configuration Linux](LINUX.md) |
| Comprendre le service et ses clients | [Architecture](ARCHITECTURE.md), [interfaces](INTERFACES.md), [contrat D-Bus stable](VERSIONS.md) |
| Travailler sur le décodage | [Preuves MOMENTUM 5](MOMENTUM5.md), [compatibilité](COMPATIBILITE.md), [sécurité](SECURITE.md) |
| Lancer les tests et vérifier les fichiers distribués | [Contrôles avant PR](../CONTRIBUTING.fr.md), [SHA-256, SBOM et provenance](VERIFIER.md), [workflow de publication](../.github/workflows/release.yml) |
| Tenir la documentation à jour | L'anglais n'a pas de suffixe à la racine. Dans `docs/`, utiliser `.en.md` à côté de l'original français. Relier les deux pages et conserver les commandes et identifiants d'API. |

Pour une première contribution, choisir un changement vérifiable en démonstration ou une correction documentaire. Lier les résultats dans la PR. Indiquer les essais casque ou lecteur d'écran qui demandent le mainteneur.

## Glossaire

| Terme | Sens dans ce dépôt |
|---|---|
| GAIA | Protocole Qualcomm transporté via Bluetooth. Le cœur encode et décode les messages. |
| RFCOMM | Transport série Bluetooth Classic, utilisé pour le flux d'octets GAIA. |
| SDP | Protocole de découverte des services Bluetooth disponibles. |
| D-Bus | IPC des clients et du service sous Linux. |
| IPC | Communication entre processus. Sous Windows, le service parle aux clients par canal nommé. |
| Relecture | Lecture après une écriture pour savoir ce que le casque rapporte. Un effet audio demande une preuve distincte. |
