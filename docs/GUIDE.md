# Guide d'utilisation

*[English version](GUIDE.en.md) · [Questions fréquentes](FAQ.md)*

Momentum 5 Control règle le casque Sennheiser **MOMENTUM 5** depuis un PC
Windows 11 ou Linux (KDE Plasma), sans l'application mobile. Projet **non
officiel**, sans lien avec Sennheiser ni Sonova. Seuls les réglages validés
sur le casque sont modifiés ; tout le reste est en lecture seule. Ni mise à
jour du micrologiciel, ni réinitialisation d'usine.

## 1. Installer

### Windows 11

1. Télécharger l'installateur
   `openheadset-control-vX.Y.Z-windows-x86_64-installateur.exe` sur la page
   [Releases](https://github.com/Asfax03L/momentum-5-control/releases).
2. Le lancer : installation pour l'utilisateur courant, sans droits
   administrateur. Les exécutables ne sont pas signés : SmartScreen peut
   demander une confirmation (« Informations complémentaires » > « Exécuter
   quand même »).
3. L'interface demande **Windows App Runtime 2 x64** (2.6.4.0 ou plus
   récent) et le **redistribuable Visual C++ v14 x64**. S'il en manque un,
   l'installateur s'arrête sans rien changer et l'indique
   ([où les trouver](INSTALLATION.md)). Windows 10 et ARM64 restent à
   qualifier.

Désinstallation : Paramètres > Applications. Vérifier l'authenticité d'un
téléchargement : [VERIFIER.md](VERIFIER.md).

### Linux (KDE Plasma, Bazzite)

- **Flatpak** (recommandé sur Bazzite et les systèmes en lecture seule) :
  `flatpak install --user openheadset-control-vX.Y.Z-x86_64.flatpak`.
- **Debian, Ubuntu** : `sudo apt install ./openheadset-control_X.Y.Z-1_amd64.deb`.
- **Fedora** : `sudo dnf install ./openheadset-control-X.Y.Z-1.x86_64.rpm`.
- **Arch** : `PKGBUILD` dans le dépôt (`packaging/aur/`), ou l'archive.
- **Script** : `./installer-linux.sh` depuis l'archive `.tar.gz`, sans `sudo`.

Ne pas installer le Flatpak et un paquet à la fois : un seul service peut
tourner. Détails, widget Plasma et mode jeu : [LINUX.md](LINUX.md).

## 2. Premier lancement

Au premier lancement, un **assistant** passe en revue :

1. **Bluetooth** : il doit être activé (bouton « Ouvrir les paramètres
   Bluetooth »).
2. **Appairage** : il se fait dans les paramètres Bluetooth du système
   (mode appairage : voir la notice du casque). L'application n'appaire rien
   elle-même ; elle indique quand le casque est détecté.
3. **Windows App Runtime** (Windows) : présent puisque la fenêtre s'affiche.
4. **Multipoint** : le casque peut rester connecté à deux appareils à la
   fois (deux PC, ou un PC et un téléphone).

L'assistant se rouvre depuis **À propos** > « Assistant de premier
lancement ».

## 3. Les pages

- **Accueil** : batterie, modes de réduction de bruit (ANC, adaptatif,
  transparence, désactivé), curseur ANC ↔ transparence, anti-vent, audio
  spatial et suivi de tête, appareils appairés au casque (Connecter /
  Déconnecter), Multipoint (couper le Multipoint demande une confirmation :
  l'autre appareil est déconnecté).
- **Égaliseur** : mode audio (égaliseur, Speech Clarity, profil
  personnalisé), 8 bandes de −6 à +6 dB, amplification des basses,
  préréglages, export et import de courbes, comparaison A/B.
- **Scènes** : plusieurs réglages d'un coup (« Transport » : ANC maximal et
  anti-vent, par exemple). Éditeur intégré, ou « Enregistrer l'état actuel
  comme scène ».
- **Batterie** : courbe sur 24 h, 7 ou 30 jours, mesurée sur ce PC (export
  CSV, effacement confirmé).
- **Connexion et audio** : état de la liaison et sortie audio du système, en
  lecture seule.
- **Paramètres** : Smart Pause, pause en transparence, réponse automatique,
  appels confortables, retour de voix (sidetone),
  extinction automatique, protection de la batterie, invites, nom du casque,
  commandes tactiles ; thème clair ou sombre ; **langue** ; contenu du
  panneau rapide ; raccourcis clavier ; sauvegarde et restauration des
  réglages.
- **À propos** : modèle, micrologiciel, diagnostic, rapport de bogue, ce
  guide.

Rien n'est présenté comme appliqué avant la réponse du casque : chaque
réglage est relu, et un refus s'affiche dans un bandeau. Un réglage que le
casque n'a pas communiqué apparaît indisponible.

### Préréglages personnels enregistrés avant la 1.3

Dans Égaliseur (Windows ou KDE), les anciens préréglages restent conservés.
Avant de les appliquer, cliquer sur « Associer les anciens préréglages à
cet égaliseur » pour les lier aux fréquences documentées du M5 et aux
limites courantes. Cette action ne modifie pas le casque et conserve la
sauvegarde habituelle du fichier. Les courbes incompatibles restent présentes.
Faire cette association avant de réutiliser une scène qui en dépend.

Pendant un déplacement de curseur, la valeur demandée et la dernière
lecture sont distinguées. Une reconnexion annule les anciens gestes ;
recommencer le réglage après le retour de la connexion.

### Assistant EQ guidé (1.4 ; GNOME depuis la 1.6)

Dans Égaliseur, sélectionner le mode graphique puis **Commencer les
comparaisons**. Choisir Moins, Référence ou Plus pour les graves, médiums
et aigus, et attendre chaque relecture avant de continuer. Chaque groupe
varie au plus de ±1 dB autour de la référence de son étape, sans cumul.
Comparer ensuite courbe initiale et résultat, puis enregistrer sous un
nouveau nom, ou **Annuler et restaurer la courbe initiale**.

Le parcours ne lance aucun son et ne crée aucun profil auditif. Une copie
locale est conservée dans `assistant-eq/` sous le dossier des données.
Une déconnexion interrompt le parcours sans restauration automatique.
Terminer ou restaurer avant de quitter ; un arrêt forcé laisse la dernière
courbe appliquée. [Parcours, récupération et limites](historique/LOT3-ASSISTANT-EQ.md).

## 4. Icône et raccourcis

- **Clic gauche** sur l'icône près de l'horloge : panneau rapide (batterie,
  modes de bruit, curseur, scènes, et boutons des lecteurs du PC : piste
  précédente, lecture ou pause, piste suivante).
- **Clic droit** : menu complet (modes, scènes, égaliseur, lecteurs du PC
  et **minuterie de sommeil**, Quitter). La minuterie (15 min à 2 h) met en
  pause tous les lecteurs du PC à la fin du délai. Vous pouvez l’annuler jusqu’à la prise en charge de la pause. Une pause déjà lancée ne peut plus être annulée. La minuterie ne touche pas au casque. Sous Windows, ce sont les lecteurs que montre le panneau du
  volume ; sous Linux, ceux qui publient MPRIS. Quand plusieurs sont ouverts,
  les boutons commandent celui que Windows met en avant, ou celui qui joue sous
  Linux. En ligne de commande :
  `ctl media lecture|suivant|precedent|pause` et `ctl minuterie 30`.
- **Raccourcis globaux** : Ctrl+Alt+N mode de bruit suivant, Ctrl+Alt+P
  profil personnalisé ou égaliseur, Ctrl+Alt+M ouvrir la fenêtre ; une
  scène peut avoir le sien. Sous KDE, modifiables dans Configuration du
  système > Raccourcis.
- Fermer la fenêtre la cache seulement ; « Quitter » est dans le menu de
  l'icône.

Sous KDE s'y ajoutent le widget Plasma et la recherche KRunner (« anc off »,
« scène Transport ») ; sous Windows, la liste de raccourcis de la barre des
tâches (scènes) ; en mode jeu, l'extension Decky.

## 5. Langue

Paramètres > **Langue** : langue du système, Français ou English, appliquée
au prochain lancement de l'interface. Sans choix, l'interface suit la langue
du système (français si c'est la sienne, anglais sinon). La ligne de
commande `ctl` et le texte du diagnostic restent en français.

## 6. Accessibilité

- Tout se fait au **clavier** : Tab et Maj+Tab passent d'une commande à
  l'autre, Espace ou Entrée l'actionne, les flèches règlent les curseurs et
  les listes.
- Chaque commande porte un **nom lu par les lecteurs d'écran** (Narrateur,
  NVDA sous Windows ; Orca sous Linux) ; les titres de page et de section
  sont annoncés comme titres.
- Les couleurs suivent le thème du système (clair, sombre, contraste élevé
  sous Windows) ; les textes secondaires gardent un contraste d'au moins
  4,5:1.

Une gêne d'accessibilité est un bogue : la signaler (section 8).

## 7. Sauvegarder ses réglages

Paramètres > sauvegarde : exporter les scènes, préréglages, raccourcis,
panneau et apparence dans un fichier JSON, puis l'examiner avant de
l'importer sur un autre PC. L'historique de batterie n'est inclus que sur
demande. La sauvegarde contient le texte des règles des scènes, y compris les noms des réseaux et des programmes saisis, et les lieux. Vérifiez-les avant de partager le fichier. Aucun profil auditif ni identifiant d'appareil n'est exporté.

## 8. Signaler un problème

**À propos** > « Signaler un problème… » :

1. le **diagnostic expurgé** s'affiche (versions, modèle, micrologiciel,
   réglages lus ou non, incidents récents ; ni nom, ni adresse Bluetooth,
   ni numéro de série, ni dossier personnel, ni profil auditif) ;
2. « Ouvrir le formulaire sur GitHub » ouvre le formulaire « Bogue » dans le
   navigateur, déjà rempli avec ce texte ;
3. relire, compléter les étapes, puis envoyer sur GitHub (compte GitHub
   nécessaire). Rien n'est envoyé avant.

Une question plutôt qu'un bogue :
[Discussions](https://github.com/Asfax03L/momentum-5-control/discussions).

## 9. Nouvelles versions

Paramètres > **Avis de nouvelle version** (désactivé par défaut) : au
lancement, l'interface lit la dernière publication sur GitHub et signale
une version plus récente, avec un bouton « Voir la publication ». Sous
Windows, si l'application a été installée, un bouton **Mettre à jour**
télécharge l'installateur, vérifie son empreinte, l'installe puis relance
l'application ; réglages et choix du démarrage avec Windows sont gardés.
Seules votre adresse IP et le nom de l'application parviennent à GitHub ;
rien n'est téléchargé ni installé sans un clic. Le Flatpak se met à jour par
Flatpak. Ce que garantit chaque version :
[politique de versions](VERSIONS.md).

## 10. Où sont mes données

Tout reste sur le PC, dans le dossier des données :

- Windows : `%LOCALAPPDATA%\momentum-ctl-win` ;
- Linux : `~/.local/share/momentum-ctl-win` ;
- Flatpak : `~/.var/app/io.github.asfax03l.openheadset-control/`.

On y trouve `scenes.txt`, `prereglages.txt`, `raccourcis.txt`,
`panneau.txt`, `apparence.txt`, `langue.txt`, `mises-a-jour.txt`,
`notifications.txt`, `batterie.csv`, `journal.csv` et le journal technique
du service.

## 11. Autonomie, journal, notifications, scènes automatiques

- **Autonomie mesurée** (page Batterie) : d'après les mesures de ce PC,
  points de batterie perdus par heure et durée d'une charge complète à ce
  rythme, puis la même chose selon le mode de réduction de bruit. Il faut
  au moins une heure de décharge continue ; ce sont des mesures, jamais
  une « santé » de batterie.
- **Utilisation** (page Batterie) : durée de connexion du casque à ce PC
  sur 24 h, 7 et 30 jours, et part de chaque mode de réduction de bruit
  sur 30 jours. Calculée avec les mesures de batterie et le journal déjà
  gardés : rien d'autre n'est noté (ni application, ni contenu écouté).
- **Journal des événements** (page Batterie) : connexions, pertes, modes de
  réduction de bruit, refus du casque et scènes appliquées, gardés 30 jours
  sur ce PC (`journal.csv`), sans nom d'appareil ni adresse. Exportable,
  effaçable, jamais envoyé.
- **Notifications au choix** (Paramètres) : batterie faible, connexion
  perdue et retrouvée, et **casque allumé sans son** (aucune
  lecture signalée depuis 30 minutes, désactivé par défaut).
- **Scènes automatiques** (éditeur de la page Scènes, liste
  « Automatique ») : à la connexion du casque, chaque jour à une heure
  donnée, au lancement d'un programme (`steam.exe`, `firefox`) ou quand
  le PC se connecte à un réseau (nom du Wi-Fi ou du profil réseau). Hors
  connexion du casque, il doit déjà être connecté au moment du
  déclenchement. Le service relève les programmes et les réseaux toutes
  les 20 secondes. Entre deux relevés, il ne garde en mémoire que les noms des règles et leurs correspondances. Il ne les écrit pas dans le journal. Un programme déjà
  ouvert ou un réseau déjà connecté au démarrage du service ne déclenche
  rien. Dans le Flatpak, seuls les programmes du bac à sable sont
  visibles : le déclenchement par programme n'y fonctionne pas. Une seule
  scène par déclenchement ; seules les commandes validées sont envoyées, et
  chaque application est notée au journal. Dans `scenes.txt` :
  `auto = connexion`, `auto = 08:30`, `auto = application:steam.exe` ou
  `auto = reseau:Nom du Wi-Fi`.
  Sous Windows, une scène peut aussi se lancer **en arrivant à un lieu** : un
  point et un rayon (50 m à 50 km), remplis par « Ma position actuelle » ou
  écrits `auto = lieu:48.8584,2.2945,200`. Il faut autoriser la localisation
  pour les applications de bureau dans Windows. La position est lue une fois
  par minute, seulement si une scène en a besoin ; le lieu reste dans
  `scenes.txt`, et rien n'est envoyé par l'application. Déjà sur place au
  démarrage, rien ne se déclenche.
- **Export pour Equalizer APO** (page Égaliseur) : la courbe du casque au
  format GraphicEQ d'Equalizer APO (Windows), dans Documents, pour la
  reproduire côté PC. Correspondance approchée : la forme des filtres du
  casque n'est pas documentée ; l'amplification des basses n'est pas
  reproduite.
- **Import AutoEq** (page Égaliseur, « Importer une courbe ») : un profil
  AutoEq ou Equalizer APO (`GraphicEQ:` ou filtres `Filter N: ON PK …`)
  est ramené aux huit bandes du casque. Approximation : le profil est lu à
  la fréquence de chaque bande ; le préampli est ignoré ; une courbe qui
  dépasse +6 dB est abaissée en entier, ce qui reste sous −6 dB est
  borné. Pour corriger le casque, choisir le profil AutoEq du MOMENTUM 5
  lui-même.
