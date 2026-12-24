# Chantier 1.9 — Parité GNOME et confort

Journal ouvert le 12/11/2026 sous le nom de chantier 1.9. Les lots logiciels ont été publiés dans la [v1.8.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.8.0) le 29/11/2026. Les décisions et le journal ci-dessous conservent le découpage d'origine. Les [essais restants](#ce-qui-reste) tiennent compte de la qualification du candidat.

## Objectif initial (12 novembre 2026)

Le client GNOME (`momentum-gtk`) offre ce que le client KDE offre déjà et
qui lui manque ; les réglages grisés disent pourquoi dans KDE et GNOME ; des
exemples prêts à copier existent pour les barres d'état.

**Fini veut dire** : chaque lot fusionné dans `main` avec la CI verte ; le
client GNOME compilé et son essai sans écran (`--demo --essai-interface`)
réussi ; `docs/PARITE.md`, `docs/ROADMAP.md` et `CHANGELOG.md` à jour.

**Hors périmètre** : toute commande nouvelle vers le casque (aucune dans ce
chantier) ; l'écoute au lecteur d'écran et l'essai Decky en mode jeu, qui
demandent le mainteneur ; la publication de la 1.9, qui demande son accord ;
l'essai de reconnexion sous Windows (dernier point de la 1.8).

## Lots

| Lot | Contenu | Preuve | État |
|---|---|---|---|
| 1 | GNOME, page Mon son : saisie des gains en texte, export pour Equalizer APO | essai sans écran étendu (gains saisis puis relus) | ✅ 12/11/2026 |
| 2 | GNOME, pages À propos et Batterie : sauvegarde et restauration des réglages, langue, notifications au choix, journal local, effacement de l'historique | essai sans écran étendu (notification enregistrée puis remise, sauvegarde écrite puis examinée) ; captures relues | ✅ 12/11/2026 |
| 3 | GNOME : contenu du panneau rapide (bruit, curseur, profil, quatre scènes), raccourcis (liste et bouton de configuration du bureau) | essai sans écran étendu (curseur du panneau retiré puis remis) ; captures relues | ✅ 12/11/2026, portail réel à essayer |
| 4 | KDE et GNOME : raison affichée sous un réglage grisé (suivi de tête, audio spatial, valeur non lue) | test du cœur ; essais sans écran des deux clients étendus ; captures relues | ✅ 15/11/2026 |
| 5 | Barres d'état : module et style Waybar à partir de `ctl barre` | Waybar 0.15 lancé dans un écran virtuel, deux captures relues | 🟡 15/11/2026 : Waybar fait ; Omarchy non essayé ; Noctalia non fourni |
| 6 | Documentation : parité, feuille de route, journal des versions, FAQ | vérificateur de liens | ✅ 15/11/2026 |
| 7 | GNOME : assistant de premier lancement ; page À propos sans doublon | essai de l'assistant sans écran, en français et en anglais (aussi en CI) ; capture relue | ✅ 15/11/2026 |

## Décisions

- **Le cœur d'abord.** Toute la logique (analyse des gains, sauvegarde,
  préférences du panneau, raisons d'indisponibilité) existe déjà dans
  `momentum-core` et sert au client KDE. Le client GNOME la branche ; il ne
  la réécrit pas.
- **Compilation du client GNOME** : sur le PC fixe, dans la boîte
  `momentum-dev` (GTK 4.22, libadwaita 1.9). Windows ne compile pas GTK.
- **Une PR par lot**, fusionnée quand la CI est verte.

## Constats d'inventaire (12/11/2026)

Absents du client GNOME et présents dans le client KDE, en plus de la liste
de `docs/PARITE.md` : les notifications au choix, le journal local
(consultation, export, effacement), l'effacement de l'historique de
batterie, l'avis de nouvelle version et l'assistant de premier lancement.
Les trois premiers entrent dans le lot 2 et l'assistant dans le lot 7. L'avis
de nouvelle version reste à décider (il demande un client HTTP que le client
GNOME n'a pas).

## Journal

- 12/11/2026 — Inventaire fait, plan écrit, branche `chantier-1.9`.
- 12/11/2026 — Lot 1 : compilé dans la boîte `momentum-dev` (clippy sans avis), essai
  sans écran réussi, avec l'étape nouvelle « gains saisis en texte relus ».
  L'export APO n'a pas d'étape d'essai : il écrit dans le dossier Documents.
- 12/11/2026 — Lot 2 : essai sans écran réussi avec un dossier de données
  temporaire (`XDG_DATA_HOME`). Captures des pages Mon son, Batterie et À propos
  relues : mise en page correcte. Les fenêtres de choix de fichier et les
  confirmations d'effacement ne sont pas essayées automatiquement.
  Vu au passage, non corrigé : la page À propos affiche deux fois Modèle et
  Micrologiciel (`about_rows` puis `device_rows`).
- 12/11/2026 — Lot 3 : essai sans écran réussi ; captures de la page Scènes, de
  la page À propos et du panneau relues. Interface du portail relevée sur le
  PC fixe (xdg-desktop-portal 1.22, `GlobalShortcuts` version 2) :
  `ConfigureShortcuts(o, s, a{sv})` et `ShortcutsChanged(o, a(sa{sv}))`.
  **Non essayé** : la liste des touches et le bouton « Modifier dans les
  réglages du bureau… » demandent un vrai bureau (rien en démonstration) ;
  essai guidé avec le mainteneur à prévoir.
- 15/11/2026 — Lots 1 à 3 fusionnés (PR #83, #84, #85). Lot 4 : la raison
  vient de `home_presentation::Availability::hint`, déjà utilisée par WinUI
  sous une autre forme. Le casque absent et la lecture seule ne sont pas
  répétés sous chaque réglage : le bandeau les annonce. Le curseur
  ANC ↔ transparence n'est pas concerné : KDE et GNOME ne le grisent pas hors
  du mode Personnalisé.
- 15/11/2026 — Lot 4 en PR #86. Lots 5 et 6 dans une seule PR (documentation et
  deux fichiers d'exemple).
  Lot 5 : l'essai réel a trouvé un défaut de l'exemple : Waybar 0.15 refuse
  `{icon} {}` et exige `{icon} {text}` ; corrigé et noté dans `LINUX.md`.
  Noctalia : la version 5 n'affiche pas la sortie d'une commande dans son
  bouton personnalisé (page de sa documentation 5.0.1) ; la page des widgets
  scriptés a répondu « introuvable ». Aucun module n'est écrit sans cette
  lecture.
  Vu au passage et corrigé : l'aide de `ctl nom` annonçait encore 32 caractères.
  `CHANGELOG.md` a maintenant une section « À venir (non publié) » pour la 1.8
  et la 1.9.
- 15/11/2026 — Lot 7, ajouté après l'inventaire : l'assistant de premier
  lancement ne demandait aucun client HTTP, il est donc fait (`assistant.rs`,
  action `app.assistant`, essai `--demo --essai-assistant` ajouté à la CI). Les
  réglages Bluetooth s'ouvrent par `gnome-control-center bluetooth`, ou par
  `systemsettings kcm_bluetooth` sous KDE : **non essayé**, l'essai sans écran
  ne presse pas ce bouton. Le doublon de la page À propos est corrigé.
- 16/11/2026 — Lots 5 à 7 fusionnés (PR #87, #88). Hors chantier, à la demande
  du mainteneur : vitrine du dépôt en anglais et en français. Convention
  retenue : à la racine, l'anglais est le fichier sans suffixe (`README.md`,
  `CONTRIBUTING.md`, `SECURITY.md`) et le français porte `.fr.md` ; dans
  `docs/`, le français reste le fichier sans suffixe et l'anglais porte
  `.en.md`. Les captures anglaises ont montré quatre textes de l'accueil GNOME
  restés en français : corrigés. L'image d'aperçu (`assets/social-preview.png`)
  se dépose à la main dans les réglages du dépôt.

## Ce qui reste

Demande le mainteneur :

1. Reprendre la reconnexion depuis les paramètres Bluetooth de Windows. L’extinction/rallumage et la veille/reprise ont réussi sur le Samsung. La reconnexion depuis les paramètres a échoué ([W03](ESSAI-SAMSUNG-1.8.0.md)).
2. **Raccourcis du client GNOME sur un vrai bureau** : la page À propos doit
   lister les raccourcis avec leurs touches, et « Modifier dans les réglages du
   bureau… » doit ouvrir les réglages.
3. **Effacement du journal et de l'historique** depuis le client GNOME, avec le
   service réel.
4. Écoute au lecteur d'écran ; extension Decky en mode jeu.

À décider :
- avis de nouvelle version dans le client GNOME (demande un client HTTP) ;
- module pour Noctalia, sur une installation réelle.
