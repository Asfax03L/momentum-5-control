# Étude d'un client Web OpenHeadset Control

WEB-01 a été autorisée pour la preuve de faisabilité en lecture seule. Les résultats et réserves figurent dans le [rapport WEB-01](WEB-01.md). Les phases suivantes restent à décider.

## Transport et compatibilité

Web Serial peut sélectionner un service RFCOMM personnalisé d'un périphérique Bluetooth Classic préalablement appairé au système. Chrome documente cette possibilité depuis la version 117 sur bureau. L'appel `requestPort()` doit suivre une action utilisateur dans un contexte sécurisé, avec l'UUID autorisé dans `allowedBluetoothServiceClassIds` et un filtre `bluetoothServiceClassId` pour limiter le sélecteur. Utiliser l'UUID GAIA du repo. Le refus ou le retrait d'autorisation doit ramener à l'écran Connexion. Ne pas contourner l'appairage ni essayer une liste d'UUID. Les octets circulent via les flux Web Serial et n'arrivent pas nécessairement par trames entières. [Chrome](https://developer.chrome.com/blog/serial-over-bluetooth/) · [WICG](https://github.com/WICG/serial/blob/main/EXPLAINER_BLUETOOTH.md) · [API requestPort](https://developer.mozilla.org/en-US/docs/Web/API/Serial/requestPort)

Le [projet tiers](https://github.com/xndbogdan/sennheiser-control/blob/main/web/README.md) décrit un cœur Rust, un wrapper `wasm-bindgen`, un lien TypeScript et une requête en vol. Il cite Chrome/Edge sur bureau et cible principalement le MOMENTUM 4. L'API GitHub de licence renvoie 404 et aucun fichier LICENSE n'apparaît dans la racine consultée. Seuls des faits et choix documentés ont été examinés.

| Configuration | État documentaire | M5 6.21.5 |
|---|---|---|
| Chrome bureau, Windows 11 | Cible prioritaire, RFCOMM documenté au niveau Chrome | NON TESTÉ |
| Edge bureau, Windows 11 | Cible à vérifier, signalée par le projet tiers ; vérifier politiques d'entreprise | NON TESTÉ |
| Vivaldi bureau, Windows 11 | Candidat Chromium, comportement de sélection et permissions à mesurer | NON TESTÉ |
| Chrome et Vivaldi Linux, Bazzite | Vérifier séparément intégration BlueZ et navigateur installé en natif ou Flatpak | NON TESTÉ |
| Chrome/Edge/Vivaldi macOS | Vérifier accès au service personnalisé, permission OS et sélection appairée | NON TESTÉ |
| Firefox/Safari bureau | Mode démo prévu. Vérifier détection de disponibilité et accès avec la version exacte | NON TESTÉ |
| Chrome/Edge/Vivaldi Android, Safari/iOS et autres navigateurs mobiles | Mode démo prévu. Aucun parcours RFCOMM personnalisé soutenu ici | NON TESTÉ |

La présence de `navigator.serial` ne suffit pas. Relever OS, distribution et canal du navigateur, version, résultat du sélecteur, ouverture et lecture qualifiée. Tester après fermeture de l'appli native, puis vérifier comment le navigateur rend un conflit si le daemon tient la connexion. Documenter la marche à suivre en cas de port occupé. Le navigateur ne doit jamais arrêter le daemon. Tester veille, changement d'onglet, extinction du casque, révocation, fermeture de l'onglet et reprise en session neuve. Tester aussi deux onglets de la même application, avec un verrou par origine si disponible et un message explicite sinon.

## Réutilisation Rust

| Partie | Diagnostic sur les sources |
|---|---|
| [Codec `protocol/`](../crates/momentum-core/src/protocol) | Trames, décodeurs et modèles d'erreur sont candidats à une compilation WASM. Vérifier les limites de tampon et utiliser les vecteurs existants. |
| [`device.rs`](../crates/momentum-core/src/device.rs), [`request.rs`](../crates/momentum-core/src/request.rs), [`viewmodel.rs`](../crates/momentum-core/src/viewmodel.rs) | Réutiliser types d'état, validation et règles de capacités. Vérifier le couplage de `device.rs` au client synchrone avant de déplacer la logique. |
| [`client.rs`](../crates/momentum-core/src/client.rs), [transport](../crates/momentum-core/src/transport/mod.rs) | Le client natif attend une réponse avec `Instant` et transport synchrone. Isoler une machine de session pilotée par événements, avec horloge injectée. Garder les contrats natifs. |
| [`MockTransport`](../crates/momentum-core/src/transport/mock.rs) | Réutiliser comportements et fixtures ; n'émuler que les entrées/sorties dans un adaptateur navigateur. |
| [Manifeste du cœur](../crates/momentum-core/Cargo.toml) | `serde`, `serde_json`, `thiserror`, `tracing` à vérifier sur la cible. Windows et BlueZ/Tokio sont déjà conditionnés au système. Des modules déclarés sans restriction utilisent fichiers, variables, horloge système ou IPC : isoler les appels impossibles au runtime Web même si la compilation passe. |
| [`paths`](../crates/momentum-core/src/paths.rs), [`update_check`](../crates/momentum-core/src/update_check.rs) | Stockage local géré par l'hôte Web, préférences avec schéma versionné. Exclure les chemins natifs, systèmes d'audio et mise à jour native de la cible Web. |

Proposition d'adaptateur `momentum-web` construit en CI. Exporter un objet session opaque, des vues de capacités et résultats typés, et une entrée interne pour les octets du transport. Les composants React n'accèdent qu'aux intentions validées et aux vues d'état. `wasm-bindgen` sait projeter une structure Rust en classe JavaScript et transférer des slices numériques, ce qui implique des copies à mesurer. Construire depuis les sources, figer le CLI à la version de la crate, conserver un bilan de taille et rejouer les scénarios natifs sur la cible WASM. [Guide des types](https://github.com/wasm-bindgen/wasm-bindgen/blob/main/guide/src/reference/types/exported-rust-types.md) · [Slices](https://github.com/wasm-bindgen/wasm-bindgen/blob/main/guide/src/reference/types/number-slices.md)

## Choix du client

| Option | Avantages | Compromis |
|---|---|---|
| Vite + React + TypeScript | Build statique simple, interface accessible par composants, Vitest et Playwright, frontières TypeScript explicites | Bundle JS + WASM, traductions et gestion des routes à maintenir. Configurer la base Pages et charger le WASM à la demande. |
| Next.js en export statique | Pages prérendues, routage et séparation par page | Le matériel reste côté client. Export et cache plus complexes, fonctionnalités serveur indisponibles, intérêt réduit pour une application d'une page. |
| UI Rust/WASM intégrée | Types Rust plus proches de l'interface, moins de logique TypeScript | Intégration API expérimentale, apprentissage et accessibilité à vérifier. Taille et démarrage dépendent du framework et des liaisons. |

Retenir Vite pour une première mesure si la phase 1 est autorisée. Comparer sur la même page d'accueil accessible, jeu de traductions et codec avec taille Brotli/gzip, délai interactif à froid/chaud, mémoire du processus, CPU au repos et lors d'un flux de notifications. Mesures à répéter sur Samsung et PC Bazzite, avec versions et scénarios consignés. [Vite](https://vite.dev/guide/static-deploy) · [Next.js](https://nextjs.org/docs/app/guides/static-exports)

## Sécurité, confidentialité et cycle de vie

- HTTPS et ressources versionnées, servies depuis la même origine. Aucun compte, backend de traitement, appel tiers, CDN de scripts ou télémétrie. Éviter de persister les données du casque. Préférences de langue et thème seules par défaut. Diagnostic exporté à la demande, anonymisé, aucune trame brute dans les journaux publics.
- CSP restrictive, par exemple scripts de l'origine et `wasm-unsafe-eval` uniquement si nécessaire, aucune exécution JS libre, connexions réseau limitées aux ressources locales nécessaires au WASM, objets désactivés. Vérifier les directives imposables sur Pages. Documenter les limites des politiques via balise meta, dont `frame-ancestors`. Verrouiller Cargo et npm, audit des dépendances et reproduction par SHA.
- Séparer moteurs démo et réel. Identifier modèle et firmware avant chaque session réelle. Autoriser les lectures documentées et garder les autres modèles en lecture seule. Plus tard, Rust seul valide capacités, arguments et préconditions et encode les mutations qualifiées. Aucune commande brute exposée. Une requête active au plus, notifications routées à part, délai explicite. Aucun retry ni replay de mutation après résultat inconnu, proposer relecture ou reconnexion.
- À la fermeture, arrêter nouvelles requêtes, annuler la lecture, libérer verrous de flux et fermer le port. Sur déconnexion, invalider l'état et génération précédente, reconstruire depuis les lectures. Les événements tardifs sont ignorés. La fermeture du navigateur peut interrompre la procédure, donc aucune promesse de transaction poursuivie après fermeture.
- Première publication sans service worker. Ressources fingerprintées, document d'entrée revalidé et version visible. Vérifier l'absence de chargement mixte après déploiement/rollback. Si une PWA est examinée, activation entre sessions seulement, et purge de l'ancien cache après mise à jour vérifiée.

## Interface proposée

Écran Connexion avec état d'appairage expliqué, choix du casque et bouton Démonstration visible. Accueil avec batterie, mode de bruit et état de session. Navigation vers bruit, égaliseur, réglages, scènes, audio et diagnostic. Pour chaque panneau, afficher les limites du casque et celles de la session. Scènes importables localement lorsque qualifiées. Fr/En, thèmes adaptés au système avec choix manuel, mise en page responsive, focus visible et zones d'annonce pour connexion et erreur. L'accès audio système, les widgets, les raccourcis globaux, les intégrations KDE/GNOME/Decky et le fonctionnement permanent en arrière-plan restent propres aux clients natifs.

## Feuille de route proposée

| Phase | Objectif, dépendance et fichiers envisagés | Risques, essais et porte GO/NO-GO | Charge indicative et retour arrière |
|---|---|---|---|
| 1. RFCOMM + WASM | Après accord, prototype local de sélecteur et codec ; `crates/momentum-web/`, page interne | GO si compilation wasm32, vecteurs natifs équivalents et port M5 ouvert/fermé sur au moins une cible retenue, sans commande inconnue. NO-GO si service impossible ou si sélection réclame un contournement. | 2–4 j. Abandonner la branche et retirer l'autorisation du site. |
| 2. Simulateur | Transport de test et pages locales dans `web/`, fixtures du cœur | GO si tests de trames partielles, notifications et délais, clavier, clair/sombre et FR/EN. Aucun port réel dans ce mode. | 4–7 j. Retirer la route et les ressources du lot. |
| 3. Lecture réelle | Transport `web/`, moteur de session Rust, tester Samsung et Bazzite | GO si modèle/firmware et état connus, reconnexion propre, conflit natif géré, test confidentialité sans trafic casque vers serveur. NO-GO par navigateur si un cas ferme mal le port. | 4–7 j. Couper la connexion réelle, garder la démo. |
| 4. Écritures | Accord distinct + validation matérielle, règles existantes Rust uniquement | GO par action si échecs et expiration testés, résultat inconnu sans replay, relecture et exactitude état. Sans accord ou preuve, lecture seule. | 5–10 j. Désactiver les capacités d'écriture. |
| 5. Fonctions avancées | Scènes, import/export, audio et diagnostics selon capacités ; `web/`, formats du cœur | GO si migration, permissions et données minimales, perf sur cibles et contrôle clavier/lecteur d'écran. Ne pas imiter les intégrations du bureau sans API. | 5–10 j. Retirer chaque module séparément. |
| 6. Publication/PWA | Intégrer au workflow Pages existant, publication après validation | GO si ressources intègres, CSP effective, rollback rejoué, pages statiques sans dépendance réseau de traitement et version compatible avec le cache. PWA après preuve d'actualisation. | 2–5 j. Retirer le lien et republier l'artefact précédent ; retirer tout service worker si ajouté. |
