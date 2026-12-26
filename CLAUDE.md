# OpenHeadset Control · instructions pour Claude Code

Commencer par [AGENTS.md](AGENTS.md), puis lire la [passation du 30 novembre 2026](docs/HANDOVER-CLAUDE.md). Utiliser la [feuille de route](docs/ROADMAP.md) pour l’historique des chantiers et les rapports d’essais pour leurs résultats. La passation indique les branches à reprendre et les preuves encore manquantes.

## Conventions et collaboration

- Claude Code reprend le développement. Codex intervient ensuite sur demande pour des revues ou essais indépendants. Vérifier le propriétaire d’une branche avant d’y écrire. Utiliser un worktree distinct et une branche par sujet à partir de `origin/main`, sauf reprise de la branche WEB‑01 existante. Conserver les branches historiques.
- Avant de modifier le dépôt, relever `git status -sb`, `git worktree list`, le SHA de départ et les PR ouvertes. Garder les commits et descriptions de PR en français. Dans la PR, indiquer « En bref », « À faire après la mise à jour », les validations effectivement passées et les limites de preuve. Le mainteneur valide les fusions, tags et publications.
- Employer le français pour les textes source et les commentaires. À la racine, la version anglaise est le fichier sans suffixe et la française porte `.fr.md`. Dans `docs/`, l’anglais porte `.en.md`. Relier les deux versions, garder les exemples exécutables et préserver les relevés historiques français. Voir [TRADUCTIONS.md](docs/TRADUCTIONS.md) et [CONTRIBUTING.fr.md](CONTRIBUTING.fr.md).

## Bluetooth et GAIA

- Utiliser les règles d’[AGENTS.md](AGENTS.md), la [matrice de compatibilité](docs/COMPATIBILITE.md) et les [preuves GAIA](docs/GAIA-CAPTURES.en.md). Le modèle M5AEBT et le micrologiciel 6.21.5 bornent les capacités d’écriture qualifiées. Le service détient la connexion et relit chaque réglage demandé. Un résultat inconnu implique une relecture ou une reconnexion. Une mutation au résultat inconnu reste sans replay automatique.
- Toute nouvelle écriture demande l’accord explicite du mainteneur, une capture de référence et une validation physique documentée avec restauration de l’état initial. Les autres profils restent en lecture seule dans les limites connues. DFU, réinitialisation, suppression de l’appairage, packs de voix, balayage d’identifiants et commandes brutes sont exclus.
- Demander au mainteneur chaque geste physique, choix du périphérique ou traitement d’une alerte de sécurité. Les essais logiciel, simulation, CI et matériel se consignent séparément. Le modèle, le micrologiciel, le SHA et les valeurs utiles peuvent figurer dans les rapports. Garder localement les identifiants, secrets, journaux bruts et données personnelles.

## Contrats et versions

[VERSIONS.md](docs/VERSIONS.md) est la référence SemVer. Préserver les noms et options historiques de `ctl`, les clés et codes de sortie JSON, la sauvegarde version 1, les fichiers et chemins de réglages, ainsi que le bus `org.openheadset.Control`, son chemin et l’interface `Control1`. Préserver aussi le contrat du canal Windows entre binaires de la même installation et la compatibilité de ses appelants. Toute proposition d’alias CLI ou d’API Rust externe passe par une revue. Utiliser [CHANGELOG.md](CHANGELOG.md) et [VERIFIER.md](docs/VERIFIER.md) pour la préparation d’une release. Une publication se construit et s’atteste sur le SHA du tag approuvé, après la CI de ce SHA.

## Vérifications avant revue

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
sh scripts/verifier-confidentialite.sh
python scripts/verifier-documentation.py origin/main
python scripts/verifier-internationalisation.py origin/main
```

Les scripts d’essais d’installation, le registre Windows et les scénarios Bluetooth s’exécutent sur un profil ou un banc dédié. Compléter les contrôles selon la surface modifiée et la [matrice CI](.github/workflows/ci.yml). La [passation](docs/HANDOVER-CLAUDE.md) donne les commandes par client et les cas déjà vérifiés. Quand une dépendance change, vérifier la MSRV et lancer `cargo deny` conformément à [AGENTS.md](AGENTS.md).

## Documentation technique avec Context7

Si Context7 est connecté dans Claude Code, identifier d’abord la bibliothèque et sa version par le manifeste ou le fichier de verrouillage. Résoudre son identifiant avec `resolve-library-id`, puis interroger `query-docs` sur une question précise. Vérifier l’exemple sur la version épinglée et le confronter aux sources officielles si nécessaire. En l’absence du connecteur, consulter le dépôt ou la documentation officielle de la version. Le contexte transmis à un service externe se limite au nom de la bibliothèque, à sa version et à la question d’API.
