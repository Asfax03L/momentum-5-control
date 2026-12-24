# Inventaire des traductions

État au 24 décembre 2026. À la racine, les pages anglaises sont les fichiers sans suffixe et les pages françaises portent `.fr.md`. Dans docs/, l'anglais porte `.en.md`. Les références historiques et les preuves françaises conservent leurs adresses et leur contenu.

| Surface | Couverture | Vérification et suite |
|---|---|---|
| Accueil du dépôt, contribution et sécurité | FR / EN | Navigation revue. Les README pointent vers le centre de téléchargement dans la langue de la page. |
| Guide, FAQ, installation et compatibilité | FR / EN | Liens vers les guides anglais revus. Les résultats matériels originaux restent cités lorsqu'ils portent la preuve. |
| Architecture, CLI, développement, interfaces, Linux, MOMENTUM5, parité, ressources, feuille de route, sécurité, soumissions, vérification, versions | FR / EN | Le contrôle documentaire vérifie les liens, les ancres et les exemples de commandes stables. |
| Captures GAIA | Synthèse EN, preuves FR | Annexe anglaise et index des captures dans la PR #100. Les registres et les relevés exhaustifs conservent leurs identifiants. |
| Qualification 1.8.0 et WEB-01 | FR / EN dans leurs PR | Les trois documents actifs de qualification sont suivis dans la PR #98. Le rapport et le guide de construction Web sont dans la PR #99. |
| WinUI · sept pages en démonstration | FR / EN | Les sept PNG de 978 × 681 ont été contrôlés visuellement et versés à la [galerie anglaise](CAPTURES-WINUI.en.md). La démonstration utilise un casque simulé. |
| WinUI · aides, assistant, notifications et erreurs | FR / EN pour les textes du catalogue | Les tests couvrent les libellés présents dans le catalogue, les paramètres de formatage et l’assistant de premier lancement. Les notifications sont construites par le service. Les erreurs système injectées, les infobulles et l'affichage des toasts réels restent à vérifier en session. |
| WinUI · détection et préférence | FR / EN | L’ordre est `OPENHEADSET_LANG`, choix du profil, chaîne `LC_ALL / LC_MESSAGES / LANG`, puis langue d’affichage Windows. Le choix prend effet au prochain processus. Les tests isolent le fichier `langue.txt` et testent la relance, la surcharge et le retour à automatique. |
| Installateur et intégration Windows | FR / EN pour Inno Setup | Les ressources personnalisées, dont les messages de prérequis et les descriptions du raccourci, ont les mêmes clés et paramètres dans les deux langues. La langue d’Inno Setup suit sa propre sélection. Le script ZIP, ses erreurs et certains diagnostics techniques restent en français. |
| Applications KDE et GNOME | FR / EN dans le catalogue existant | Inventaire documentaire uniquement pour ce chantier. |
| Site d’accueil, guide, FAQ, téléchargement | FR / EN | Les pages anglaise et française disposent chacune d’un sélecteur de système et d’un accès aux versions stables. |
| Aide CLI et diagnostic copié | FR, avec messages génériques de Clap en anglais | Le relevé avec `OPENHEADSET_LANG`=en confirme que les descriptions CLI restent françaises. Plan de traduction opt-in ci-dessous. |
| Notes de version | FR / EN depuis la 1.8.0 | Les deux langues sont dans le [journal des versions](../CHANGELOG.md), d'où viennent les notes publiées. [Brouillon de la 1.8.0](NOTES-1.8.0-bilingues.md) conservé. |
| Archives et données | FR et données structurées | Changelog historique, `docs/historique/`, `docs/versions/` et registre des preuves préservés. |

Les noms d’exemple `Travail`, `Transport`, `Écoute` et `Neutre` sont visibles dans la démonstration anglaise. Ils viennent des données d’exemple et restent utilisables tels quels dans les scènes et scripts. Les libellés de navigation, les contrôles ANC et les titres des sections visibles ont été vérifiés sur les captures. Dans À propos, le modèle et le micrologiciel simulés produisent ensemble « Simulated Simulated ». C’est une répétition propre aux données de démonstration.

Les tests WinUI d’accessibilité et de premier lancement ont passé en français et en anglais sur le run des captures. Le client WinUI installé sur le Samsung n’expose pas de produit, de description ni de version dans les propriétés de son EXE. La version visible vient d’À propos. Le programme d’installation possède ses propres ressources de version et descriptions localisées. [CI des captures](https://github.com/Asfax03L/momentum-5-control/actions/runs/46290280512)

## Aide CLI, erreurs et diagnostic

L’aide de ctl est déclarée dans Clap et le diagnostic copié est composé dans momentum-core. Les messages d’erreur d’entrée de Clap et les erreurs remontées par le système forment deux sources supplémentaires. Établir un inventaire par canal avant la traduction. L’export de paramètres, la sortie `--json`, les codes de sortie, les valeurs d’énumération, les commandes, les méthodes IPC et les noms de fichiers restent les références des scripts.

Proposition après la 1.8.0. Conserver l’aide historique et offrir une variante anglaise explicite. Générer l’aide à partir du même arbre Clap, avec des descriptions localisées, et conserver le manuel et les complétions existants par défaut. Ajouter une commande d’export de diagnostic en anglais uniquement après vérification des usages aval. Traduire les libellés de présentation et le texte humain, tout en conservant les codes, valeurs et messages bruts du système lorsqu’ils servent de preuve. Réutiliser le même masquage des noms, adresses, chemins, numéros de série et profils dans chaque langue. Les tests doivent comparer la structure JSON, les codes de sortie, la destination stdout/stderr et les octets des exports encadrés par le contrat.

### Alias CLI proposés pour revue

| Commande historique | Alias anglais proposé |
|---|---|
| `ctl etat` | `ctl status` |
| `ctl reconnecter` | `ctl reconnect` |
| `ctl reglages` | `ctl settings` |
| `ctl niveau` | `ctl noise-level` |
| `ctl scene` | `ctl apply-scene` |

Ces alias n’existent pas dans la version 1.9.0. Après accord, utiliser des alias du même sous-arbre Clap. Vérifier les collisions et l’aide, puis démontrer l’équivalence sur les paramètres, les codes de sortie et les sorties structurées. Les options historiques, les valeurs de mode et les scripts de distribution gardent leur interprétation actuelle.

## Architecture pour d’autres langues

Le catalogue anglais actuel est embarqué. Les libellés français constituent les clés. Les clients déterminent une langue au démarrage et appellent tr, `trf` ou `translate`. L’ajout d’une langue demande aujourd’hui de modifier l’énumération Lang, le choix dans les interfaces et l’initialisation du catalogue.

Proposer un registre de catalogues embarqués généré à la compilation. Chaque catalogue déclare son tag, le nom affiché dans sa langue, sa langue de repli et ses libellés. Le moteur résout une préférence ou une locale par tag exact puis par langue principale. Il conserve le comportement actuel pour fr, en, auto et les locales sans catalogue. Les interfaces lisent les choix du registre. Les points d’entrée du code métier continuent d’appeler les mêmes fonctions de présentation. Les fichiers `langue.txt` actuels restent valides.

Dans une première étape, garder les clés françaises existantes et vérifier les clés dupliquées, les variables, les retours à la ligne et les replis. En cas de besoin avéré de pluriels ou de réordonnancement, introduire des arguments nommés dans le moteur de présentation avec une migration progressive et des tests. Déclarer les chaînes machine, commandes et valeurs protocolaires hors du catalogue. Utiliser des catalogues livrés avec l’application et contrôlés en CI.

### Proposition pour l’allemand

Après accord, faire relire un glossaire et un lot pilote WinUI composé de l’accueil, du choix de langue et de la première étape de l’assistant. Propositions initiales à valider avec un locuteur germanophone. Casque → Kopfhörer, Réduction de bruit → Geräuschunterdrückung, transparence → Transparenzmodus, préréglage → Voreinstellung, reconnecter → erneut verbinden. Vérifier de et de-DE, les accents, la largeur des libellés et la navigation au clavier. Conserver les messages anglais en repli pour les chaînes non traduites du pilote. Élargir après validation du lot et de la terminologie.

## Contrôles

- Commandes de vérification locales et CI : python scripts/verifier-documentation.py, python scripts/verifier-internationalisation.py, cargo test -p momentum-core --test langue_processus et cargo test -p momentum-core --lib i18n::tests.
- Un changement de page française sans édition de son homologue déclenche un avertissement de relecture. Les notes datées, les preuves historiques et les données structurées ne relèvent pas de la parité de traduction.
- Vérifier les commandes et identifiants contre le document de référence. Signaler une chaîne française visible en anglais avec la version, la page et le scénario. Utiliser des données de démonstration dans les captures.
