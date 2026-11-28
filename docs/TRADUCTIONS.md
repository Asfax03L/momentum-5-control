# Inventaire des traductions techniques

Référence `40d3518`. À la racine, l'anglais est le fichier par défaut et le français est en `.fr.md`. Dans `docs/`, l'anglais porte `.en.md`. Conserver les liens publics historiques en français.

| Ensemble | Langues observées | Travail |
|---|---|---|
| README, CONTRIBUTING, SECURITY | FR/EN | Paires introduites ou alignées en PR 89. Vérifier leurs pointeurs à chaque nouveau document de référence. |
| GUIDE, FAQ, INSTALLATION, COMPATIBILITE | FR/EN | Relire les parcours Windows et les formats quand le centre de téléchargement arrive. La mention Windows 10/11 existe dans les deux guides d'installation, alors que la qualification du projet décrit Windows 11. |
| ARCHITECTURE, INTERFACES, VERSIONS, CTL, LINUX | FR | Prioritaires pour un contributeur anglophone. Intégrer D-Bus et IPC dans la traduction des sections existantes, garder noms de méthodes, unités, fichiers et exemples. |
| MOMENTUM5, SECURITE, RESSOURCES, VERIFIER | FR | Traduire les preuves et exceptions avec dates, modèles, micrologiciels et distinction entre hypothèse, simulation et matériel. |
| ROADMAP, PARITE, SOUMISSIONS | FR | Traduire la feuille de route et l'état courant des canaux, puis réviser avec les jalons réels. |
| CHANTIER | FR | Traduire l'état actif et les réserves dans la feuille de route anglaise en priorité. Garder le journal daté consultable. |
| CHANGELOG et notes de publication | FR | Publier des notes bilingues à partir du prochain candidat. Garder les entrées historiques et le contrat de [notes-publication.py](../scripts/notes-publication.py). |
| `docs/historique/`, `docs/versions/`, registre JSON | Historique ou données | Exclure les migrations historiques du contrôle de parité. Ne jamais traduire les clés du registre. |
| Site accueil, guide, FAQ | FR/EN | Les pages issues de Pandoc ont un sélecteur de langue. Étendre ce modèle à Téléchargement. |

## Navigation et contrôles

Commencer par l'architecture et le contrat de compatibilité, puis ajouter un index développeur et un glossaire compact (GAIA, RFCOMM, SDP, D-Bus et IPC). Relier les sections de compilation, tests, accessibilité et publication depuis CONTRIBUTING. Chaque couple actif doit pointer dans les deux sens. Dans le texte, les erreurs, exemples d'API, blocs de commandes et identifiants restent utilisables mot pour mot.

Utiliser un registre volontaire de paires obligatoires. Vérifier la présence, la résolution des liens et des ancres internes avec les mêmes identifiants que GitHub ou Pandoc selon le rendu. Vérifier que les fences sont fermées et contrôler les commandes explicitement déclarées stables. Signaler un document potentiellement ancien quand le français change sans mise à jour ou confirmation explicite de l'anglais dans la même PR. Faire de ce signal un avertissement. Exclure les archives, les pages rendues déjà vérifiées par `verifier-site.py` et les références réseau du contrôle bloquant.
