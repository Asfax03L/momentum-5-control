# Politique de versions

[English](VERSIONS.en.md)

À partir de la **1.0.0**, Momentum 5 Control suit le
[versionnage sémantique](https://semver.org/lang/fr/) : `MAJEUR.MINEUR.CORRECTIF`.

- **CORRECTIF** (1.0.1) : corrections seulement, sans nouvelle fonction ni
  changement d'interface publique.
- **MINEUR** (1.1.0) : nouvelles fonctions ; tout ce qui marchait avec une
  1.x continue de marcher.
- **MAJEUR** (2.0.0) : une interface publique ci-dessous change de façon
  incompatible. Ce changement est annoncé dans `CHANGELOG.md` au moins une
  version mineure avant, quand c'est possible.

## Ce que veut dire « 1.0 »

- Les commandes d'écriture du service et des interfaces sont **essayées sur le casque**
  (MOMENTUM 5, micrologiciel listé dans le README). Les nouveaux parcours
  d'interface peuvent être vérifiés en démonstration et en CI ; cela ne
  constitue pas une séance d'écoute ni une nouvelle qualification matérielle.
  Ces limites sont indiquées dans les notes de version.
- Les fichiers, la ligne de commande et l'API ci-dessous sont **stables**
  pour toute la série 1.x.
- Le périmètre reste celui de la [ROADMAP](ROADMAP.md) : jamais de mise à
  jour du micrologiciel, de réinitialisation d'usine, de nouveau test
  auditif ni de suppression d'appairage.

## Interfaces publiques (stables en 1.x)

1. **Fichiers du dossier des données** : `scenes.txt`, `prereglages.txt`,
   `raccourcis.txt`, `panneau.txt`, `apparence.txt`, `langue.txt`,
   `mises-a-jour.txt`, `assistant.txt`, `notifications.txt` (1.1),
   `batterie.csv`, `journal.csv` (1.1), `casque.txt`.
   Une version 1.y lit les fichiers écrits par toute version 1.x
   antérieure ou égale. Une version mineure peut ajouter des clés ou des
   réglages ; revenir à une version plus ancienne n'est pas garanti. Les
   fichiers d'une installation 0.16 sont lus tels quels par la 1.0.
2. **Sauvegarde des réglages** (JSON `version: 1`) : une version 1.y
   importe toute sauvegarde `version: 1` faite par une 1.x antérieure ou
   égale (comme pour les fichiers, une sauvegarde plus récente qui utilise
   un réglage ajouté depuis, une scène automatique par exemple, peut être
   refusée par une version plus ancienne). Un format incompatible
   prendrait le numéro 2, refusé clairement par les versions qui ne le
   connaissent pas.
3. **`ctl`** : noms des commandes et des options, sortie `--json` en
   version `1` (une clé existante garde son nom et son sens ; des clés
   peuvent s'ajouter), codes de sortie `0` succès, `1` refus ou
   annulation, `2` non appliqué ou arguments invalides, `3` résultat
   inconnu. Le texte destiné aux humains peut changer.
4. **API D-Bus du service** (Linux) : nom `org.openheadset.Control`,
   interface `org.openheadset.Control1` sur `/org/openheadset/Control`
   (méthodes `Command`, `Submit`, `Snapshot`, `Scenes`, signal `Event`,
   propriétés `Connected`, `Battery`, `Name`). Un changement incompatible
   passerait par une interface `Control2`, offerte à côté de `Control1`
   pendant au moins une version mineure.

## Ce qui n'est pas une interface publique

Disposition et textes des interfaces graphiques, traductions, journaux,
texte du diagnostic, sortie de `probe`, canal nommé Windows entre le
service et ses clients (toujours de la même installation), crates Rust
internes (non publiées sur crates.io). Ils peuvent changer dans n'importe
quelle version.

## Préréglages depuis la 1.3.0

Les lignes historiques `nom = gains` sont conservées ; les topologies
s'ajoutent dans des commentaires. Une version récente lit les anciens
fichiers sans perdre leurs courbes, mais demande une association explicite
aux fréquences documentées du M5 et aux limites courantes avant application.
Les interfaces WinUI et KDE proposent cette action sans écriture au casque.
Une ancienne version peut retirer ces commentaires en réenregistrant le
fichier ; il faudra alors réassocier les préréglages dans la version récente.

## Assistant EQ depuis la 1.4.0

L'assistant EQ (1.4.0) conserve le format des préréglages et n'ajoute aucune
commande à l'API. Ses copies initiales sont des courbes indépendantes dans
`assistant-eq/`, importables par le parcours existant. Elles ne sont pas
incluses dans l'export JSON des réglages et ne sont pas purgées automatiquement.

## Sidetone depuis la 1.5.0

Le champ `sidetone` s'ajoute au résultat JSON de `ctl` et à l'état du service.
La sortie historique de `ctl etat --json` ne change pas. `ctl barre` suit le
format du module `custom` de Waybar : elle n'est pas versionnée comme les autres
sorties.

## Batterie système et codec depuis la 1.6.0

Quand il ne joint pas le casque, le service transmet aussi la batterie annoncée
par le système. `ctl barre` l'affiche avec la mention « (système) » et la classe
`batterie-systeme`. La sortie historique de `ctl etat --json` ne change pas. `ctl codec` lit et change le
profil de PipeWire : sa sortie texte n'est pas versionnée.

## Depuis la 1.7.0

`notifications.txt` gagne la clé `batterie-pleine` (`oui` par défaut) : avis
quand le casque indique 100 % câble branché. Un fichier sans cette clé garde
ses autres choix. Sous Windows, le service transmet aussi la batterie annoncée
par le système quand il ne joint pas le casque, comme sous Linux depuis la 1.6.0.
Le client GNOME accepte `--panneau` et `--cache`.

## Depuis la 1.10.0

Dans `scenes.txt`, `auto` accepte aussi `lieu:LATITUDE,LONGITUDE,RAYON`. Une
version plus ancienne ignore ces scènes, et refuse d'enregistrer une scène ou
de sauvegarder les réglages tant qu'elles existent. Sous Linux, elles sont
gardées mais ne se déclenchent pas.

## Depuis la 1.9.0

`panneau.txt` gagne la clé `lecteurs` (`oui` par défaut) : boutons des lecteurs
du PC. Un fichier sans cette clé garde ses autres choix. Dans `scenes.txt`,
`auto` accepte aussi `application:NOM` et `reseau:NOM`. Une version plus
ancienne ignore ces scènes, et refuse d'enregistrer une scène ou de sauvegarder
les réglages tant qu'elles existent. Elle refuse aussi une sauvegarde dont
`panneau.txt` contient `lecteurs`.

`ctl` gagne `pause-transparence`, `media` et `minuterie`, et la sortie `--json`
des réglages la clé `pause_transparence`. Après `mode`, `niveau`, `anti-vent`,
`nom` et `volume-invites`, `etat` ne contient que les valeurs relues, comme la
documentation l'annonçait déjà ; les autres valent `null`. Le format de
`ctl etat --json` ne change pas. En texte, `ctl connexions` et `ctl nom`
rendent le code `1` quand le casque est absent. `ctl scene` rend `2` ou `3`
quand la relecture contredit la demande ou n'a pas pu se faire. `--device` est
vérifié aussi quand le service tourne : un nom vide, commun à plusieurs casques
ou différent de celui du casque connecté est refusé.

L'API D-Bus garde ses méthodes, son signal et ses propriétés. L'état et les
commandes en JSON gagnent le réglage de pause en transparence.

## Micrologiciel du casque

Une nouvelle version du micrologiciel peut changer le comportement d'une
commande. Dans ce cas, la commande repasse en lecture seule jusqu'à une
nouvelle validation sur le casque : ce n'est pas une rupture de la
politique de versions, mais une correction (version CORRECTIF).

## Versions maintenues et sécurité

Seule la dernière version mineure 1.x reçoit des corrections ; une faille
corrigée sort en version CORRECTIF. Signalement des failles et délais :
[SECURITY.fr.md](../SECURITY.fr.md).

Pas de calendrier fixe : une version sort quand les contrôles requis sont
réussis. Toute nouvelle écriture attend son essai sur le casque ; les
parcours logiciels et les limites des essais matériels sont signalés séparément.
