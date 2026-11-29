# WEB-01 · preuve de faisabilité locale

[English](README.en.md)

Le prototype sert une page statique sur la boucle locale. Il ouvre uniquement le service RFCOMM GAIA documenté après une sélection explicite. Rust fixe les trois lectures dans l'ordre modèle, micrologiciel, batterie. Il termine l'essai si le modèle ou le micrologiciel ne correspond pas à MOMENTUM 5 6.21.5.

## Construire et ouvrir la page

Depuis la racine du dépôt, avec la toolchain du projet, Node.js 22.12+ ou 20.19+ compatible avec Vite 8 et `wasm-bindgen-cli` 0.2.130 :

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

Ouvrir `http://127.0.0.1:4173/`. En cas de cible Cargo personnalisée, adapter le chemin passé à `wasm-bindgen`. Les installations d'outils et de dépendances précèdent l'essai. Une fois la page construite, ses ressources se chargent depuis le serveur local.

## Rejouer les vecteurs

Télécharger le [fichier de vecteurs publics](https://github.com/jarek102/ohr/blob/b0344e1053f096d542aec727320a7247eebded6b/vectors/framing.json) séparément. Son SHA-256 est `52d5de18d9f55bc03a1ddfb19114d9a4340ae10a7fd570bef0b48114ae12c8f0`. L'option `vecteurs` ajoute un point d'entrée de test. Le build de la page utilise l'adaptateur sans cette option.

```sh
cargo run --manifest-path crates/momentum-web/Cargo.toml --locked --features vecteurs --example vecteurs -- framing.json
cargo build --manifest-path crates/momentum-web/Cargo.toml --locked --target wasm32-unknown-unknown --release --features vecteurs
wasm-bindgen crates/momentum-web/target/wasm32-unknown-unknown/release/momentum_web.wasm --target web --out-dir web-01/pkg-vecteurs
node web-01/compare-vectors.mjs framing.json
```

Les deux sorties doivent être identiques. Ce fichier contient 19 vecteurs de trames ou de flux et 4 vecteurs hors de ce périmètre. Le comparateur natif historique du CLI est aussi applicable au même fichier.

## Vérification sur casque

1. Sur le Samsung, confirmer l'appairage dans Windows 11, puis relever modèle, micrologiciel et batterie depuis le client natif. Pour cette comparaison, utiliser l'interface ou `ctl --service-requis --json etat`. Garder le relevé JSON local.
2. Fermer le client et, si le service possède encore le port, quitter ce service manuellement. Dans Edge, ouvrir la page locale et cliquer sur **Sélectionner le casque**. Noter uniquement le résultat du sélecteur, le modèle générique, la version et le pourcentage.
3. Comparer avec le relevé natif rapproché dans le temps, câble et lecture audio dans le même état. Relever l'éventuelle différence. Après l'annonce **Port fermé**, rouvrir le client natif et vérifier que la lecture fonctionne à nouveau.
4. Rejouer en annulant le sélecteur, avec une permission refusée, avec le service natif en possession du port et avec deux onglets du même serveur local. Confirmer que la page ne quitte jamais le service natif et qu'un onglet concurrent ne démarre pas une deuxième session.
5. Pendant un nouvel essai, éteindre le casque, déconnecter Bluetooth, mettre le PC en veille ou fermer l'onglet, chaque fois dans un essai séparé. Noter l'erreur, la possibilité de réouvrir le port depuis une session neuve et tout port qui reste occupé.
6. Rejouer sous Vivaldi, puis Chrome s'il est installé. Sous Bazzite, consigner navigateur, version et installation native ou Flatpak. Comparer les deux distributions sans modifier les permissions du sandbox pour contourner un refus. Ne partager ni capture du sélecteur ni identifiant.

## Conception et confidentialité

Le cœur Rust fournit le framing, le découpage de flux et l'interprétation des réponses. Le crate autonome ne lie aucun transport vers le navigateur. BlueZ et Windows restent des dépendances conditionnées au système par le cœur. L'adaptateur ne construit ni le client synchrone ni ses appels à l'horloge native. Il fixe la langue avant de traiter une réponse, ce qui évite la lecture de préférences système. Le shell TypeScript utilise Web Serial et les délais du navigateur.

Une demande en attente au plus. Une réponse d'un autre vendor, une notification ou un identifiant différent ne font pas avancer la séquence. La fermeture annule le flux entrant, libère les verrous et ferme le port. Le navigateur décide de la durée d'une ouverture ou fermeture en cours. Après une fermeture d'onglet ou une suspension, la disponibilité effective du port doit être vérifiée.

La page a une CSP qui limite les ressources à l'origine locale. Aucun service worker, backend applicatif, appel tiers, stockage de diagnostic ni envoi de valeur dans une URL. Le modèle affiché est générique. Le micrologiciel et le pourcentage sont les seules valeurs issues de la lecture qui sont affichées. Pas de journal de trames ou d'adresse. Le programme ne contient ni champ d'entrée hexadécimal ni voie pour émettre d'autres commandes.

[Documentation Web Serial](https://wicg.github.io/serial/) · [Chrome RFCOMM](https://developer.chrome.com/blog/serial-over-bluetooth/) · [wasm-bindgen](https://github.com/wasm-bindgen/wasm-bindgen) · [Vite](https://vite.dev/guide/static-deploy) · [Référence architecturale consultée](https://github.com/xndbogdan/sennheiser-control/blob/main/web/README.md)
