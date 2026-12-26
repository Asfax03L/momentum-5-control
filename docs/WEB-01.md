# WEB-01 · rapport de qualification

[English](WEB-01.en.md)

Date : 29 novembre 2026. Base native : `174f4d26cb8910473b19b7f3fae0a0b157d453d4`. Le prototype est livré séparément. [Construction et essais sur casque](../web-01/README.md).

## Compilation et équivalence

| Contrôle | Résultat | Preuve |
|---|---|---|
| Cœur et adaptateur `wasm32-unknown-unknown` | PASS | Rust du projet, `wasm-bindgen` 0.2.130. Cœur inchangé. Module de la page ≈ 36,7 kB (≈ 14,5 kB gzip). |
| Build de la page | PASS | TypeScript et Vite 8.4.0, ressources générées sur disque et servies sur la boucle locale. |
| Clippy et tests Rust de l'adaptateur | PASS | Trois essais, lectures fixes et réponse partielle, identité hors périmètre, rejet des réponses orphelines ou prématurées. |
| Vecteurs publics de framing | PASS | 19 conformes sur le comparateur CLI natif, 19 conformes sur l'adaptateur natif et 19 sur le WASM dans Node. Zéro écart. Quatre vecteurs concernent d'autres sortes et restent hors de cette comparaison. Fichier et empreinte dans le guide de reprise. |
| Dépendances | PASS | `cargo deny` passe pour avis, licences, interdictions et sources. Le contrôle npm du graphe de construction signale zéro vulnérabilité. |
| Applications natives | PASS (périmètre logiciel) | [CI de la base intégrée](https://github.com/Asfax03L/momentum-5-control/actions/runs/46199969065). Les manifestes, sources et workflows natifs restent identiques dans la branche WEB-01. L'application Web est dans un workspace Cargo autonome. |

## Matrice des navigateurs

| Navigateur et environnement | Résultat logiciel | MOMENTUM 5 réel |
|---|---|---|
| Edge 158.0.4370.45, Windows, profil isolé sans écran | PASS. Web Serial présent, contexte sécurisé sur la boucle locale, verrou inter-onglets disponible. Port injecté pour tester trois réponses fragmentées, permission refusée et fin de flux. Les trois lectures attendues ont été observées et le port simulé a fermé après libération des verrous. | NON TESTÉ. Sélecteur Bluetooth réel, service RFCOMM et concordance native. |
| Vivaldi 8.3.4191.47, Samsung | NON CONCLUANT. Le profil isolé sans écran n'a pas livré d'état DOM exploitable. | NON TESTÉ |
| Chrome, Samsung si présent | NON TESTÉ | NON TESTÉ |
| Edge/Chrome/Vivaldi natifs sous Bazzite | NON TESTÉ | NON TESTÉ |
| Navigateurs Chromium sous Flatpak, Bazzite | NON TESTÉ | NON TESTÉ |
| macOS, autres navigateurs et mobile | NON TESTÉ | NON TESTÉ, hors périmètre prioritaire |

La simulation Edge ne couvre pas extinction du casque, veille, fermeture d'onglet, port réellement détenu par le daemon ni arbitrage de deux onglets avec matériel. Le test de déconnexion injecte une fin de flux. Le guide indique comment rejouer ces scénarios sur le poste.

Sur le Samsung, les quatre fichiers servis sur `127.0.0.1:4173` ont été comparés octet pour octet à la sortie locale de construction. La référence native mesurée pendant la campagne est **MOMENTUM 5, micrologiciel 6.21.5, batterie 70 %**. Le daemon natif était encore actif au dernier contrôle. Le test physique est en attente de la libération vérifiée du port et de la sélection du casque dans Edge.

## Sécurité et confidentialité

Le chemin d'envoi utilise trois GET Sennheiser connus, sans charge utile et sans identifiant paramétrable. Le filtre du sélecteur et `getInfo()` imposent le service GAIA. L'identification précède la lecture batterie. Le modèle affiché est générique, les messages sont bornés, les deux autres valeurs sont numériques. Aucun nom de périphérique, adresse, numéro de série, profil ou trame n'apparaît dans les diagnostics. Le navigateur ne reçoit aucun ordre d'arrêter le daemon.

Dans le test Edge, les quatre URL observées pour la page sont locales. La CSP borne les scripts, styles et connexions à l'origine, avec la permission nécessaire au module WASM. Aucun stockage applicatif persistant. Les preuves ne couvrent pas le comportement réseau propre au navigateur hors de la page.

## Décision

**NO-GO pour WEB-02.** La preuve logicielle est acquise sur les scénarios ci-dessus. Il manque l'ouverture du service personnalisé sur le M5, la concordance des trois valeurs avec le client natif, la libération effective du port et les cas de concurrence et de reprise. Rejouer la checklist sur le Samsung puis sur Bazzite avant décision. WEB-02 requiert ensuite un accord séparé.
