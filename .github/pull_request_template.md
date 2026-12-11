<!-- English or French · En français ou en anglais -->

## En bref · Summary

<!-- Qui est concerné et qu’est-ce qui change ? / Who is affected and what changes? -->

## À faire après la mise à jour · After updating

<!-- Actions par système, ou « Rien de particulier » avec la raison.
     List actions by platform, or explain why no action is needed. -->

## Vérifications · Checks

<!-- Indiquer les résultats et les contrôles applicables restant à faire.
     List results and any relevant checks still pending. -->

- [ ] Documentation : liens, ancres et traduction relus / links, anchors and translation reviewed (`python scripts/verifier-documentation.py`)
- [ ] Code Rust / Rust changes : `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
- [ ] Confidentialité / privacy : `sh scripts/verifier-confidentialite.sh`

## Headphones · Casque

<!-- Aucune commande touchée ? Sinon : trames exactes, source (capture de l'app),
     essai sur le casque avec relecture et retour à la valeur d'origine,
     modèle et micrologiciel utilisés. -->
