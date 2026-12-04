# Passation à Claude Code · OpenHeadset Control

État vérifié le **30 novembre 2026**, heure de Paris. Dépôt [Asfax03L/momentum-5-control](https://github.com/Asfax03L/momentum-5-control). Les rapports d’essais cités conservent les relevés d’origine. Certaines feuilles de route décrivent encore 1.7.0 ou les anciens jalons 1.8 et 1.9. Utiliser l’état Git et les preuves ci-dessous pour les décisions de reprise.

## Reprendre au bon endroit

| Référence | SHA et rôle |
|---|---|
| `origin/main` et tag public `v1.8.0` | `e48071a0feee13ec8572615ae9fac660eb86b820`. Base exacte pour le prochain correctif natif. |
| `origin/web-01-lecture-seule` | `9bc791e9531725819362e6e29a85d175de59646c`. Reprendre ici pour les essais WEB‑01. |
| `origin/passation-claude-2026-11-30` | Branche documentaire dédiée, construite sur le SHA publié. Lire [CLAUDE.md](../CLAUDE.md) avant de créer une branche de travail. |

Dans un clone neuf, ouvrir la branche de passation.

```sh
git fetch origin
git switch --track origin/passation-claude-2026-11-30
git rev-parse HEAD
git diff --stat origin/main...HEAD
```

Dans un clone ou un worktree distinct, ouvrir un sujet de stabilité depuis `origin/main`. Tant que cette PR de passation reste ouverte, garder son worktree comme référence documentaire. Pour WEB‑01, réutiliser le worktree `openheadset-mission` ou cloner la branche à son SHA. Une simulation de fusion sur le `main` du tableau a produit l’arbre `f5b5552587f11ceaecff6f7b30a956736a1e3790`. Les deux contrôles documentaires passent sur cet arbre. Le test du prototype sur matériel et une CI sur le futur commit intégré restent des validations distinctes.

### Inventaire Git et PR

Avant la création de la branche de passation, 12 branches locales et 79 branches distantes annoncées ont été vérifiées. Les cinq worktrees existants étaient propres, sans fichier non suivi ni modification indexée. Le dépôt partagé ne contenait aucune entrée dans `git stash list`. Les travaux terminés étaient déjà commités. Le `main` local a été avancé en fast-forward et la branche WEB‑01 suit désormais son homologue distant au même SHA.

Parmi les branches distantes vérifiées, trois têtes sont hors de l’ascendance de `main`. `connexion-audio` pointe sur `5597751e25d82e1d875543fc6a234a17946b5c25` et `maquette-winui-sonybridge` sur `dd721f9b693493435cc1df510d8990bae9726bd2`. Ce sont des références à conserver. WEB‑01 est la seule branche de développement active hors de `main`. Les références de suivi locales obsolètes peuvent apparaître dans la liste Git. Vérifier une branche distante avec `git ls-remote --heads origin`.

| PR | État et contenu |
|---|---|
| [#99 · WEB‑01](https://github.com/Asfax03L/momentum-5-control/pull/99) | Ouverte, 22 contrôles verts sur `9bc791e`. Adapter la branche à la base courante si un changement devient nécessaire. |
| [#98 · Qualification 1.8.0](https://github.com/Asfax03L/momentum-5-control/pull/98) | Fusionnée en `384aac8`, tête `11332d6`. Qualification, correctifs Windows et Flatpak, rapports FR/EN. |
| [#100 · Documentation GAIA](https://github.com/Asfax03L/momentum-5-control/pull/100) | Fusionnée en `e220a2d`, tête `c790bb7`. Tables anglaises, ancres et renvois aux mesures originales. |
| [#101 · Internationalisation](https://github.com/Asfax03L/momentum-5-control/pull/101) | Fusionnée en `3dc8a32`, tête `e28488f`. WinUI, détection de langue, catalogue, documentation, galerie. |
| [#102 · Publication 1.8.0](https://github.com/Asfax03L/momentum-5-control/pull/102) | Fusionnée en `e48071a`, tête `9cc7d07`. Notes, AppStream et authentification du contrôle d’identité Flatpak. |
| #92 à #97 | Fusionnées. Installation Windows, centre de téléchargement, documentation des contrats, dépendance Decky, audit et workflow d’essai à blanc. |

Les branches locales `audit-professionnalisation`, `centre-telechargement`, `dependance-decky`, `docs-contrats-anglais`, `essai-publication`, `finalisation-internationalisation`, `gaia-captures-anglais`, `installation-windows`, `preparation-publication-1.8.0` et `qualification-1.8.0` sont intégrées dans `main` et conservées localement. Leurs branches de même nom ne figurent plus dans la liste distante. Elles ne nécessitent aucun nouveau push.

## Architecture et décisions à préserver

| Emplacement | Responsabilité et justification |
|---|---|
| `crates/momentum-core/` | Trames et flux GAIA V3, dialogue requête/réponse, capacités, scènes, état, vues et catalogues. `protocol/`, `request.rs`, `device.rs`, `client.rs` et `transport/` sont les entrées de diagnostic. `MockTransport` permet de reproduire les erreurs sans casque. |
| `crates/momentum-service/` | Worker qui détient la seule session Bluetooth active pour les clients de l’application. Répartit les notifications, garde le dernier état et gère l’intégration système. L’arbitrage central évite des commandes concurrentes directes. |
| `crates/momentum-daemon/`, `crates/momentum-client/` | API `Command`, `Event` et `Snapshot`. D‑Bus de session sous Linux, canal nommé par utilisateur sous Windows. Sur Linux, enregistrer le nom canonique avant le nom d’activation Flatpak. L’activation D‑Bus peut être confirmée dès que le nom exporté est acquis. |
| `crates/momentum-cli/` et `frontends/` | `ctl`, `probe`, WinUI 3 sur Windows, Kirigami Qt 6 sur KDE, GTK 4/libadwaita sur GNOME. Les frontends utilisent l’état relu du service. Les intégrations CLI et bureau utilisent le service actif quand leur contrat l’exige. |
| `plasma/`, `decky/`, `assets/linux/barres/` | Intégrations de bureau et de jeu, avec Plasma, KRunner, Decky et Waybar. La production et les preuves de ces canaux sont distinctes de la qualification des frontends natifs. |
| `packaging/windows/`, `packaging/flatpak/`, `scripts/`, `site/` | Installateurs, paquets, essais, contrôles de documentation et centre de téléchargement statique bilingue. La release vérifie CI, inventaire, SHA‑256 et provenance avant de rendre le lot public. |

Le transport est RFCOMM Bluetooth Classic. Windows utilise WinRT avec le travail Bluetooth sur un thread dédié. Linux s’appuie sur BlueZ. Les écritures sont filtrées par modèle et micrologiciel et vérifiées par relecture. La lecture d’une valeur et l’effet audible sont des preuves séparées. En cas de rupture, invalider l’ancien état et ignorer les réponses de la session précédente. Une écriture dont le résultat est inconnu reste sans renvoi automatique. Voir [architecture](ARCHITECTURE.md), [compatibilité](COMPATIBILITE.md), [contrats](VERSIONS.md) et [preuves validées](GAIA-CAPTURES.en.md).

## Ce qui est livré et vérifié

La [1.8.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.8.0) est la stable publique depuis le 29 novembre 2026 à 19 h 54. Elle regroupe les chantiers auparavant désignés « 1.8 » et « 1.9 ». Les écritures qualifiées couvrent le MOMENTUM 5 Wireless en 6.21.5 selon la matrice de compatibilité. Parmi les fonctions livrées figurent les clients natifs et `ctl`, l’égaliseur et les scènes, l’état porté sur KDE/GNOME, la parité GNOME décrite dans [PARITE.md](PARITE.md), ainsi que les correctifs de robustesse GAIA et de démarrage Flatpak. Le nom du M5 est limité à 16 caractères ASCII imprimables selon les relevés matériels. L’installateur Windows vérifie Windows App Runtime 2 x64 et Visual C++ v14 x64.

| Preuve | Résultat et portée |
|---|---|
| SHA publié | [CI de main](https://github.com/Asfax03L/momentum-5-control/actions/runs/46296110764), [Flatpak de main](https://github.com/Asfax03L/momentum-5-control/actions/runs/46296110746) et [publication](https://github.com/Asfax03L/momentum-5-control/actions/runs/46296876146) réussis sur `e48071a`. Neuf livrables et leurs neuf sommes, tous vérifiés après téléchargement. Les neuf attestations pointent sur `refs/tags/v1.8.0` et le workflow `release.yml`. |
| Essai à blanc | [Run 46295121910](https://github.com/Asfax03L/momentum-5-control/actions/runs/46295121910), neuf sommes et attestations vérifiées sur `9cc7d07`. L’arbre est identique au commit publié, avec une référence de provenance de branche. Le lot public a ensuite été reconstruit pour le tag. |
| Windows Sandbox, W01 | Gestion du runtime absent et refus silencieux du prérequis Visual C++ vérifiés. L’installateur 1.8.0 initial pouvait retourner 0 malgré l’absence de `VCRUNTIME140.dll`, puis `ctl` échouait avec `0xC0000135`. L’installateur corrigé et attesté du run `46253752815` refuse avec code 1, puis installe et ouvre WinUI avec les deux prérequis. Le lancement du daemon par WinUI échoue sur l’image vierge observée. Lancer directement le même daemon rétablit l’IPC. Le refus interactif reste non testé. |
| Windows, W02 et W05 | PASS dans Sandbox avec les installateurs vérifiés. Migration officielle 1.7.0 → 1.8.0 et conservation d’une scène et d’un préréglage factices. Désinstallation, arrêt d’un daemon actif et réinstallation vérifiés. |
| Windows réel, W03 et W04 | Sur Samsung, PASS pour extinction/rallumage et veille/réveil. L’action « Connecter » après « Déconnecter » dans Bluetooth Windows a échoué. Un cycle physique a rétabli les lectures. Adaptatif, Arrêt puis restauration du mode Personnalisé ont été relus. La rupture pendant une mutation au résultat inconnu n’a pas été vérifiée physiquement. |
| Bazzite, L01 à L04 | L01 et L04 passent en bac isolé avec quatre fichiers factices. L02 passe pour l’activation D‑Bus du Flatpak corrigé sur bus privé, avec quatre essais sur Bazzite et trois activations à froid en CI. Le défaut à froid de l’ancien candidat était une course entre l’acquisition du nom exporté et celle du nom canonique. L02 matériel et L03 intégrations graphiques restent ouverts. |
| Lecture et simulation | Les décodeurs natifs ont été comparés aux 37 vecteurs publics documentés. Le sous-ensemble Web de 19 vecteurs et son émulation de port sont une preuve distincte. Les essais UI en démonstration ou sans écran n’ouvrent pas le casque du mainteneur. |

Les observations fines, les premières références d’artefacts et les cas qui restent ouverts sont dans le [rapport Samsung et Bazzite](ESSAI-SAMSUNG-1.8.0.md) et la [checklist de campagne](ESSAIS-CANDIDAT-1.8.0.md). Le test [WinUI natif en CI](https://github.com/Asfax03L/momentum-5-control/actions/runs/46290343180/job/141432296459) confirme le lancement du daemon et l’IPC après mise à niveau. Cet environnement diffère de l’image vierge où le problème a été vu.

### Matériel, état local et limites

- **Samsung Galaxy Book6 Pro**, Windows 11 Pro x64. La campagne indique build 26300, Windows App Runtime 2 x64 et le MOMENTUM 5 en 6.21.5. Le 30 novembre, `ctl --version` répond 1.8.0 et WinUI/daemon étaient absents de la liste des processus. Les empreintes des trois EXE installés diffèrent de celles du ZIP public 1.8.0. La qualification physique effectuée jusqu’ici porte sur l’installation du candidat. Toute installation du paquet public sur le profil habituel demande l’accord du mainteneur.
- **PC fixe Bazzite**, Bazzite 45 x86_64 et KDE Wayland lors du relevé. Flatpak 1.18.4, runtime KDE 6.11 déjà disponible. Le client natif 1.7.0 et son service sont restés actifs durant les essais Bubblewrap. Les bancs temporaires ont été supprimés. Le casque était appairé et déconnecté au relevé. La procédure SSH est réservée au canal déjà autorisé. Un accès en lecture seule conserve les services et profils, et tout nouveau banc d’essai est à cadrer avec le mainteneur.
- **GNOME réel** indisponible. KDE avec un client GTK valide le client et le portail de ce bureau. Le portail GNOME exige sa propre session. Les captures et vérifications visuelles KDE/GNOME sont reportées à la demande du mainteneur. Les toasts Windows en session réelle, Narrateur, Orca et Decky en vrai mode jeu restent des preuves à obtenir dans leur environnement respectif.
- **Outils vérifiés sur Windows**. Git, GitHub CLI 2.106.0, Rust/Cargo 1.99.0 avec cibles MSVC x64 et `wasm32-unknown-unknown`, Node 26.13.1, npm 11.20.0, Python 3.11.9, Git Bash et `wsb.exe`. Windows Sandbox a servi pour les essais avec réseau et redirections coupés, dossiers dédiés et exécutables vérifiés. Aucun `wasm-bindgen`, Pandoc ni ISCC n’a été trouvé dans le PATH au relevé. CI ou installation approuvée pour ces dépendances. Le CLI `wasm-bindgen` doit correspondre à la version verrouillée du projet Web.

Une cible Cargo en dehors de OneDrive a résolu des erreurs de création de fichiers de build. Le bac à sable d’exécution Codex peut bloquer Git Bash ou le test de registre Windows. Distinguer ces restrictions du comportement sur un runner ou un vrai Windows Sandbox. Les sauvegardes et journaux bruts restent sur le poste. Les rapports GitHub contiennent les preuves expurgées.

## WEB‑01 et critères de décision

Le code réel est dans la [PR #99](https://github.com/Asfax03L/momentum-5-control/pull/99). C’est une page Vite/TypeScript sur boucle locale, avec crate Rust autonome `crates/momentum-web` et adaptateur `wasm-bindgen`. Le pipeline n’ajoute aucun composant Web à la publication native. Un appel utilisateur ouvre uniquement le service GAIA documenté via Web Serial RFCOMM. Le modèle, le micrologiciel et la batterie sont les seules lectures. Le filtre du sélecteur et `getInfo()` contrôlent le service. Une requête en vol, délais, rejet des réponses hors séquence, annulation et libération des verrous réduisent les ambiguïtés d’état. Les ressources viennent de la même origine et la CSP n’autorise aucun appel tiers de la page. Voir le [rapport](https://github.com/Asfax03L/momentum-5-control/blob/9bc791e9531725819362e6e29a85d175de59646c/docs/WEB-01.md) et le [guide](https://github.com/Asfax03L/momentum-5-control/blob/9bc791e9531725819362e6e29a85d175de59646c/web-01/README.md).

**Réussi en logiciel.** Compilation Rust/WASM, Clippy, Vite et comparaison native/WASM des 19 vecteurs. Edge 158.0.4370.45 avec profil sans écran et port simulé a couvert permission refusée, données fragmentées, fin de flux et fermeture. Le résultat Vivaldi 8.3.4191.47 était non concluant en profil sans écran.

**Action suivante.** Prendre une référence native modèle, micrologiciel et batterie au moment du test. Vérifier que le daemon libère le port avant d’ouvrir Edge sur `http://127.0.0.1:4173/`. L’absence de processus au relevé du 30 novembre ne prouve pas, à elle seule, la disponibilité du port au moment de l’essai. Si un arrêt ciblé est nécessaire, obtenir l’accord pour cet arrêt. Le mainteneur choisit le périphérique dans le sélecteur. Comparer les trois lectures au natif, fermer, vérifier la libération effective et relancer le client natif avec l’accord prévu. Rejouer annulation, refus, port occupé, deux onglets, extinction, veille et fermeture de l’onglet puis reprise. Répéter par navigateur et par canal Linux utile. Consigner l’absence de trafic externe de la page durant l’essai.

**WEB‑02 reste en NO‑GO.** Le GO requiert la sélection RFCOMM réelle, des lectures cohérentes, une libération attestée du port, la gestion de concurrence et de reprise, puis une approbation distincte du mainteneur. Garder le Web en lecture seule et local pendant WEB‑01.

## Internationalisation

PR #101 livrée. Les principaux guides techniques et le site sont FR/EN, les notes 1.8.0 comprennent les deux langues, et la galerie couvre les sept pages WinUI en anglais. Ces PNG proviennent de la démo CI sur le commit `5c23a39`, avant la 1.8.0, et ont été contrôlés visuellement. Tests de langue dans `crates/momentum-core/tests/langue_processus.rs`, catalogue dans `crates/momentum-core/src/i18n/en.txt` et contrôle des ressources Inno par `scripts/verifier-internationalisation.py`. Les contrôles de catalogue, de liens, d’ancres et de fraîcheur peuvent tourner sans matériel. Consulter l’[inventaire](TRADUCTIONS.md) et la [galerie](CAPTURES-WINUI.en.md).

Restent à traiter. Vérifier les infobulles et les notifications Windows en situation réelle. L’aide CLI et le diagnostic copié restent principalement en français. Aucun alias anglais n’a été ajouté. Préparer une variante opt-in qui conserve les sorties, codes et usages publics. Le projet de registre de catalogues et le pilote allemand sont des propositions. Conserver les noms de scènes et préréglages hérités qui apparaissent dans les démonstrations. Reporter le travail visuel côté KDE et GNOME.

## Roadmap de reprise

| Priorité | État | Prochaine action et critère de sortie |
|---|---|---|
| 1 · Stabilité native | Partiel | Isoler le lancement automatique Windows sur une image vierge, avec observations WinUI/daemon/IPC et déclenchement local de référence. Comparer un lancement via raccourci, une ouverture de session et l’exécutable direct dans un banc jetable. Ne pas conclure à une cause avant reproduction. Pour la reconnexion W03, séparer résultat de « Connecter » dans Windows, reconnexion du transport GAIA et reprise audio. Conserver L02 à froid dans la CI Flatpak. |
| 2 · Qualification de la prochaine stable | Partiel | 1.8.0 publique avec réserves acceptées. Version suivante non décidée. Un lot de corrections seul peut relever d’un patch selon SemVer. Tester sur les artefacts exacts du futur SHA, reprendre W01/W03/W04 matériel et L02/L03 selon les accords et ressources, puis G01 quand un vrai GNOME existe. Joindre les limites résiduelles et obtenir une décision de publication. |
| 3 · Client Web Rust/WASM | Partiel et WEB‑02 bloqué | Reprendre #99 avec le parcours physique ci-dessus. Conserver un test de régression sur trames partielles, timeout, port occupé et fermeture. Établir GO/NO‑GO par navigateur avant une autre phase. |
| 4 · Internationalisation | Partiel | Valider les textes Windows restants et relire le traitement opt-in de l’aide et du diagnostic. Proposer au mainteneur les alias sans changement des commandes historiques, puis un petit pilote allemand. |
| 5 · Veille sur les projets Sennheiser | Partiel | La [note Web](ETUDE-WEB.md) et les [preuves du M5](MOMENTUM5.md) identifient déjà des sources et hypothèses. Construire une matrice source, licence, modèle, firmware, preuve et statut dans le projet. Évaluer uniquement les faits documentés et les vecteurs publics autorisés. Toute nouvelle expérimentation physique suit le cadre du mainteneur. |
| 6 · MOMENTUM 4 | Non commencé sur matériel | Inventorier les données de compatibilité existantes et préparer un parcours de lecture borné et autorisé. Relever modèle et firmware exacts puis vérifier les réponses capturées. Conserver le garde en lecture seule jusqu’à un programme de qualification par réglage. |
| 7 · BTD 700 | Non commencé | Étude documentaire des interfaces et de l’état USB en lecture seule. Identifier l’accès et son périmètre avec le mainteneur. Les modifications et opérations de micrologiciel restent exclues. |
| 8 · Distribution et adoption | Partiel | Conserver les paquets et le centre de téléchargement. Reprendre [SOUMISSIONS.md](SOUMISSIONS.md) pour AUR et KDE Store. Les anciennes soumissions Flathub et winget sont closes, avec des contraintes de processus et de signature. Vérifier les règles en vigueur avant toute nouvelle démarche et demander son accord au mainteneur. |
| 9 · Cœur Rust pour tiers | Non commencé | Définir le périmètre public et un contrat réduit autour des types de lecture, du transport et des fixtures. Évaluer MSRV, SemVer, confidentialité et exemples. Les crates internes sont encore privées à ce projet. Une publication de crate demande une revue et une autorisation. |

## Commandes de reprise

Contrôles standards depuis le natif. Les exécutables en démo emploient des données simulées.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo test --locked -p momentum-core --test langue_processus
sh scripts/verifier-confidentialite.sh
python scripts/verifier-documentation.py origin/main
python scripts/verifier-internationalisation.py origin/main
```

```powershell
$env:CARGO_TARGET_DIR = Join-Path $env:TEMP 'openheadset-dev'
cargo build --locked -p momentum-winui -p momentum-daemon -p momentum-cli
cargo run --locked -p momentum-winui -- --demo
```

```sh
QMAKE=qmake6 cargo build --locked -p momentum-kirigami -p momentum-gtk -p momentum-daemon -p momentum-cli
QMAKE=qmake6 cargo run --locked -p momentum-kirigami -- --demo
cargo run --locked -p momentum-gtk -- --demo
```

MSRV 1.89 pour le workspace et 1.95 pour WinUI. La toolchain de CI est épinglée à 1.99.0. Les prérequis Qt/Kirigami et GTK/libadwaita sont décrits dans [le guide Linux](LINUX.md). Pour une lecture sur un service déjà actif et autorisé, `ctl --service-requis --json etat` évite un repli direct. Pour packaging et installation, commencer par [VERIFIER.md](VERIFIER.md), [INSTALLATION.md](INSTALLATION.md) et [release.yml](../.github/workflows/release.yml). Les scripts d’essais de désinstallation exigent un profil de test.

Depuis la branche WEB‑01, reprendre le build exact documenté.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo build --manifest-path crates/momentum-web/Cargo.toml --locked --target wasm32-unknown-unknown --release
wasm-bindgen crates/momentum-web/target/wasm32-unknown-unknown/release/momentum_web.wasm --target web --out-dir web-01/pkg
cd web-01
npm ci
npm run build
npm run preview
```

Si `CARGO_TARGET_DIR` est défini, adapter le chemin donné à `wasm-bindgen`. Le [guide Web](https://github.com/Asfax03L/momentum-5-control/blob/9bc791e9531725819362e6e29a85d175de59646c/web-01/README.md) fixe aussi l’empreinte des vecteurs et les commandes du comparateur natif/WASM.

## Fin de transition

Claude Code prend la main sur les branches de développement. Codex termine avec la PR documentaire puis réserve ses prochaines interventions aux audits, tests et revues commandés sur des worktrees séparés. Toute modification simultanée de la même branche ou du même fichier doit être coordonnée avant intervention. Les prochaines fusions, publications et validations matérielles restent des décisions du mainteneur.
