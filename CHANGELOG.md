# Journal des versions

Projet non officiel, sans lien avec Sennheiser ni Sonova. « Validé sur le
M5 » signifie : écriture capturée dans Smart Control Plus, puis rejouée
depuis le PC et relue sur un MOMENTUM 5 Wireless (M5AEBT), micrologiciel
6.21.5, Windows 11. La CI (fmt, clippy, tests) ne se connecte à aucun casque.

Chaque version publiée commence par deux sous-sections, reprises en tête
des notes de la publication GitHub (`scripts/notes-publication.py`, qui
refuse de publier sans elles) :
- « En bref » : ce qui change et pour qui, en langage simple ;
- « À faire après la mise à jour » : les actions concrètes par système,
  ou « Rien de particulier » avec la raison.

## v1.10.1 — 27/12/2026

### En bref

- **Linux, correction de sécurité, mise à jour conseillée** : un autre programme lancé par le même utilisateur pouvait couper le service du reste du bureau (réglages sans réponse jusqu'à son redémarrage). Aucune donnée n'était exposée. Cela concerne le Flatpak, le `.deb`, le `.rpm` et l'archive ; Windows n'est pas touché.
- **Windows, le son du casque revient sans le rallumer** : « Reconnecter le casque » rétablit vraiment le son, en 25 secondes environ. Avant, ce bouton ouvrait seulement les paramètres de Windows, où « Connecter » peut disparaître après « Déconnecter ». La page « Connexion et audio » propose aussi « Reconnecter le son » quand le casque est piloté mais muet.
- **Windows, démarrage avec Windows** : si vous l'avez coupé depuis l'application, une mise à jour ne le réactive plus. Décocher la case dans l'installateur le retire vraiment.

### À faire après la mise à jour

- **Linux** : mettre à jour, puis vérifier que le nouveau service tourne avec `ctl --service-requis etat`.
  - Flatpak : arrêter le service avant d'installer (`flatpak kill io.github.asfax03l.openheadset-control`).
  - `.deb`, `.rpm` ou archive : suivre la marche ci-dessous, puis fermer et rouvrir la session, ou lancer `systemctl --user restart momentum-daemon`.
- **Windows** : ouvrir l'installateur 1.10.1, ou décompresser l'archive et lancer `installer.ps1`, selon la méthode déjà utilisée. Rien d'autre à faire : la case du démarrage suit maintenant votre choix. Depuis la 1.10.0, le bouton « Mettre à jour » de l'application fait tout cela, si « Avis de nouvelle version » est activé dans les Paramètres.
- **Windows, version portable** : quitter l'application, remplacer les fichiers, garder `portable.txt` et le dossier `Donnees`.
- **Decky et widget Plasma** : aucun changement, mise à jour facultative.
- **Depuis la 1.9.1 ou avant** : lire aussi les consignes de la [v1.10.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.10.0).

### Détails et qualification

- **Sécurité** : `zbus` passe de la 6.7.0 à la 6.9.0 ([RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724)). Un message à l'en-tête inconnu lui faisait cesser d'écouter le bus de session. Le bus système (BlueZ) passe par une autre bibliothèque, non concernée. Version prise sans attendre les 7 jours habituels, car elle corrige la faille ; elle est publiée par le dépôt officiel.
- **Essayé sur le casque** (MOMENTUM 5 M5AEBT, micrologiciel 6.21.5, Windows 11, pilote audio Intel, 27/12/2026, un second PC relié en Multipoint) : les 14 réglages de la suite d'essais, le panneau rapide, et le retour du son en 23 secondes après « Déconnecter » de Windows, 25 secondes depuis une liaison entièrement coupée, 22 secondes par le nouveau bouton. Les réglages du casque restent accessibles pendant ce temps.
- **Cause du son perdu** : avec ce pilote, « Déconnecter » coupe le son, garde la liaison Bluetooth, et Windows ne propose plus « Connecter », avec ou sans l'application.
- **Installateur** : la CI coupe le démarrage puis met à jour, coche et décoche la case, et refait l'essai avec `installer.ps1`.
- **Pas essayé** : un PC avec un pilote audio Bluetooth autre qu'Intel. S'il ne connaît pas la demande, les paramètres de Windows s'ouvrent comme avant. Le service Linux n'a pas été essayé sur un casque avec cette version ; la CI l'essaie sur le bus de session, Ubuntu 24.04 compris.
- Aucune commande du casque ajoutée ni modifiée.

### English highlights

- **Linux, security fix, update recommended:** another program run by the same user could cut the service off from the desktop (settings stop answering until it restarts). No data was exposed. This affects the Flatpak, `.deb`, `.rpm` and archive; Windows is not affected.
- **Windows, headphone sound comes back without power cycling:** “Reconnect the headphones” really restores the sound, in about 25 seconds. Before, the button only opened Windows Settings, where “Connect” can disappear after “Disconnect”. The “Connection and audio” page also offers “Reconnect the sound” when the headphones are controlled but silent.
- **Windows, starting with Windows:** if you turned it off from the app, an update no longer turns it back on. Unticking the box in the installer really removes it.

### After updating

- **Linux:** update, then check that the new service is running with `ctl --service-requis etat`.
  - Flatpak: stop the service before installing (`flatpak kill io.github.asfax03l.openheadset-control`).
  - `.deb`, `.rpm` or archive: follow the steps below, then log out and back in, or run `systemctl --user restart momentum-daemon`.
- **Windows:** open the 1.10.1 installer, or extract the archive and run `installer.ps1`, whichever you already use. Nothing else to do: the startup box now follows your choice. From 1.10.0, the app's “Update now” button does all of this, if “New version notice” is on in Settings.
- **Windows, portable version:** quit the app, replace the files, keep `portable.txt` and the `Donnees` folder.
- **Decky and Plasma widget:** no change, optional update.
- **From 1.9.1 or earlier:** also read the instructions of [v1.10.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.10.0).

### Details and qualification

- **Security:** `zbus` goes from 6.7.0 to 6.9.0 ([RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724)). A message with an unknown header made it stop listening to the session bus. The system bus (BlueZ) uses another library, not affected. This version was taken without the usual 7-day wait because it fixes the flaw; it is published by the official repository.
- **Tested on the headphones** (MOMENTUM 5 M5AEBT, firmware 6.21.5, Windows 11, Intel audio driver, 27 December 2026, a second PC connected through Multipoint): the 14 settings of the test suite, the quick panel, and sound recovery in 23 seconds after Windows' “Disconnect”, 25 seconds from a fully closed link, 22 seconds with the new button. Headphone settings stay available meanwhile.
- **Cause of the lost sound:** with this driver, “Disconnect” cuts the sound, keeps the Bluetooth link, and Windows no longer offers “Connect”, with or without this app.
- **Installer:** CI turns startup off then updates, ticks and unticks the box, and repeats the test with `installer.ps1`.
- **Not tested:** a PC with a Bluetooth audio driver other than Intel. If it does not know the request, Windows Settings open as before. The Linux service was not tested on headphones with this version; CI tests it on the session bus, including Ubuntu 24.04.
- No headphone command added or changed.

For packages, installation steps and verification in English, see the [download center](https://asfax03l.github.io/momentum-5-control/en/download.html), the [installation guide](https://github.com/Asfax03L/momentum-5-control/blob/v1.10.1/docs/INSTALLATION.en.md) and the [verification guide](https://github.com/Asfax03L/momentum-5-control/blob/v1.10.1/docs/VERIFIER.en.md).

## v1.10.0 — 26/12/2026

### En bref

- **L'application s'affiche maintenant sous le nom « Momentum 5 Control »** partout : fenêtres, icône, notifications, menus, widget Plasma, extension Decky, installateur. Les noms des fichiers à télécharger ne changent pas.
- **Windows, mise à jour en un clic** : quand une nouvelle version est annoncée, le bouton « Mettre à jour » la télécharge, vérifie son empreinte, l'installe et relance l'application. Réglages et démarrage avec Windows sont gardés. Il servira à partir de la version suivante.
- **Windows, version portable** : une archive à décompresser et lancer, sans rien installer. Les composants de Microsoft sont dedans, les réglages restent dans son dossier.
- **Windows, écouter seulement en USB** : pour qui écoute par le câble, un interrupteur empêche Windows d'utiliser aussi le casque en audio Bluetooth. Les réglages continuent de passer en Bluetooth.
- **Windows, scènes par lieu** : une scène peut se lancer toute seule en arrivant à la maison ou au bureau. La position est lue par Windows et reste sur le PC.
- **Windows, clé USB BTD 700** : si elle est branchée, son état est affiché (liaison, codec, format, mode, micrologiciel), en lecture seule.
- **Flatpak sous Ubuntu 24.04, Debian 12 et leurs dérivées** : le service garde enfin sa connexion. Un composant ancien du système la lui faisait perdre après chaque réponse. Le Flatpak passe aussi à l'environnement KDE 6.12.
- **Interface Windows** : bibliothèques mises à jour, même apparence. Il faut Windows App Runtime 2.6.4 ou plus récent.

### À faire après la mise à jour

- **Windows, installateur ou archive** :
  1. Ouvrir l'installateur 1.10.0, ou décompresser l'archive et lancer `installer.ps1`, selon la méthode déjà utilisée.
  2. S'il annonce que Windows App Runtime manque ou est trop ancien, l'installer depuis [la page de Microsoft](https://aka.ms/windowsappsdk/2.7/latest/windowsappruntimeinstall-x64.exe), puis relancer. La version en place n'est pas touchée tant qu'il manque.
  3. Si vous aviez coupé le lancement au démarrage de Windows depuis l'application, décocher la case dans l'installateur, sinon il est réactivé.
  4. Dans le menu Démarrer, chercher « Momentum 5 Control ». L'ancien raccourci est retiré ; s'il était épinglé, épingler le nouveau.
- **Windows, version portable** : quitter d'abord la version installée, une seule peut tenir le casque. Garder `portable.txt` et le dossier `Donnees` lors des mises à jour.
- **Flatpak** : arrêter le service avant d'installer (`flatpak kill io.github.asfax03l.openheadset-control`). L'environnement KDE 6.12 est téléchargé la première fois ; l'ancien se retire ensuite avec `flatpak uninstall --unused`.
- **Widget Plasma** : le mettre à jour aussi, pour qu'il affiche le nouveau nom.
- **KDE** : dans les raccourcis du système, la rubrique s'appelle maintenant « Momentum 5 Control ». Les touches choisies sont gardées.
- **Decky** : installer la nouvelle archive par-dessus l'ancienne. Si les deux noms apparaissent, redémarrer Steam.
- **Depuis la 1.8.0 ou avant** : lire aussi les consignes de la [v1.9.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.9.0).

Où trouver les nouveautés, sous Windows :

- **Mise à jour en un clic** : Paramètres, activer « Avis de nouvelle version » (désactivé par défaut).
- **Écouter seulement en USB** et **clé BTD 700** : page « Connexion et audio ». La bascule prend une dizaine de secondes et coupe le son ; sans le câble, il n'y a plus ni son ni micro.
- **Scènes par lieu** : éditeur de scènes, « Automatique », « en arrivant à un lieu », puis « Ma position actuelle ». Autoriser la localisation des applications de bureau dans les paramètres de confidentialité de Windows. Une version plus ancienne de l'application ignore ces scènes et refuse de sauvegarder les réglages tant qu'elles existent.

### Détails et qualification

- **Essayé sur le casque** (MOMENTUM 5 M5AEBT, micrologiciel 6.21.5, Windows 11, 26/12/2026) : les 14 réglages de la suite d'essais, chacun écrit, relu, remis et relu ; le panneau rapide et son anti-vent ; la bascule « Écouter seulement en USB » dans les deux sens, réglages toujours connectés et modifiables.
- **Essayé sur une vraie clé BTD 700** (micrologiciel 3.11.0) : les six informations, sans aucune écriture.
- **Essayé sous Ubuntu 24.04** (Flatpak 1.14.6, `xdg-dbus-proxy` 0.1.5) : trois démarrages du service, puis 24 demandes simultanées sur la même connexion. Avec la 1.9.1, le service disparaissait du bus après chaque réponse.
- **Mise à jour en un clic** : l'installateur est lancé par la CI avec les mêmes options, application ouverte, et l'application est relancée. Le téléchargement et le contrôle de l'empreinte sont essayés sur l'installateur publié de la 1.9.1. L'enchaînement complet ne pourra être essayé qu'avec la version suivante.
- **Version portable** : essayée sur une machine sans Windows App Runtime ; le composant et les données viennent bien de son dossier.
- **Position de Windows** : lue sur un PC, à 212 m près par le Wi-Fi.
- **Pas essayé** : une arrivée réelle à un lieu, le son par le câble pendant l'écoute en USB, le nouveau nom dans Decky et dans les raccourcis de KDE sur un vrai bureau, l'interface KDE sous Ubuntu 24.04, l'écoute avec Narrateur ou Orca.
- Aucune commande du casque ajoutée ni modifiée. Les noms internes gardent « openheadset » (identifiant Flatpak, dossiers, fichiers publiés), pour ne rien dédoubler lors d'une mise à jour.
- L'installateur n'est pas signé. L'empreinte contrôlée par la mise à jour en un clic vient de GitHub : elle ne protège pas d'un compte GitHub compromis. Détails : [sécurité](https://github.com/Asfax03L/momentum-5-control/blob/v1.10.0/docs/SECURITE.md).

### English highlights

- **The app is now called “Momentum 5 Control” everywhere**: windows, icon, notifications, menus, Plasma widget, Decky plugin, installer. Download file names do not change.
- **Windows, one-click update:** when a new version is announced, “Update now” downloads it, checks its hash, installs it and restarts the app. Your settings and the start with Windows choice are kept. It will be useful from the next version on.
- **Windows, portable version:** an archive to extract and run, with nothing to install. The Microsoft components are included and settings stay in its folder.
- **Windows, listen over USB only:** if you listen through the cable, a switch stops Windows from also using the headphones for Bluetooth audio. Settings still go over Bluetooth.
- **Windows, scenes by place:** a scene can start by itself when you arrive home or at the office. Windows reads the location and it stays on the PC.
- **Windows, BTD 700 USB key:** when plugged in, its state is shown (link, codec, format, mode, firmware), read only.
- **Flatpak on Ubuntu 24.04, Debian 12 and derivatives:** the service finally keeps its connection. An old system component made it lose the connection after each answer. The Flatpak also moves to the KDE 6.12 environment.
- **Windows interface:** updated libraries, same look. Windows App Runtime 2.6.4 or later is required.

### After updating

- **Windows, installer or archive:**
  1. Open the 1.10.0 installer, or extract the archive and run `installer.ps1`, whichever you already use.
  2. If it reports that Windows App Runtime is missing or too old, install it from [Microsoft's page](https://aka.ms/windowsappsdk/2.7/latest/windowsappruntimeinstall-x64.exe), then run it again. The version in place is left alone until then.
  3. If you had turned off starting with Windows from the app, untick the box in the installer, otherwise it is turned back on.
  4. In the Start menu, look for “Momentum 5 Control”. The old shortcut is removed; if you had pinned it, pin the new one.
- **Windows, portable version:** quit the installed version first, only one can hold the headphones. Keep `portable.txt` and the `Donnees` folder when updating.
- **Flatpak:** stop the service before installing (`flatpak kill io.github.asfax03l.openheadset-control`). The KDE 6.12 environment is downloaded the first time; remove the old one afterwards with `flatpak uninstall --unused`.
- **Plasma widget:** update it too, so that it shows the new name.
- **KDE:** in the system shortcuts, the section is now called “Momentum 5 Control”. Your keys are kept.
- **Decky:** install the new archive over the old one. If both names appear, restart Steam.
- **From 1.8.0 or earlier:** also read the instructions of [v1.9.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.9.0).

Where to find the new features on Windows:

- **One-click update:** Settings, turn on “New version notice” (off by default).
- **Listen over USB only** and **BTD 700 key:** “Connection and audio” page. Switching takes about ten seconds and interrupts the sound; without the cable there is no sound and no microphone.
- **Scenes by place:** scene editor, “Automatic”, “when arriving at a place”, then “My current location”. Allow location for desktop apps in the Windows privacy settings. An older version of the app ignores these scenes and refuses to back up the settings while they exist.

### Details and qualification

- **Tested on the headphones** (MOMENTUM 5 M5AEBT, firmware 6.21.5, Windows 11, 26 December 2026): the 14 settings of the test suite, each written, read back, restored and read again; the quick panel and its anti-wind tile; switching “Listen over USB only” both ways, with settings still connected and changeable.
- **Tested on a real BTD 700 key** (firmware 3.11.0): all six values, without any write.
- **Tested on Ubuntu 24.04** (Flatpak 1.14.6, `xdg-dbus-proxy` 0.1.5): three service starts, then 24 simultaneous requests on the same connection. With 1.9.1 the service vanished from the bus after each answer.
- **One-click update:** CI runs the installer with the same options while the app is open, and the app is restarted. Download and hash check were tested on the published 1.9.1 installer. The full sequence can only be tested with the next version.
- **Portable version:** tested on a machine without Windows App Runtime; the component and the data do come from its folder.
- **Windows location:** read on one PC, accurate to 212 m over Wi-Fi.
- **Not tested:** a real arrival at a place, sound through the cable while listening over USB only, the new name in Decky and in the KDE shortcuts on a real desktop, the KDE interface on Ubuntu 24.04, listening with Narrator or Orca.
- No headphone command added or changed. Internal names keep “openheadset” (Flatpak identifier, folders, published files) so that updating does not create duplicates.
- The installer is not signed. The hash checked by the one-click update comes from GitHub: it does not protect against a compromised GitHub account. Details: [security](https://github.com/Asfax03L/momentum-5-control/blob/v1.10.0/docs/SECURITE.en.md).

For packages, installation steps and verification in English, see the [download center](https://asfax03l.github.io/momentum-5-control/en/download.html), the [installation guide](https://github.com/Asfax03L/momentum-5-control/blob/v1.10.0/docs/INSTALLATION.en.md) and the [verification guide](https://github.com/Asfax03L/momentum-5-control/blob/v1.10.0/docs/VERIFIER.en.md).

## v1.9.1 — 26/12/2026

### En bref

- **Windows, panneau rapide redessiné** (clic sur l'icône près de l'horloge), dans l'esprit des paramètres rapides de Windows 11 : plus de barre de titre, coins arrondis, hauteur ajustée au contenu. Les modes de bruit forment un sélecteur, l'anti-vent et le profil personnalisé deux tuiles qui se colorent quand ils sont actifs, les scènes des boutons de même largeur. Les boutons de lecture utilisent les icônes de Windows.
- **Échap** ferme le panneau. L'icône en haut à droite ouvre l'application.
- **Interface en anglais** : « Anti-vent » y est maintenant traduit dans le panneau.
- **Linux et Decky** : aucun changement par rapport à la 1.9.0.

### À faire après la mise à jour

- **Windows** : ouvrir l'installateur 1.9.1, ou décompresser l'archive et lancer `installer.ps1`, selon la méthode déjà utilisée. Rien à régler : le contenu choisi pour le panneau est conservé. Il se change toujours dans Paramètres, « Panneau rapide ». Si vous aviez coupé le lancement au démarrage de Windows depuis l'application, décocher la case dans l'installateur, sinon il est réactivé.
- **Linux et Decky** : mise à jour facultative. Pour la faire quand même, suivre la marche ci-dessous : avec le Flatpak, arrêter le service avant d'installer.
- **Depuis la 1.8.0 ou avant** : lire aussi les consignes de la [v1.9.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.9.0).

### Détails et qualification

- **Essayé sur le casque** (MOMENTUM 5 M5AEBT, micrologiciel 6.21.5, Windows 11, 26/12/2026) : ouverture par le message que Windows envoie lors d'un clic sur l'icône, fermeture par un second clic et par Échap, anti-vent basculé dans les deux sens et relu sur le casque.
- **Essayé en démonstration** : modes de bruit, thèmes sombre et clair, français et anglais, quatre scènes, contenu minimal, chaque commande atteignable au clavier avec un nom pour les lecteurs d'écran.
- **Pas essayé** : l'écoute avec Narrateur, et une taille de texte agrandie dans Windows.
- Aucune commande du casque ajoutée ni modifiée. Mêmes bibliothèques que la 1.9.0, dont les essais restent valables.

### English highlights

- **Windows, redesigned quick panel** (click the icon near the clock), in the spirit of the Windows 11 quick settings: no title bar, rounded corners, height fitted to the content. Noise modes are a selector, anti-wind and the custom profile are two tiles that light up when active, and scenes are buttons of equal width. Playback buttons use the Windows icons.
- **Escape** closes the panel. The icon at the top right opens the app.
- **English interface:** “Anti-wind” is now translated in the panel.
- **Linux and Decky:** no change from 1.9.0.

### After updating

- **Windows:** open the 1.9.1 installer, or extract the archive and run `installer.ps1`, whichever you already use. Nothing to set up: the content you chose for the panel is kept. You can still change it in Settings, “Quick panel”. If you had turned off starting with Windows from the app, untick the box in the installer, otherwise it is turned back on.
- **Linux and Decky:** this update is optional. With the Flatpak, stop the service with `flatpak kill io.github.asfax03l.openheadset-control` before installing.
- **From 1.8.0 or earlier:** also read the instructions of [v1.9.0](https://github.com/Asfax03L/momentum-5-control/releases/tag/v1.9.0).

### Details and qualification

- **Tested on the headphones** (MOMENTUM 5 M5AEBT, firmware 6.21.5, Windows 11, 26 December 2026): opened by the message Windows sends when the icon is clicked, closed by a second click and by Escape, anti-wind switched both ways and read back from the headphones.
- **Tested in demo mode:** noise modes, dark and light themes, French and English, four scenes, minimal content, every control reachable by keyboard with a name for screen readers.
- **Not tested:** listening with Narrator, and enlarged text size in Windows.
- No headphone command added or changed. Same libraries as 1.9.0, whose tests remain valid.

For packages, installation steps and verification in English, see the [download center](https://asfax03l.github.io/momentum-5-control/en/download.html), the [installation guide](https://github.com/Asfax03L/momentum-5-control/blob/v1.9.1/docs/INSTALLATION.en.md) and the [verification guide](https://github.com/Asfax03L/momentum-5-control/blob/v1.9.1/docs/VERIFIER.en.md).

## v1.9.0 — 26/12/2026

### En bref

- **Nouveau réglage du casque, la pause en transparence** : la lecture se met en pause quand la transparence s'active, comme avec l'interrupteur « Pause automatique » de Smart Control Plus. Disponible sous Windows, KDE et GNOME, et avec `ctl pause-transparence on|off`. C'est la seule nouvelle commande envoyée au casque.
- **Lecteurs du PC** : le panneau rapide a trois nouveaux boutons, piste précédente, lecture ou pause, piste suivante. Une **minuterie de sommeil** (de 15 minutes à 2 heures) met la lecture en pause à la fin du délai.
- **Import AutoEq ou Equalizer APO** : un profil de correction téléchargé est ramené aux huit bandes du casque.
- **Scènes automatiques** : une scène peut aussi se lancer quand un programme démarre ou quand le PC rejoint un réseau.
- **Utilisation du casque** (page Batterie) : heures de connexion à ce PC et part de chaque mode de bruit, calculées avec les données déjà gardées sur le PC.
- **Plus rapide** : le curseur ANC, le mode de bruit et l'anti-vent se confirment environ trois fois plus vite (0,25 s au lieu de 0,8 s pour le curseur, mesuré sous Windows). Sous Windows, quand l'application doit lancer le service, les réglages sont utilisables en 1,7 s au lieu de 3,2 s.
- **Plus fiable** : une scène n'est annoncée « appliquée » qu'après relecture du casque. Une scène créée avec « Enregistrer l'état actuel comme scène » en mode Égaliseur s'applique maintenant : la 1.8.0 la refusait. Sous Windows, le panneau rapide ne surcharge plus le service quand on l'ouvre souvent. Sous KDE et GNOME, un arrêt du service se voit tout de suite.
- **Interface en anglais** (Windows, KDE, GNOME) : les messages et les refus ne restent plus en français, et le bouton « Connect » d'un appareil appairé fonctionne sous KDE et GNOME.
- **GNOME** : une confirmation est demandée avant de couper le Multipoint ou de déconnecter un appareil, et chaque curseur a un nom pour les lecteurs d'écran.
- **Fedora** : le `.rpm` s'installe de nouveau sur une Fedora à jour. Jusqu'à la 1.8.0, il exigeait Qt 6.10 exactement : il était refusé par Fedora 45, et par Fedora 44 après ses mises à jour de Qt.
- **Dépendances et outils mis à jour** : bibliothèques Rust, compilateur, outils de construction et extension Decky. Les contrôles RustSec et npm ne signalent plus aucune faille connue.

### À faire après la mise à jour

Les réglages, scènes, préréglages et historiques sont conservés. Le service et l'interface doivent être de la même version : les relancer tous les deux.

1. **Windows** : ouvrir l'installateur 1.9.0, ou décompresser l'archive et lancer `installer.ps1`, selon la méthode déjà utilisée. La version en place est arrêtée puis remplacée. Si l'interface de la 1.8.0 s'ouvrait, aucun composant Microsoft n'est à ajouter. S'il en manque un, l'installation s'arrête sans rien changer et l'indique : Windows App Runtime 2 x64 (2.4.0.0 ou plus récent) ou redistribuable Visual C++ v14 x64. Si vous aviez coupé le lancement au démarrage de Windows depuis l'application, la mise à jour le réactive : décocher la case dans l'installateur, ou le couper à nouveau dans Paramètres.
2. **Flatpak (Bazzite, SteamOS…)** : quitter l'application (menu de l'icône > Quitter), arrêter le service avec `flatpak kill io.github.asfax03l.openheadset-control`, installer le nouveau fichier, puis rouvrir l'application. Sans cet arrêt, la nouvelle interface continue de parler à l'ancien service. Deux autorisations s'ajoutent : les lecteurs multimédias (`org.mpris.MediaPlayer2.*`), pour les boutons de lecture et la minuterie, et NetworkManager, pour connaître le nom du réseau (scènes liées à un réseau).
3. **`.deb`, `.rpm` et archive Linux** : installer par la méthode déjà utilisée, puis relancer le service avec `systemctl --user daemon-reload` et `systemctl --user try-restart momentum-daemon.service` (le script de l'archive s'en charge). Quitter ensuite l'interface et la rouvrir : menu de l'icône > Quitter sous KDE, Ctrl+Q sous GNOME. Fermer la fenêtre ne suffit pas, l'ancienne version reste en mémoire. Si le widget Plasma est affiché, rouvrir la session.
4. **Widget Plasma installé à part** (avec le Flatpak, par exemple) : le mettre à jour avec le fichier `.plasmoid`, puis rouvrir la session. Sans cela, son bouton « Ouvrir » cherche encore l'ancien nom du Flatpak.
5. **Extension Decky** : la réinstaller avec le nouveau ZIP. L'extension 1.8.0 reste compatible en attendant.
6. **Scènes enregistrées avec la 1.8.0 par « Enregistrer l'état actuel comme scène » en mode Égaliseur** : elles restent refusées tant que leur courbe n'est pas associée au casque. Cliquer une fois sur « Associer les anciens préréglages à cet égaliseur », page Égaliseur (sous GNOME : page Mon son, « Associer »).
7. **Scripts qui appellent `ctl`** :
   - sans `--json`, `ctl connexions` et `ctl nom` rendent maintenant le code `1` et la raison quand le casque est absent (avant : `0`, avec une liste vide ou « nom non lu ») ;
   - avec `--json`, la réponse à `mode`, `niveau`, `anti-vent`, `nom` et `volume-invites` ne contient que les valeurs qui viennent d'être relues, les autres valent `null`. Pour la batterie, appeler `ctl --json etat` ;
   - `ctl scene` rend `2` si la relecture ne montre pas les réglages demandés, et `3` si elle n'a pas pu se faire (avant : `0` dès que le casque les avait acceptés) ;
   - `--device` est maintenant vérifié aussi quand le service tourne (avant : ignoré). Un nom vide, commun à plusieurs casques ou différent de celui du casque connecté est refusé. `reconnecter` et `codec` n'acceptent pas cette option.
8. **Retour éventuel à la 1.8.0** : avant, remettre « Automatique » sur « jamais » pour les scènes liées à un programme ou à un réseau. Sinon, la 1.8.0 ne les montre plus et refuse d'enregistrer une scène ou de sauvegarder les réglages. Rien n'est effacé.

Pour vérifier que le nouveau service tourne, casque connecté : `ctl etat` affiche « Pause en transparence : activée » ou « désactivée ». « non lu » veut dire que l'ancien service est encore en mémoire.

Facultatif, où trouver les nouveautés :

- **Pause en transparence** : page Paramètres.
- **Boutons de lecture** : affichés d'office dans le panneau rapide. Pour les masquer, désactiver « Lecteurs du PC (lecture, pistes) », page Paramètres sous Windows, page Scènes sous KDE et GNOME. Quand plusieurs lecteurs sont ouverts, les boutons commandent celui que Windows met en avant, ou celui qui joue sous Linux ; la minuterie les met tous en pause.
- **Minuterie de sommeil** : clic droit sur l'icône, « Lecteurs du PC », « Minuterie de sommeil » (Windows et KDE). Elle s'annule si l'on quitte l'application. Sous GNOME : `ctl minuterie 30`, dans un terminal laissé ouvert.
- **Import AutoEq** : page Égaliseur, « Importer une courbe… » (sous GNOME : page Mon son, « Courbe (fichier) »). Prendre le profil du MOMENTUM 5, pas celui d'un autre casque.
- **Scènes automatiques** : éditeur de scènes, liste « Automatique ». Le casque doit déjà être connecté. Écrire le nom du réseau exactement comme le système l'affiche, majuscules comprises ; pour un programme, les majuscules et « .exe » ne comptent pas. Un programme déjà ouvert ou un réseau déjà rejoint au démarrage du service ne déclenche rien.

### Détails et qualification

**Essayé sur le casque** (MOMENTUM 5 M5AEBT, micrologiciel 6.21.5, Windows 11, le 26/12/2026 avec les binaires définitifs, sauf mention contraire) :

- `ctl essais` : 14 réglages sur 14 écrits, relus, puis remis à leur valeur d'origine et relus, dont la pause en transparence.
- L'interface Windows a lancé son service, lu les réglages, puis basculé la pause en transparence dans les deux sens : l'écran et le casque ont donné la même valeur à chaque fois.
- Une scène liée à un programme s'est appliquée 17 secondes après le lancement de ce programme (le service regarde toutes les 20 secondes). Le nom du programme n'a été écrit ni dans le journal ni dans l'historique.
- Le 24/12/2026, avant la mise à jour des dépendances, `ctl media` et `ctl minuterie` ont commandé un vrai lecteur Windows : pause, reprise, puis pause au bout d'une minute. Le bouton du panneau rapide l'a aussi mis en pause.
- Curseur ANC, de la demande à la confirmation, mesuré le 23/12/2026 avec le code repris dans la 1.9.0 : médiane de 807 ms avec l'ancienne relecture complète, 251 et 274 ms avec la nouvelle (dix essais par série).
- Réglages utilisables après l'ouverture de l'application, service arrêté : 3,3 et 3,1 s avec la 1.8.0, 1,8 et 1,6 s avec la 1.9.0 (le 24/12/2026, deux essais par version, même PC).

**Vérifié automatiquement, sans casque** : tests sous Windows et Linux ; interfaces Windows, KDE et GNOME ouvertes en démonstration, en français et en anglais ; mise à jour depuis la 1.8.0 par l'installateur Windows, le `.deb` (Debian 13, Ubuntu 26.04), le `.rpm` (Fedora 44), le Flatpak et l'archive Linux, données conservées ; première installation du `.rpm` sur Fedora 44 et 45, et du paquet Arch Linux. Fedora 43 n'est plus maintenue et n'est plus essayée.

**Pas encore essayé** : la 1.9.0 avec le casque sous KDE, sous GNOME et en mode jeu avec Decky ; les lecteurs multimédias et une scène liée à un programme sous Linux, dans une vraie session ; une scène déclenchée par un changement de réseau ; l'écoute avec Narrateur ou Orca.

**Limites connues** :

- Dans le Flatpak, une scène ne peut pas se lancer avec un programme : le bac à sable ne voit pas ceux du PC.
- Sur Ubuntu 24.04 et ses dérivées, le Flatpak peut ne pas joindre son service, à cause d'un composant ancien du système (`xdg-dbus-proxy` 0.1.5). C'était déjà possible avec la 1.8.0 ; ce cas n'a pas été essayé.
- Sous Linux, le nom du réseau vient de NetworkManager. Sans lui, une scène liée à un réseau ne se lance pas.
- L'import AutoEq est une approximation : le profil est lu à la fréquence de chaque bande, le préampli est ignoré et une courbe trop haute est abaissée en entier.
- Les heures d'utilisation d'avant la mise à jour peuvent être trop basses : la 1.8.0 notait moins de mesures.
- Sous Windows, « Déconnecter » puis « Connecter » dans les paramètres Bluetooth avait échoué avec la 1.8.0 et n'a pas été réessayé. Éteindre puis rallumer le casque avait rétabli la liaison.
- `ctl`, le diagnostic et les refus que montre l'extension Decky restent en français.

**À savoir aussi** :

- Une sauvegarde des réglages contient le texte des scènes, donc les noms de programmes et de réseaux saisis. Les vérifier avant de partager ce fichier.
- Pour les scènes liées à un programme, le service lit la liste des programmes ouverts, seulement si une scène le demande, et n'écrit aucun de ces noms ([détails](https://github.com/Asfax03L/momentum-5-control/blob/v1.9.0/docs/SECURITE.md)).
- Corrigé sous Windows : un second clic sur l'icône ferme le panneau rapide, une scène lancée depuis la liste de raccourcis de la barre des tâches attend que le casque soit lu, et un mode choisi juste après le curseur ANC n'est plus annulé.
- Un autre appareil Bluetooth qui ne répond pas ne provoque plus d'avis « déconnecté » puis « reconnecté » en boucle.
- Quand le service ne répond pas, l'écran le dit et indique quoi faire. Un service arrêté volontairement reste arrêté tant que l'application n'est pas quittée puis rouverte. Dans le Flatpak, la fenêtre ouverte le relance une fois.
- Les commentaires de `prereglages.txt` sont conservés à l'enregistrement, à la fin du fichier ; une ligne non reconnue y est gardée en commentaire.
- Le projet s'appelle maintenant **Momentum 5 Control**. Les menus, les fichiers publiés et les identifiants gardent « OpenHeadset Control » pour ne pas casser les installations existantes.
- Le changement de compilateur (Rust 1.99.0 vers 1.100.1) écarte un défaut connu : sous Linux, une valeur oui ou non transmise à l'interface KDE pouvait être mal lue. Aucun cas n'a été observé ici.
- Pas encore mis à jour, volontairement : les bibliothèques de l'interface Windows (`windows`, `windows-reactor`, `tray-icon`), car leur nouvelle version demande de réécrire une partie de l'interface, et les versions publiées depuis moins d'une semaine.

### English highlights

- **New headphone setting, pause in transparency:** playback pauses when transparency turns on, like the “Automatic pause” switch in Smart Control Plus. Available on Windows, KDE and GNOME, and with `ctl pause-transparence on|off`. This is the only new command sent to the headphones.
- **PC media players:** the quick panel has three new buttons, previous track, play or pause, next track. A **sleep timer** (15 minutes to 2 hours) pauses playback when the time is up.
- **AutoEq and Equalizer APO import:** a downloaded correction profile is mapped to the eight bands of the headphones.
- **Automatic scenes:** a scene can also run when a program starts or when the PC joins a network.
- **Headphone usage** (Battery page): hours connected to this PC and share of each noise mode, computed from data already kept on the PC.
- **Faster:** the ANC slider, noise mode and anti-wind are confirmed about three times faster (0.25 s instead of 0.8 s for the slider, measured on Windows). On Windows, when the app has to start the service, the settings can be used after 1.7 s instead of 3.2 s.
- **More reliable:** a scene is reported as applied only after the headphones have been read back. A scene created with “Save the current state as a scene” in Equalizer mode now applies: 1.8.0 refused it. On Windows, opening the quick panel often no longer overloads the service. On KDE and GNOME, a stopped service shows immediately.
- **English interface** (Windows, KDE, GNOME): messages and refusals no longer stay in French, and the “Connect” button of a paired device works on KDE and GNOME.
- **GNOME:** a confirmation is required before turning Multipoint off or disconnecting a device, and each slider has a name for screen readers.
- **Fedora:** the `.rpm` installs again on an up-to-date Fedora. Up to 1.8.0 it required exactly Qt 6.10: Fedora 45 refused it, and so did Fedora 44 after its Qt updates.
- **Dependencies and tools updated:** Rust libraries, compiler, build tools and Decky plugin. The RustSec and npm checks no longer report any known vulnerability.

### After updating

Settings, scenes, presets and history are kept. The service and the app must be the same version, so restart both.

1. **Windows:** open the 1.9.0 installer, or extract the archive and run `installer.ps1`, whichever you already use. The installed version is stopped and replaced. If the 1.8.0 app opened, there is no Microsoft component to add. If one is missing, setup stops without changing anything and tells you which: Windows App Runtime 2 x64 (2.4.0.0 or later) or the Visual C++ v14 x64 Redistributable. If you had turned off starting with Windows from the app, the update turns it back on: untick the box in the installer, or turn it off again in Settings.
2. **Flatpak (Bazzite, SteamOS…):** quit the app (tray icon menu > Quit), stop the service with `flatpak kill io.github.asfax03l.openheadset-control`, install the new file, then reopen the app. Otherwise the new app keeps talking to the old service. Two permissions are added: media players (`org.mpris.MediaPlayer2.*`), for the playback buttons and the timer, and NetworkManager, to know the network name (scenes tied to a network).
3. **`.deb`, `.rpm` and Linux archive:** install the same way as before, then restart the service with `systemctl --user daemon-reload` and `systemctl --user try-restart momentum-daemon.service` (the archive script does it for you). Then quit the app and open it again: tray icon menu > Quit on KDE, Ctrl+Q on GNOME. Closing the window is not enough, the old version stays in memory. If the Plasma widget is shown, log in again.
4. **Plasma widget installed separately** (with the Flatpak, for example): update it with the `.plasmoid` file, then log in again. Otherwise its “Open” button still looks for the old Flatpak name.
5. **Decky plugin:** reinstall it from the new ZIP. The 1.8.0 plugin stays compatible in the meantime.
6. **Scenes saved with 1.8.0 by “Save the current state as a scene” in Equalizer mode:** they stay refused until their curve is associated with the headphones. Click “Associate older presets with this equalizer” once, on the Equalizer page (on GNOME: My sound page, “Associate”).
7. **Scripts calling `ctl`:**
   - without `--json`, `ctl connexions` and `ctl nom` now exit with code `1` and the reason when the headphones are absent (previously `0`, with an empty list or “nom non lu”);
   - with `--json`, the reply to `mode`, `niveau`, `anti-vent`, `nom` and `volume-invites` holds only the values just read back, and the others are `null`. For the battery, call `ctl --json etat`;
   - `ctl scene` returns `2` if the read-back does not show the requested settings, and `3` if it could not be done (previously `0` as soon as the headphones had accepted them);
   - `--device` is now checked when the service is running too (previously ignored). An empty name, one shared by several headphones or one that does not match the connected headphones is rejected. `reconnecter` and `codec` do not accept this option.
8. **Going back to 1.8.0:** first set “Automatic” to “never” for scenes tied to a program or a network. Otherwise 1.8.0 no longer shows them and refuses to save a scene or back up the settings. Nothing is deleted.

To check that the new service is running, with the headphones connected: `ctl etat` shows “Pause en transparence : activée” or “désactivée”. “non lu” means that the old service is still in memory.

Optional, where to find the new features:

- **Pause in transparency:** Settings page.
- **Playback buttons:** shown in the quick panel by default. To hide them, turn off “PC media players (play, tracks)” on the Settings page on Windows, or on the Scenes page on KDE and GNOME. When several players are open, the buttons control the one Windows puts forward, or the one playing on Linux; the timer pauses them all.
- **Sleep timer:** right-click the tray icon, “PC media players”, “Sleep timer” (Windows and KDE). Quitting the app cancels it. On GNOME: `ctl minuterie 30`, in a terminal left open.
- **AutoEq import:** Equalizer page, “Import a curve…” (on GNOME: My sound page, “Curve (file)”). Use the MOMENTUM 5 profile, not one made for other headphones.
- **Automatic scenes:** scene editor, “Automatic” list. The headphones must already be connected. Type the network name exactly as the system shows it, including capitals; for a program, capitals and “.exe” do not matter. A program already running or a network already joined when the service starts triggers nothing.

### Details and qualification

**Tested on the headphones** (MOMENTUM 5 M5AEBT, firmware 6.21.5, Windows 11, on 26 December 2026 with the final binaries unless stated otherwise):

- `ctl essais`: 14 out of 14 settings written, read back, then restored and read back again, including pause in transparency.
- The Windows app started its service, read the settings, then switched pause in transparency both ways: the screen and the headphones gave the same value each time.
- A scene tied to a program was applied 17 seconds after that program started (the service checks every 20 seconds). The program name was written neither to the event log nor to the history.
- On 24 December 2026, before the dependency update, `ctl media` and `ctl minuterie` controlled a real Windows player: pause, resume, then pause after one minute. The quick panel button also paused it.
- ANC slider, from request to confirmation, measured on 23 December 2026 with the code now in 1.9.0: median 807 ms with the former full read-back, 251 and 274 ms with the new one (ten tries per series).
- Settings ready after opening the app with the service stopped: 3.3 and 3.1 s with 1.8.0, 1.8 and 1.6 s with 1.9.0 (24 December 2026, two tries per version, same PC).

**Checked automatically, without headphones:** tests on Windows and Linux; Windows, KDE and GNOME apps opened in demo mode, in French and English; update from 1.8.0 with the Windows installer, the `.deb` (Debian 13, Ubuntu 26.04), the `.rpm` (Fedora 44), the Flatpak and the Linux archive, with data kept; first installation of the `.rpm` on Fedora 44 and 45, and of the Arch Linux package. Fedora 43 is out of support and no longer tested.

**Not tested yet:** 1.9.0 with the headphones on KDE, on GNOME and in game mode with Decky; media players and a scene tied to a program on Linux, in a real session; a scene triggered by a network change; listening tests with Narrator or Orca.

**Known limits:**

- In the Flatpak, a scene cannot start with a program: the sandbox does not see the programs of the PC.
- On Ubuntu 24.04 and its derivatives, the Flatpak may not reach its service, because of an old system component (`xdg-dbus-proxy` 0.1.5). This could already happen with 1.8.0 and has not been tested here.
- On Linux, the network name comes from NetworkManager. Without it, a scene tied to a network does not run.
- AutoEq import is an approximation: the profile is read at the frequency of each band, the preamp is ignored, and a curve that is too high is lowered as a whole.
- Usage hours from before the update may be too low: 1.8.0 recorded fewer measurements.
- On Windows, “Disconnect” then “Connect” in Bluetooth settings failed with 1.8.0 and has not been tried again. Turning the headphones off and on had restored the link.
- `ctl`, the diagnostic and the refusals shown by the Decky plugin stay in French.

**Also good to know:**

- A settings backup contains the text of the scenes, including the program and network names you entered. Check them before sharing the file.
- For scenes tied to a program, the service reads the list of running programs, only if a scene asks for it, and writes none of these names ([details](https://github.com/Asfax03L/momentum-5-control/blob/v1.9.0/docs/SECURITE.en.md)).
- Fixed on Windows: a second click on the icon closes the quick panel, a scene started from the taskbar jump list waits until the headphones have been read, and a mode chosen right after the ANC slider is no longer cancelled.
- Another Bluetooth device that does not answer no longer causes a loop of “disconnected” then “reconnected” notices.
- When the service does not answer, the screen says so and what to do. A service stopped on purpose stays stopped until the app is quit and opened again. In the Flatpak, the open window restarts it once.
- Comments in `prereglages.txt` are kept when saving, at the end of the file; an unrecognized line is kept there as a comment.
- The project is now called **Momentum 5 Control**. Menus, published files and identifiers keep “OpenHeadset Control” so that existing installations are not broken.
- The compiler change (Rust 1.99.0 to 1.100.1) removes a known defect: on Linux, a yes or no value passed to the KDE app could be misread. No case was observed here.
- Not updated yet, on purpose: the libraries of the Windows app (`windows`, `windows-reactor`, `tray-icon`), because their new version requires rewriting part of the app, and versions published less than a week ago.

For packages, installation steps and verification in English, see the [download center](https://asfax03l.github.io/momentum-5-control/en/download.html), the [installation guide](https://github.com/Asfax03L/momentum-5-control/blob/v1.9.0/docs/INSTALLATION.en.md) and the [verification guide](https://github.com/Asfax03L/momentum-5-control/blob/v1.9.0/docs/VERIFIER.en.md).

## v1.8.0 — 29/11/2026

### En bref

- **Windows** : l’installateur détecte Windows App Runtime 2 x64 et le redistribuable Microsoft Visual C++ v14 x64 avant de modifier l’installation.
- **Linux** : le Flatpak enregistre le nom D-Bus de l’API avant de confirmer son activation. KDE et GNOME affichent l’état porté ou non porté et expliquent certains réglages indisponibles. GNOME reçoit l’assistant de premier lancement, la saisie texte de l’égaliseur, les sauvegardes et l’export Equalizer APO.
- **MOMENTUM 5** : le service gère les réponses partielles ou inattendues. La limite du nom est de 16 caractères ASCII imprimables, conformément aux mesures sur le casque.

### À faire après la mise à jour

1. Fermer OpenHeadset Control avant la mise à jour et garder le même canal d’installation. Sur Windows 11 x64, utiliser les installateurs Microsoft signés si Setup signale un prérequis manquant.
2. Ouvrir l’application, puis vérifier les scènes, préréglages et historiques. Sous GNOME, configurer les touches dans les paramètres ouverts par le portail du bureau.
3. Les commandes historiques, les clés et les formats publics restent compatibles. Vérifier les fichiers et leurs attestations avant installation.

### Détails et qualification

- Une courbe EQ écrite depuis le PC a été relue après extinction sur le M5 en 6.21.5. Des tests logiciels couvrent les réponses GAIA inattendues et 37 vecteurs publics.
- GNOME reçoit des options de panneau rapide, de notifications et de journal plus complètes. Le module Waybar et sa feuille de style se trouvent dans les ressources Linux.
- Le centre de téléchargement et les guides principaux sont disponibles en français et en anglais. La galerie WinUI présente sept pages en mode démonstration.
- Points ouverts dans le rapport de qualification : démarrage du daemon par WinUI dans Windows Sandbox, reconnexion depuis les paramètres Bluetooth Windows et essais physiques sous Bazzite/GNOME.

### English highlights

- **Windows:** Setup checks for Windows App Runtime 2 x64 and the Microsoft Visual C++ v14 x64 Redistributable before modifying the installation.
- **Linux:** The Flatpak registers the API’s D-Bus name before completing activation. KDE and GNOME show wearing state and explain some unavailable controls. GNOME gains the first-run assistant, text entry for EQ, settings backups and Equalizer APO export.
- **MOMENTUM 5:** The service handles partial or unexpected replies. The headset name is limited to 16 printable ASCII characters, based on the hardware measurements.

### After updating

1. Close OpenHeadset Control before updating and keep your current installation channel. On Windows 11 x64, use signed Microsoft installers if Setup reports a missing prerequisite.
2. Open the app and check your scenes, presets and history. On GNOME, configure shortcuts in the desktop settings opened by the portal.
3. Historical commands, keys and public formats remain compatible. Verify files and their provenance attestations before installing.

### Details and qualification

- An EQ curve written from the PC was read back after a power cycle on the M5 running 6.21.5. Software tests cover unexpected GAIA replies and 37 public vectors.
- GNOME gains additional quick panel, notification and event log options. The Waybar module and stylesheet are available in the Linux assets.
- The download center and main guides are available in English and French. The WinUI gallery covers seven pages in demo mode.
- Open checks in the qualification report cover daemon startup by WinUI in Windows Sandbox, reconnect in Windows Bluetooth Settings, and physical testing on Bazzite/GNOME.

For packages, installation steps and verification in English, see the [download center](https://asfax03l.github.io/momentum-5-control/en/download.html), the [installation guide](https://github.com/Asfax03L/momentum-5-control/blob/v1.8.0/docs/INSTALLATION.en.md) and the [verification guide](https://github.com/Asfax03L/momentum-5-control/blob/v1.8.0/docs/VERIFIER.en.md).

## v1.7.0 — 04/11/2026

### En bref
- **Linux GNOME** : **panneau rapide** (batterie, mode de bruit, curseur ANC),
  ouvert par le menu principal, par l'action « Panneau rapide » de l'entrée de
  menu ou par un raccourci. **Raccourcis globaux** (mode suivant, profil,
  fenêtre, panneau, scènes) par le portail du bureau, qui demande votre accord
  la première fois. Lancé à l'ouverture de session, le client reste en
  arrière-plan ; Ctrl+Q le quitte.
- **Linux** : le client GNOME est maintenant dans les paquets `.deb`, `.rpm` et
  AUR, en plus de l'archive.
- **Windows** : la **batterie annoncée par Windows** s'affiche, avec la mention
  « (système) », quand le service ne joint pas le casque (comme sous Linux).
- **Windows et KDE** : nouvel avis **« Batterie à 100 % câble branché »**
  (activé par défaut, désactivable). Le casque ne signale aucune fin de charge :
  l'avis dit seulement ce qu'il lit.
- **Corrections** : curseurs ANC et volume des invites à pleine largeur sous
  KDE ; courbe de batterie lisible sous GNOME avec peu de mesures.
- Aucune nouvelle commande envoyée au casque.

### À faire après la mise à jour
- **Windows** : quitter l'interface par le menu de son icône, installer ensemble
  le service et l'interface 1.7.0, puis relancer. Windows App Runtime 2 reste
  nécessaire. Les réglages sont conservés.
- **Linux** : mettre à jour avec la méthode déjà utilisée (Flatpak, archive,
  `.deb`, `.rpm` ou AUR), puis relancer le service et les clients.
- **Facultatif, GNOME** : à la première ouverture, accepter ou modifier les
  raccourcis proposés par le bureau (Ctrl+Alt+N, P, M et O). Si le lancement à
  l'ouverture de session était déjà activé, le désactiver puis le réactiver dans
  À propos pour qu'il démarre en arrière-plan.
- **Facultatif, avis 100 %** : Paramètres > Notifications sous Windows et KDE.

### Qualification
La batterie annoncée par le système est lue sur le matériel le 04/11/2026 : 80 %
par Windows (portable) et par BlueZ (Bazzite 44), 80 % lu sur le casque.
Le panneau rapide, la courbe et les curseurs KDE sont vérifiés en démonstration
dans un écran virtuel ; l'essai automatique du client GNOME passe. Les paquets
sont installés et retirés en CI sur Debian 13, Ubuntu 26.04, Fedora 43 et 44 et
Arch. **À valider sur un vrai bureau** : les raccourcis globaux du client GNOME
(portail `GlobalShortcuts`) et les changements de réglage depuis ce client.
Alertes `minimatch` et `deepmerge` : outils de construction de l'extension Decky
(`@decky/rollup` 1.0.2, dernière version), non livrés, sans correctif publié.

## v1.6.0 — 04/11/2026

### En bref
- **Linux GNOME** : le client `momentum-gtk` (GTK 4 / libadwaita) offre
  maintenant les mêmes pages que le client KDE : Mon son (égaliseur, préréglages,
  courbes, assistant EQ), Scènes et leur éditeur, Paramètres (dont le sidetone),
  Batterie avec sa courbe, Connexion et audio, À propos et diagnostic. Il n'a ni
  panneau rapide ni raccourcis globaux.
- **Linux** : choix du **codec Bluetooth** (SBC, AAC, aptX, LDAC selon ce que
  propose PipeWire) dans KDE, dans GNOME et avec `ctl codec`.
- **Linux** : quand le service ne joint pas le casque (par exemple occupé par un
  autre appareil), la **batterie annoncée par le système** (BlueZ) s'affiche,
  avec la mention « (système) », aussi dans `ctl barre`.
- **Démonstration** : le port, la charge et le codec ont maintenant des valeurs
  simulées.
- **winget** : le manifeste préparé suit le schéma 1.12 et la nouvelle adresse
  du dépôt. Aucune soumission n'est faite.
- Aucune nouvelle commande envoyée au casque.

### À faire après la mise à jour
- **Windows** : quitter l'interface par le menu de son icône, installer ensemble
  le service et l'interface 1.6.0, puis relancer. Windows App Runtime 2 reste
  nécessaire. Les réglages sont conservés. Rien d'autre ne change sous Windows.
- **Linux** : mettre à jour avec la méthode déjà utilisée (Flatpak, archive,
  `.deb` ou `.rpm`), puis relancer. Le service et les clients doivent être de la
  même version pour afficher la batterie annoncée par le système.
- **Facultatif, GNOME** : lancer « OpenHeadset Control » depuis les applications.
  Le lancement à l'ouverture de session se règle dans À propos.
- **Facultatif, codec** : KDE ou GNOME, page Connexion et audio, ou `ctl codec`.
  Le choix est appliqué par PipeWire, pas par le casque.

### Qualification
Le choix du codec est essayé sur Bazzite 44 avec le M5 : passage à AAC, retour à
aptX HD, refus d'un codec non proposé. Le client GNOME est essayé en
démonstration et par son essai automatique, sans casque. La batterie annoncée par le
système est vérifiée par les tests, pas encore avec le casque. Sous Windows, elle n'est pas encore lue.

## v1.5.0 — 01/11/2026

### En bref
- **Windows et Linux KDE** : **retour de voix (sidetone)** dans les paramètres :
  Arrêt, Niveau 1 ou Niveau 2. Il s'ajuste aussi avec `ctl sidetone`. Chaque
  changement est relu sur le casque.
- **Linux** : `ctl barre` donne l'état au format de **Waybar** (Hyprland et
  autres). Elle lit l'état du service, sans rien envoyer au casque et sans
  démarrer un service arrêté.
- **Plus sûr** : les commandes connues pour éteindre ou déconnecter un casque, ou
  pour supprimer un appairage, sont refusées avant tout envoi.
- **Mieux vérifié** : la charge, le port et le sidetone sont maintenant essayés
  sur le casque sous Windows et sous Linux.
- GTK conserve son périmètre actuel : pas de sidetone.

### À faire après la mise à jour
- **Windows** : quitter l'interface par le menu de son icône, installer ensemble
  le service et l'interface 1.5.0, puis relancer. Windows App Runtime 2 reste
  nécessaire. Les réglages sont conservés.
- **Linux** : mettre à jour avec la méthode déjà utilisée (Flatpak, archive,
  `.deb` ou `.rpm`), puis relancer. Le service et le client doivent être de la
  même version pour proposer le sidetone.
- **Facultatif, Windows et KDE** : Paramètres > « Retour de voix (sidetone) ».
- **Facultatif, Waybar** : configuration d'exemple dans
  [`docs/LINUX.md`](docs/LINUX.md).

### Qualification
Essais sur un M5AEBT 6.21.5 sous Windows 11 et Bazzite 44, recensés dans
[`docs/preuves/registre-m5.json`](docs/preuves/registre-m5.json) : charge, port
et sidetone avec retour à la valeur d'origine. Le sidetone est aussi essayé à
travers le vrai service, depuis WinUI sous Windows et depuis `ctl` sous Linux, et
écouté pendant un appel, à l'oreille, sans mesure : rien à l'arrêt, voix plus
forte au niveau 1, plus forte encore au niveau 2.
L'interface KDE et Waybar sont essayés sans écran, en démonstration pour KDE.
Les niveaux 3 et 4 du sidetone restent exclus : jamais observés.

## v1.4.0 — 29/10/2026

### En bref
- **Windows et Linux KDE** : assistant EQ guidé dans la page Égaliseur.
  Comparer graves, médiums et aigus avec des variantes bornées à ±1 dB par
  groupe, puis comparer le résultat à la courbe initiale.
- **Choix explicites** : chaque essai attend son résultat numéroté et ses
  gains relus. Enregistrer sous un nouveau nom ou annuler avec restauration
  confirmée. Une copie initiale locale est conservée avant le premier essai.
- **Interruption sûre** : aucun réessai ni restauration automatique après
  changement de connexion ou de contexte. Les autres commandes de la même
  interface sont bloquées pendant le parcours.
- Aucun son généré, aucun nouveau profil auditif, aucune nouvelle commande
  GAIA. GTK conserve son périmètre actuel ; le diagnostic BTD 700 et le
  sidetone ne sont pas ajoutés.

### À faire après la mise à jour
- **Windows** : quitter normalement la version précédente, installer
  ensemble le service et l'interface 1.4.0, puis relancer. Windows App Runtime
  2 reste nécessaire. Les réglages et préréglages sont conservés.
- **Linux** : mettre à jour avec la méthode déjà utilisée (Flatpak, archive,
  `.deb` ou `.rpm`), puis relancer. Le Flatpak garde son identifiant et ses
  données ; aucune migration supplémentaire n'est nécessaire.
- **Facultatif, Windows et KDE** : dans Égaliseur, sélectionner le mode
  graphique et lancer les comparaisons. Restaurer ou enregistrer avant de
  quitter ; un arrêt forcé laisse la dernière courbe appliquée sur le casque.
  La copie initiale reste dans `assistant-eq/` sous le dossier des données.
- Les anciens préréglages conservent les règles d'association de la 1.3.0.
  L'assistant crée seulement de nouveaux noms et ne remplace aucune courbe
  personnelle existante.

### Qualification
Le [lot 3](docs/historique/LOT3-ASSISTANT-EQ.md) décrit le parcours et ses limites.
Tests synthétiques, démonstrations et CI Windows/Linux restent distincts
d'une séance d'écoute et d'une qualification Bluetooth matérielle.

## v1.3.0 — 29/10/2026

### En bref
- **Windows et Linux (KDE, GTK)** : les valeurs demandées par les curseurs
  restent distinctes des valeurs relues. Un retour ancien ne fait pas
  oublier la dernière intention ; une nouvelle connexion annule les
  intentions périmées. Windows et KDE protègent aussi la fin d'un geste
  contre un changement de session.
- **ANC / transparence** : le service relit les réglages liés avant un
  niveau qui suit un changement de mode ou une scène dans le même lot.
- **Préréglages et A/B, Windows et KDE** : association aux fréquences
  documentées du M5 et aux limites de gain ; refus d'une topologie
  incompatible. Les scènes refusent un ancien préréglage non associé avant
  de modifier le casque. Les courbes A/B sont abandonnées si leur contexte
  change ou si une demande échoue.
- **Windows** : nouvel accueil illustré, cartes adaptables, indicateurs de
  charge et de port séparés et réglages indisponibles expliqués, repris de
  la publication Windows 1.2.1.
- **Publication Linux** : identifiant Flatpak conservé ; contrôle explicite
  du renommage GitHub avant une exception locale limitée du linter. L'avis
  de nouvelle version reconnaît les URL du dépôt renommé.
- **Sidetone différé** : aucune preuve de rejeu PC avec restauration n'a pu
  être retrouvée ou confirmée. Aucun contrôle d'écriture sidetone n'est
  ajouté. Les captures de l'app ne sont pas une qualification PC.

### À faire après la mise à jour
- **Windows** : quitter l'interface par le menu de son icône, installer
  ensemble le service et l'interface 1.3.0, puis relancer. Windows App
  Runtime 2 reste nécessaire. Les réglages sont conservés.
- **Linux** : utiliser le paquet correspondant à l'installation actuelle
  (archive, `.deb`, `.rpm`, Flatpak, widget Plasma ou Decky), puis relancer
  l'interface. Le Flatpak garde le même identifiant et le même dossier de
  données ; aucune suppression ni migration manuelle n'est nécessaire.
- **Anciens préréglages personnels, Windows et KDE** : ils sont conservés
  mais ne s'appliquent plus sans association. Dans Égaliseur, utiliser
  « Associer les anciens préréglages à cet égaliseur » après vérification
  du casque. L'action ne change aucun réglage du casque et garde la
  sauvegarde `.bak` habituelle ; les courbes incompatibles restent présentes.
- **Scènes automatiques** : associer leurs anciens préréglages avant de
  les réutiliser. Une scène refusée indique son motif et n'applique pas
  ses autres étapes si le précontrôle du préréglage échoue.
- **Retour à une ancienne version** : les lignes de gains restent lisibles.
  Une ancienne version qui réenregistre le fichier peut supprimer les
  commentaires de topologie ; une nouvelle association sera alors requise.

### Qualification
Le [lot 2](docs/historique/LOT2-REGLAGES.md) décrit les garde-fous, les lectures ajoutées
et les limites. Tests synthétiques et démonstrations sont distincts d'un
essai matériel. Cette publication ne revendique aucune nouvelle validation
Bluetooth ni qualification du sidetone.

## windows-v1.2.1 — 29/10/2026

Section ajoutée après coup : cette publication Windows n'avait pas sa section
ici. Le tag `windows-v1.2.0` n'a pas de publication ; la 1.2.1 corrige sa
préparation.

### En bref
- **Windows uniquement** : nouvel accueil illustré, cartes adaptées à la largeur
  de la fenêtre, thèmes clair et sombre.
- Batterie, charge déclarée, état porté et activité audio sont présentés
  séparément ; 100 % ne signifie pas « charge terminée ».
- Les réglages indisponibles sont expliqués.
- La démonstration peut coexister avec l'application installée.

### À faire après la mise à jour
- Quitter OpenHeadset Control depuis le menu de son icône, lancer
  l'installateur 1.2.1, puis relancer l'application. Les réglages sont conservés.

## v1.1.0 — 25/10/2026

### En bref
Version des fonctions avancées, toutes locales et facultatives :
- **Autonomie mesurée** (page Batterie) : combien de pourcents le casque
  perd par heure et combien dure une charge complète à ce rythme, d'après
  les mesures de ce PC, puis la même chose selon le mode de réduction de
  bruit. Des mesures, jamais une « santé » de batterie.
- **Journal des événements** (page Batterie) : connexions, pertes, modes,
  refus du casque, scènes appliquées ; 30 jours, exportable, effaçable,
  jamais envoyé.
- **Notifications au choix** (Paramètres) : batterie faible, connexion
  perdue et retrouvée, et nouveau **« casque allumé sans son »** (aucune
  lecture depuis 30 minutes ; désactivé par défaut).
- **Scènes automatiques** : une scène peut s'appliquer seule à la
  connexion du casque, ou chaque jour à une heure donnée (liste
  « Automatique » de l'éditeur de scènes). Seules les commandes validées
  partent ; chaque application est notée au journal.
- **Export pour Equalizer APO** (page Égaliseur, Windows) : la courbe du
  casque au format GraphicEQ, pour la reproduire côté PC (correspondance
  approchée).
- **Reportés, avec leur raison** (ROADMAP) : égaliseur calculé d'après des
  mesures publiques et export EasyEffects (forme des filtres du casque non
  documentée), avis de fin de charge (le casque ne la signale pas).

### À faire après la mise à jour
- **Rien d'obligatoire** : vos réglages sont repris. Le journal commence à
  la mise à jour ; l'autonomie apparaît après au moins une heure de
  décharge continue (l'historique de batterie existant compte déjà).
- **Facultatif** : Paramètres > Notifications pour activer « Casque allumé
  sans son » ; éditeur de scènes > « Automatique » pour une scène au
  branchement ou à heure fixe.
- **Retour à la 1.0** : une sauvegarde ou un `scenes.txt` contenant une
  scène automatique n'est pas lu par la 1.0 (voir `docs/VERSIONS.md`).
- **Windows, KDE (archive), `.deb`, `.rpm`, AUR, Flatpak, mode jeu** :
  installer comme d'habitude ; le service est remplacé et relancé par
  l'installation.

### Fonctions avancées (jalon 1.1)
- `momentum_core::journal` : `journal.csv` (`horodatage;type;détail`),
  30 jours, 5 000 lignes au plus ; détail sans nom ni adresse (refus
  passés par `mask_addresses`) ; mode de bruit noté seulement quand il
  change ; affichage relatif (« il y a 5 min ») et export dans Documents.
  Tenu par le service ; `Command::ClearJournal` l'efface (refus si
  l'écriture échoue).
- `battery_log` : décharges continues (au moins 1 h et 5 points),
  `autonomy`, `consumption_by_mode` (chaque intervalle compte pour le mode
  noté au journal à son début), textes `autonomy_lines`.
- `alerts` : `NotificationPrefs` (`notifications.txt` : `batterie-faible`,
  `connexion`, `sans-son` = oui/non ; relu par le service à chaque avis) et
  `IdleTracker` (codec `0xFF`, relevé à l'arrêt de la lecture, pendant
  30 min ; un avis par période).
- `scenes` : clé `auto = connexion | HH:MM`, `Trigger`, un déclenchement
  par scène au plus (refus à la lecture et à l'enregistrement). Service :
  scène « à la connexion » lancée après l'enregistrement du premier état ;
  scènes à heure fixe vérifiées toutes les 20 s, une fois par jour
  (`momentum_service::clock`, `GetLocalTime` sous Windows, `localtime_r`
  sous Linux). Une scène automatique incomplète donne une notification.
- `presets::format_graphic_eq` : 8 bandes du M5 en GraphicEQ ; refus sinon.
- Interfaces WinUI et KDE : carte « Autonomie mesurée », « Journal des
  événements » (export, effacement confirmé), interrupteurs de
  notifications, liste « Automatique » et heure dans l'éditeur de scènes,
  bouton « Exporter pour Equalizer APO ».
- Essai sur le M5 (Bazzite, service 1.1 avec un dossier de données
  d'essai) : scène « à la connexion » appliquée (anti-vent coupé, relu),
  réappliquée après une perte de connexion passagère, puis scène à heure
  fixe appliquée (anti-vent remis, relu) ; journal conforme ; état final
  identique à l'état d'origine. Un premier essai avait montré que la scène
  « à la connexion » partait avant l'enregistrement de l'état (refusée) :
  corrigé avant la publication.
- `docs/VERSIONS.md` : `notifications.txt` et `journal.csv` ajoutés aux
  fichiers stables ; compatibilité des sauvegardes précisée (une 1.y
  importe celles des 1.x antérieures ou égales).

## v1.0.0 — 25/10/2026

### En bref
**Première version stable.** Rien ne change dans l'usage quotidien ; ce
qui change, ce sont les engagements :
- **Compatibilité garantie pour toute la série 1.x** : vos fichiers de
  réglages (scènes, préréglages, raccourcis…), la sauvegarde JSON, la
  ligne de commande `ctl` (et sa sortie `--json`) et l'API D-Bus restent
  compatibles jusqu'à une éventuelle 2.0, annoncée à l'avance
  ([`docs/VERSIONS.md`](docs/VERSIONS.md)).
- **Failles de sécurité** : signalement privé depuis l'onglet Security du
  dépôt ; accusé de réception visé sous 7 jours, correctif d'une faille
  sérieuse sous 30 jours ([`SECURITY.md`](SECURITY.md)).
- **Avis de nouvelle version**, nouveau et **désactivé par défaut**
  (Paramètres, WinUI et KDE) : au lancement, l'interface lit la dernière
  publication sur GitHub et propose de voir sa page. Seules votre adresse
  IP et le nom de l'application parviennent à GitHub ; rien n'est
  téléchargé ni installé. Pas dans le Flatpak, qui se met à jour par
  Flatpak.
- Chaque point encore ouvert a une décision écrite (ROADMAP, « Décisions
  de la 1.0 ») : soumissions aux catalogues après votre accord, client
  GNOME en aperçu, écoute au lecteur d'écran par le mainteneur.

### À faire après la mise à jour
- **Rien d'obligatoire** : réglages, scènes et historique de la 0.16 sont
  repris tels quels.
- **Facultatif** : pour être prévenu des prochaines versions, activer
  Paramètres > « Avis de nouvelle version ».
- **Windows, KDE (archive), `.deb`, `.rpm`, AUR, Flatpak, mode jeu** :
  installer comme d'habitude.

### Version stable (jalon 1.0)
- `docs/VERSIONS.md` : versionnage sémantique, interfaces publiques
  (fichiers du dossier des données, sauvegarde `version: 1`, `ctl` et
  `--json` version 1 avec ses codes de sortie, `org.openheadset.Control1`),
  ce qui n'en fait pas partie (interfaces graphiques, textes, journaux,
  diagnostic, canal nommé Windows, crates internes), cas d'un nouveau
  micrologiciel, versions maintenues.
- `SECURITY.md` : versions maintenues, signalement privé (activé sur le
  dépôt), délais visés, périmètre ; résumé en anglais.
- `momentum_core::update_check` : lecture de la réponse de l'API GitHub
  (ni brouillon, ni préversion, page limitée aux publications du dépôt),
  comparaison des versions, choix dans `mises-a-jour.txt` (`avis = oui`,
  absent = non). Requête par WinRT (`Windows.Web.Http`) sous Windows, par
  `XMLHttpRequest` de QML sous KDE ; jamais en démonstration ni dans le
  Flatpak. Test réseau de la lecture Windows, lancé à la main
  (`cargo test -p momentum-winui -- --ignored`).
- `docs/SECURITE.md` : section « Réseau des interfaces » ; le service n'a
  toujours aucun accès réseau.
- Guide, FAQ et site : nouvelles versions, garanties de la 1.0.

## v0.16.0 — 25/10/2026

### En bref
Version des langues, de l'accessibilité et de l'accueil :
- **Interfaces en anglais.** WinUI, KDE, GNOME, le widget Plasma, la
  recherche KRunner, l'extension Decky, les entrées de menu et
  l'installateur Windows suivent la langue du système : français si c'est
  la sienne, anglais sinon. Paramètres > **Langue** permet de choisir
  (langue du système, Français, English), au prochain lancement. `ctl` et
  le texte du diagnostic restent en français.
- **Accessibilité.** Chaque commande porte un nom lu par les lecteurs
  d'écran (curseurs, listes et bandes de l'égaliseur compris) ; les titres
  de page et de section sont annoncés comme titres ; tout se fait au
  clavier, sans piège ; les textes secondaires gardent un contraste d'au
  moins 4,5:1. Vérifié automatiquement à chaque modification.
- **Assistant de premier lancement** : Bluetooth (bouton vers les
  paramètres), appairage (avec l'état du casque en direct), Windows App
  Runtime, Multipoint. Rouvrable depuis « À propos ».
- **Signaler un problème en un clic** (« À propos ») : le diagnostic
  expurgé s'affiche, puis le formulaire de bogue GitHub s'ouvre dans le
  navigateur, déjà rempli. Rien n'est envoyé avant que vous le validiez
  sur GitHub.
- **Guide d'utilisation et FAQ**, en français et en anglais, et un **site**
  : <https://asfax03l.github.io/openheadset-control/>.
- **Discussions GitHub** pour les questions ; les issues restent pour les
  bogues et la compatibilité.

### À faire après la mise à jour
- **Tous les systèmes** : au premier lancement de cette version,
  l'assistant s'ouvre une fois ; « Passer l'assistant » le ferme pour de
  bon (fichier `assistant.txt` du dossier des données). Pour garder
  l'interface en français sur un système anglais : Paramètres > Langue >
  Français, puis relancer l'interface.
- **Windows** : installer comme d'habitude. L'installateur est maintenant
  en anglais sur un Windows anglais.
- **KDE (archive Linux)** : relancer `./installer-linux.sh` pour les
  entrées de menu et la recherche KRunner traduites. Flatpak, `.deb`,
  `.rpm`, AUR : rien de particulier.
- **Mode jeu** : installer `openheadset-control-v0.16.0-decky.zip` ;
  l'extension suit la langue de Steam.

### Langues (jalon 0.16)
- **Catalogue** `crates/momentum-core/src/i18n/en.txt` : textes sources
  français, traduction anglaise en regard (`tr`, `trf`). Langue choisie par
  `OPENHEADSET_LANG`, puis `langue.txt` (`langue = auto|fr|en`), puis
  `LC_ALL`/`LC_MESSAGES`/`LANG`, puis la langue d'affichage de Windows ;
  français par défaut. Les messages d'erreur du service et du client sont
  traduits aussi.
- Tests : chaque texte passé à `tr`/`trf` dans le code Rust et QML a sa
  traduction (`every_text_of_the_interfaces_is_translated`), avec le même
  nombre de `{}` et de retours à la ligne ; chaque liste de choix est
  traduite.
- Widget Plasma et extension Decky : dictionnaires propres (QML seul,
  React). Entrées `.desktop` : anglais par défaut, `[fr]` en traduction.
  Inno Setup : langues `fr` et `en`, messages propres en `[CustomMessages]`.
- Essais d'interface WinUI (UI Automation) et KDE (hors écran) rejoués en
  français et en anglais en CI.

### Accessibilité
- WinUI : `AutomationProperties.Name` sur les curseurs (ANC ↔
  transparence, bandes « Bande 90 Hz »…, volume des invites) et les listes
  déroulantes (préréglage, extinction automatique, invites, champs de
  scène) ; titres de niveau 1 (page) et 2 (cartes).
- KDE : `Accessible.name` sur les curseurs, listes et interrupteurs sans
  texte propre ; widget Plasma idem. Test `accessibilite_qml` : chaque
  commande QML a un nom accessible.
- `scripts/audit-accessibilite-winui.ps1` (CI, deux langues) : chaque
  commande visible de chaque page a un nom accessible et entre dans le
  parcours clavier ; puis Tab jusqu'à l'anti-vent, Espace le bascule, et
  la tabulation fait le tour de la fenêtre.
- Contraste : textes secondaires à 70 % d'opacité au moins (le seul à
  60 % passait sous 4,5:1 en thème clair).
- Écoute réelle au Narrateur et à Orca : à faire par le mainteneur.

### Premier lancement, rapport de bogue, documentation
- `momentum_core::assistant` : étapes communes à WinUI et KDE ; montré
  une fois, jamais en démonstration sans `--assistant`. Essais
  `essai-assistant-winui.ps1` et `--essai-assistant` (KDE) en CI.
- `diagnostic::issue_url` : formulaire `bogue.yml` prérempli (version,
  interface, système, diagnostic), adresse limitée à 7 000 caractères
  (diagnostic raccourci sur une fin de ligne, avec renvoi vers « Copier le
  diagnostic »). Choix du formulaire vérifiés par un test.
- `docs/GUIDE.md`, `docs/GUIDE.en.md`, `docs/FAQ.md`, `docs/FAQ.en.md` ;
  site construit par pandoc (`scripts/construire-site.sh`), liens et
  ancres vérifiés (`scripts/verifier-site.py`), publié par le workflow
  « Site ».
- Lien vers les Discussions dans le choix de formulaire des issues.
- Installateur Windows : section `const` vide retirée (refusée par ISCC).

## v0.15.1 — 25/10/2026

### En bref
Version de fiabilisation, sans nouvelle fonction. Elle corrige les douze
constats (A01 à A12) de l'audit du projet du 24/10/2026 :
- **Vos réglages ne peuvent plus être écrasés en silence.**
  - Deux enregistrements simultanés (deux interfaces, ou une interface et
    `ctl`) ne perdent plus l'une des modifications.
  - L'effacement de l'historique de la batterie n'est plus annoncé réussi
    quand l'écriture sur le disque a échoué.
  - Un fichier de raccourcis dans un autre encodage n'est plus remplacé par
    les valeurs par défaut.
- **Linux : le service ne peut plus lire le reste de votre dossier
  personnel.** Jusqu'ici, il ne pouvait pas y écrire mais pouvait le lire,
  contrairement à ce que disaient les notes de la v0.11.0.
- **Ubuntu 24.04 et suivants : le service démarre enfin.** Depuis la
  v0.11.0, le durcissement l'empêchait d'y démarrer, à cause de la
  restriction d'AppArmor sur les espaces de noms. Un complément lève les
  options en cause. Sous Ubuntu, le masquage du dossier personnel ne peut
  pas s'appliquer (voir `docs/SECURITE.md`).
- **Tests sans danger pour vos données** : la suite de tests n'écrit plus
  dans l'historique réel de la batterie (c'est arrivé une fois sur le PC
  d'essai ; l'historique a été reconstitué).
- **Windows** : une attente du service qui dépasse son délai libère
  maintenant le canal, au lieu de laisser une lecture bloquée.
- **Installateur Linux** : une panne en cours de route est annoncée comme
  installation partielle, avec la marche à suivre ; le client GNOME est
  sauvegardé et remis comme les autres programmes.

### À faire après la mise à jour
- **Ubuntu (archive ou `.deb`)** : installer la v0.15.1. Le service démarre
  maintenant ; rien d'autre à faire.
- **Linux (archive, `.deb`, `.rpm`, AUR)** : installer comme d'habitude.
  L'unité du service change (`ProtectHome=tmpfs`) ; l'installateur et les
  paquets la remplacent et redémarrent le service. Si vous avez déplacé
  le dossier des données avec `XDG_DATA_HOME`, le service ne le voit plus :
  garder `~/.local/share/momentum-ctl-win`.
- **Windows, Flatpak, mode jeu** : rien de particulier.

### Fiabilisation (audit du 24/10/2026)
- **A01** : le service reçoit le chemin de l'historique au démarrage
  (`Shared::battery_file`) au lieu de le relire dans l'environnement ; les
  essais utilisent un dossier temporaire. La CI lance toute la suite avec un
  dossier de données témoin et échoue si un fichier témoin change
  (`scripts/essai-temoin.sh`, Windows et Linux).
- **A02** : unité systemd `ProtectHome=tmpfs`, avec en écriture le dossier
  des données et Documents, le socket du bus et, en lecture seule, le
  binaire (`BindPaths`, `BindReadOnlyPaths`). `docs/SECURITE.md` corrigé.
  Essayé sur Bazzite avec le M5 (6.21.5) : service démarré par l'unité,
  état lu, anti-vent coupé, relu, puis remis et relu ; fichier personnel
  illisible, données et Documents inscriptibles, bus joignables.
- **A03** : verrou commun à tous les auteurs d'un dossier de données
  (`paths::lock_dir`, `File::lock`), qui couvre la lecture, la
  vérification et le remplacement (`update_user_file`). Il est utilisé
  par les préréglages, les scènes, les raccourcis, le panneau et l'import
  des réglages. Essais : 200 courses, un seul succès par course ; 50
  ajouts simultanés de préréglages, les deux gardés.
- **A04** : l'effacement de l'historique écrit d'abord l'historique vide ;
  un échec est un refus (« historique non effacé ») et garde les mesures.
  Les écritures de l'historique remplacent le fichier d'un bloc.
- **A05** : `raccourcis.txt` n'est créé que s'il est absent (création
  exclusive). Illisible : gardé tel quel, valeurs par défaut en mémoire,
  et l'éditeur de scènes ne le réécrit pas.
- **A06** : la tâche CI `service-durci` lance le service par son unité
  sous `systemd --user` et vérifie les accès à l'exécution
  (`scripts/essai-confinement.sh`), en plus du score statique. Ce premier
  vrai lancement a révélé que le service ne démarrait pas sous Ubuntu 24.04
  et suivants (AppArmor). D'où le complément `momentum-daemon-apparmor.conf`,
  posé par `installer-linux.sh` quand la restriction est active et inclus
  dans le `.deb`. L'essai se fait en deux phases : Ubuntu restreint avec le
  complément, puis unité complète, masquage du dossier personnel exigé.
- **A07** : la publication attend une CI verte sur la même révision. Le
  workflow est en lecture seule, sauf le job qui publie. Les actions sont
  épinglées sur une révision. Reste la protection de `main`, un réglage du
  dépôt qui demande l'accord du mainteneur.
- **A08** : installateur Linux. Le client GTK est sauvegardé et remis avec
  les autres binaires ; une panne après leur remplacement est annoncée
  « installation partielle » ; un redémarrage raté du service est
  signalé. Essai en CI avec panne injectée
  (`scripts/essai-installateur-linux.sh`).
- **A09** : client du canal nommé Windows en E/S asynchrones, avec une
  échéance unique. Délai dépassé : l'opération est annulée (`CancelIoEx`)
  et le canal fermé. Essai avec un faux serveur muet.
- **A10** : `cargo deny` vérifie aussi les interdictions (`bans`) ; les
  exceptions zbus 5, devenues inutiles, sont retirées.
- **A11** : vérification de `momentum-gtk` avec Rust 1.92 dans la matrice
  MSRV.
- **A12** : documentation alignée : règles du CHANGELOG, trois
  interfaces, contenu de l'archive Linux, F14 requalifié.

## v0.15.0 — 25/10/2026

### En bref
Version de l'intégration au bureau :
- **KDE : recherche de Plasma (KRunner)**. Taper « anc off »,
  « transparence » ou « scène Transport » dans la recherche (Alt+Espace)
  règle le casque. Un refus s'affiche en notification.
- **Windows : liste de raccourcis**. Un clic droit sur l'icône
  d'OpenHeadset Control dans la barre des tâches propose les scènes, à
  appliquer sans ouvrir la fenêtre.
- **Windows : pastille de batterie** sur cette icône, quand la fenêtre
  est ouverte.
- **Mode jeu (Bazzite, Steam Deck) : extension Decky Loader** avec la
  batterie, la réduction de bruit, l'anti-vent et les scènes.
- Tout passe par le service, avec les mêmes refus que les interfaces ;
  aucune de ces intégrations ne parle directement au casque.
- **Reportés** : les widgets du tableau de Windows 11 et de la Xbox Game
  Bar exigent une application empaquetée (MSIX), donc la signature.

### À faire après la mise à jour
- **KDE (archive Linux)** : relancer `./installer-linux.sh`, qui pose la
  recherche KRunner. Elle apparaît dans la recherche de Plasma après une
  nouvelle session, ou dans Configuration du système > Recherche. Avec le
  Flatpak, la recherche n'est pas disponible (Flatpak ne peut pas
  l'exporter).
- **Windows** : installer comme d'habitude. La liste de raccourcis apparaît
  après le premier lancement de l'interface.
- **Mode jeu** : installer `openheadset-control-v0.15.0-decky.zip` depuis
  Decky (mode développeur, « Install Plugin from ZIP »), avec OpenHeadset
  Control déjà installé.
- **`.deb`, `.rpm`, AUR** : rien de particulier (la recherche KRunner est
  incluse).

### Intégration au bureau (jalon 0.15)
- **KRunner** : le service sert `org.kde.krunner1` sur `/runner`
  (déclaration `assets/linux/openheadset-control-krunner.desktop`). La
  recherche (`momentum_client::runner`, sans accents ni casse) propose les
  modes de bruit, l'anti-vent, l'audio spatial, les scènes et la batterie ;
  chaque choix part par `service::submit`, comme les commandes des
  interfaces, et un échec, immédiat ou après relecture, devient une
  notification. Essayé sur Bazzite avec le M5 (6.21.5) : résultats pour
  « anc off », « scène Transport » et « batterie » ; anti-vent coupé par la
  recherche, relu, puis remis et relu.
- **Liste de raccourcis Windows** (`frontends/winui/src/taskbar.rs`) : une
  entrée par scène (dix au plus) qui relance l'interface avec
  `--scene <nom>`. Ce lancement envoie la scène au service, attend son
  résultat, montre une notification en cas d'échec et se ferme sans
  fenêtre. Essayé sous Windows 11 avec le M5 : scène inconnue refusée
  (code 1, notification), scène de l'état actuel appliquée (code 0, état
  inchangé), liste écrite.
- **Pastille de batterie** (`ui::battery_badge_rgba`, verte, orange à 30 %,
  rouge à 15 %) sur l'icône de la fenêtre dans la barre des tâches, par
  `ITaskbarList3`.
- **Extension Decky** (`decky/`) : interface React (`@decky/ui`) et backend
  Python qui n'accepte que les actions du panneau et appelle
  `ctl --json --service-requis`. Essais du backend avec un faux `ctl` en
  CI ; archive `…-decky.zip` jointe aux publications.
- **`ctl --service-requis`** : jamais de connexion directe au casque
  (refus si le service est introuvable), pour les intégrations.
- Publication : 18 fichiers (extension Decky en plus).

## v0.14.0 — 24/10/2026

### En bref
Version des paquets natifs :
- **Windows : vrai installateur** (`…-windows-x86_64-installateur.exe`).
  Il s'installe pour l'utilisateur, sans droits administrateur, et met à
  jour une installation faite avec `installer.ps1`. On le désinstalle par
  Paramètres > Applications. L'archive et le script restent proposés.
- **Linux** : les paquets `.deb` et `.rpm` sont désormais essayés en mise à
  jour par-dessus la version publiée précédente. Un `PKGBUILD` pour l'AUR
  (Arch, CachyOS) est essayé dans Arch à chaque PR. Le widget Plasma est
  aussi publié seul (`.plasmoid`), pratique avec le Flatpak.
- **Catalogues** : winget, l'AUR et le KDE Store sont préparés
  (`docs/SOUMISSIONS.md`) mais **rien n'est envoyé** sans l'accord du
  mainteneur, comme pour Flathub.
- Correction : dans l'archive Linux, `installer-linux.sh` est maintenant
  exécutable, comme l'indiquent les notes (`./installer-linux.sh`).

Rien ne change dans les interfaces, le service ni les commandes du casque.

### À faire après la mise à jour
- **Windows** : télécharger l'installateur et l'ouvrir ; il remplace la
  version en place (installée par lui ou par `installer.ps1`), sans
  toucher aux réglages. Rien d'autre à faire.
- **Widget Plasma avec le Flatpak** : `kpackagetool6 --type Plasma/Applet
  --upgrade openheadset-control-v0.14.0.plasmoid` (ou `--install` la
  première fois).
- **Archive Linux, Flatpak, `.deb`, `.rpm`** : rien de particulier, même
  procédure que d'habitude.

### Paquets natifs (jalon 0.14)
- **Installateur Windows** (`packaging/windows/openheadset-control.iss`,
  Inno Setup 6) : par utilisateur, même dossier, raccourci et entrée de
  démarrage que `installer.ps1` ; vérifie le Windows App Runtime 2 avant
  d'installer ; arrête seulement les processus de son dossier ; inscrit
  dans les applications installées ; réglages gardés à la désinstallation.
  Essai (`scripts/essai-installateur-windows.ps1`) en CI : mise à jour
  par-dessus la v0.13.0 installée par `installer.ps1`, réinstallation,
  désinstallation (programmes, raccourci, démarrage et inscription retirés,
  réglages gardés).
- **`.deb` et `.rpm`** : `verifier-installation.sh` installe d'abord le
  paquet de la v0.13.0, puis le nouveau par-dessus, et vérifie la version.
- **AUR** (`packaging/aur/`) : `PKGBUILD` compilé depuis l'archive de
  l'étiquette, rempli par `preparer.sh` ; tâche CI `Arch Linux (AUR)` :
  `makepkg`, `namcap`, installation, réinstallation, chargement de
  l'interface, retrait.
- **winget** (`packaging/winget/preparer.ps1`) : manifestes (type `inno`,
  portée utilisateur, dépendance `Microsoft.WindowsAppRuntime.2`) validés
  par `winget validate`.
- **KDE Store** : `openheadset-control-vX.Y.Z.plasmoid` joint aux
  publications (métadonnées vérifiées à la racine).
- Publication : 16 fichiers (installateur Windows et `.plasmoid` en plus),
  chacun avec son empreinte et sa provenance.

## v0.13.0 — 24/10/2026

### En bref
Version bêta de la distribution, surtout pour le Flatpak :
- **Nouvel identifiant du Flatpak** : `io.github.asfax03l.openheadset-control`
  (avant : `org.openheadset.Control`). Flathub n'accepte un identifiant que
  s'il correspond à un domaine ou à un dépôt de l'auteur. Le nom D-Bus du
  service (`org.openheadset.Control`) ne change pas : widget Plasma, `ctl`
  et scripts continuent de fonctionner.
- **Flatpak construit sans réseau** : chaque dépendance Rust est figée avec
  son empreinte, comme Flathub l'exige, et le paquet passe le contrôle de
  Flathub (`flatpak-builder-lint`) à chaque PR.
- **Permissions resserrées** : l'icône de la zone de notification n'a plus
  besoin de posséder les noms `org.kde.*`.
- **Migration des réglages** : un script recopie réglages, scènes et
  historique de l'ancien Flatpak, ou de l'installation par l'archive, vers
  le nouveau Flatpak, sans rien supprimer ni écraser.
- **Flathub** : la soumission est prête (`docs/historique/FLATHUB.md`) mais **pas
  envoyée** ; elle attend l'accord du mainteneur.

Rien ne change pour Windows, l'archive Linux ni les paquets `.deb`/`.rpm`,
sauf le nom de la fiche AppStream.

### À faire après la mise à jour
- **Flatpak** : l'ancien Flatpak n'est pas remplacé automatiquement (autre
  identifiant). Quitter l'application, désinstaller l'ancien
  (`flatpak uninstall --user org.openheadset.Control`, réglages gardés sur
  le disque), installer le nouveau, puis **avant de le lancer** reprendre
  les réglages avec `migrer-reglages.sh` (`--essai` d'abord). Commandes
  exactes dans les notes de publication et `docs/LINUX.md`.
- **Passage de l'archive Linux au Flatpak** : `./installer-linux.sh
  --desinstaller`, puis la même procédure (le script reprend
  `~/.local/share/momentum-ctl-win`). Un seul service peut porter le nom
  D-Bus `org.openheadset.Control`.
- **Widget Plasma ou `ctl` hors du Flatpak** : ils ne peuvent plus
  démarrer le service du Flatpak eux-mêmes ; ouvrir l'application une fois
  par session (ou la lancer à l'ouverture de session).
- **Windows, archive Linux, `.deb`, `.rpm`** : rien de particulier.

### Distribution (jalon 0.13-bêta)
- **Sources figées** (`packaging/flatpak/sources-cargo.sh`) :
  `cargo-sources.json` produit depuis `Cargo.lock` par
  flatpak-cargo-generator, à une révision et une empreinte fixées. Le
  manifeste n'a plus `--share=network` et compile avec `--offline`.
- **Identifiant** `io.github.asfax03l.openheadset-control` : manifeste,
  fiche AppStream (`<replaces>` l'ancien identifiant ; anglais par défaut,
  français en traduction ; couleurs, notes de version), entrée de menu,
  icônes. Les paquets `.deb` et `.rpm` installent la fiche sous ce nom.
- **Activation D-Bus dans le Flatpak** : Flatpak n'exporte que les
  fichiers nommés d'après l'application. Le service est déclaré sous cet
  identifiant et prend aussi `org.openheadset.Control` ; le client du
  Flatpak le démarre par ce nom quand le service n'est pas trouvé.
- **Permissions** : `--own-name=org.kde.*` retiré (icône inscrite sous le
  nom unique de la connexion, essayé avec la zone de notification de KDE) ;
  `--own-name=org.openheadset.Control` ajouté (le nom n'est plus celui de
  l'application).
- **Migration** (`packaging/flatpak/migrer-reglages.sh`) : copie seule,
  fichiers déjà présents gardés, `--essai`, `--depuis flatpak|local`
  (exigé si les deux anciennes installations existent), refus si le
  nouveau Flatpak est lancé.
- **Essayé sur Bazzite** (M5, 6.21.5), avec le paquet de la CI :
  installation, migration depuis l'installation par script, service du
  Flatpak démarré par activation, état du casque lu par le Bluetooth du
  bac à sable, scènes migrées retrouvées, mise à jour par-dessus,
  désinstallation (exports retirés, réglages gardés).
- **Flathub** (`docs/historique/FLATHUB.md`, `packaging/flatpak/flathub.sh`) :
  manifeste à source git figée (étiquette et révision), sources Cargo,
  `flathub.json`, permissions justifiées et texte de la PR. Non soumis.
- CI : le workflow Flatpak sert aussi à la publication (même construction),
  vérifie les fichiers exportés et passe `flatpak-builder-lint` sur le
  manifeste et le dépôt construit.

## v0.12.0 — 24/10/2026

### En bref
Version pour GNOME :
- **Nouveau client GNOME** (GTK 4 et libadwaita), au style de GNOME, à
  côté du client KDE. Cette première étape contient la page Accueil :
  batterie, mode de réduction de bruit, curseur ANC ↔ transparence,
  anti-vent et audio spatial. Comme les autres interfaces, il passe par
  le service et affiche l'état relu sur le casque ; un refus ou un échec
  s'affiche en notification.
- **Feuille de route GNOME** : `docs/PARITE.md` liste ce que le client
  KDE sait faire et dans quel ordre le client GNOME le rattrapera
  (égaliseur, paramètres, scènes…).

Concerne surtout les utilisateurs de GNOME sous Linux. Rien ne change
pour Windows, KDE, le widget Plasma ni le service.

### À faire après la mise à jour
- **GNOME, installation par l'archive** : `./installer-linux.sh` installe
  aussi le client GNOME (entrée de menu « OpenHeadset Control (GTK) ») ;
  il demande GTK 4.14 et libadwaita 1.5 ou plus récents (Fedora 40,
  Ubuntu 24.04 et suivantes). Pour essayer sans casque :
  `momentum-gtk --demo`.
- **GNOME avec le Flatpak ou les paquets `.deb`/`.rpm`** : le client GNOME
  n'y est pas encore ; continuer avec le client KDE, ou installer
  l'archive.
- **Windows, KDE, Flatpak** : rien de particulier.

### GNOME (jalon 0.12)
- **Client GTK 4 / libadwaita** (`momentum-gtk`, PR #54) : client du
  service (mêmes fils que le client KDE, mêmes modèles de vue, même suivi
  des demandes), page Accueil, bandeau d'incident ou de démonstration,
  indicateur d'envoi, une seule instance, entrée de menu. Curseur envoyé
  après 350 ms sans mouvement, comme sous Windows. Essayé avec le vrai
  service sur Bazzite (M5, 6.21.5) : état lu et affiché ; écritures
  essayées en démonstration.
- **Parité définie** avec le client KDE (`docs/PARITE.md`) : six étapes,
  de l'Accueil aux pages Batterie et Audio ; zone de notification à
  décider (GNOME n'en a pas de standard).
- CI : tâche `gnome` (Fedora 44, auto-test de l'interface sur Broadway)
  et compilation dans la tâche `linux` (Ubuntu 24.04, GTK 4.14). Le
  client GTK demande Rust 1.92 (gtk-rs).
- Archive Linux : `momentum-gtk` inclus, installé par
  `installer-linux.sh` et retiré par `--desinstaller`.

## v0.11.0 — 24/10/2026

### En bref
Version de confiance et de solidité, sans nouveau réglage du casque :
- **Linux, service plus sûr** : le service ne peut plus toucher qu'au
  Bluetooth, à D-Bus, à son propre dossier et à `~/Documents` (export du
  profil). Même s'il était piraté, il ne pourrait ni lire ni modifier le
  reste de vos fichiers.
- **Téléchargements vérifiables** : chaque fichier publié est accompagné
  d'une preuve signée par GitHub de l'endroit où il a été construit, et de
  la liste de toutes les bibliothèques qu'il contient (SBOM). Mode
  d'emploi dans `docs/VERIFIER.md`.
- **Notes de publication détaillées** : chaque publication dit quel
  fichier télécharger, comment installer ou mettre à jour pas à pas, et
  quoi faire après la mise à jour.
- **`ctl essais`** : une suite d'essais qui vérifie, sur votre casque, que
  chaque réglage validé s'écrit, se relit et revient à sa valeur
  d'origine.

Concerne surtout Linux (service durci) ; les vérifications de
téléchargement concernent tout le monde.

### À faire après la mise à jour
- **Linux, installation par l'archive** : `./installer-linux.sh` relance
  lui-même le service avec les nouvelles protections ; rien de plus.
- **Linux, `.deb` ou `.rpm`** : après la mise à jour du paquet, recharger
  systemd et relancer le service, pour qu'il démarre avec les nouvelles
  protections :
  `systemctl --user daemon-reload && systemctl --user try-restart momentum-daemon.service`.
- **Linux, export du profil auditif** : le service n'écrit plus que dans
  `~/Documents` ; choisir un dossier à l'intérieur (ou y exporter, puis
  déplacer le fichier).
- **Flatpak et Windows** : rien de particulier, le service n'a pas changé
  (le Flatpak a déjà son propre bac à sable).

### Sécurité et confiance (jalon 0.11)
- **Service Linux durci** (PR #44) : unité systemd commune à l'archive,
  au `.deb` et au `.rpm` (`ProtectSystem=strict`, dossier personnel en
  lecture seule sauf les données du service et `~/Documents`, réseau
  limité à `AF_UNIX` et `AF_BLUETOOTH`, aucune capacité, filtre d'appels
  système). Score `systemd-analyze security` : 9,4 avant, 1,5 après.
  Essayé sur le casque (connexion, lecture, anti-vent écrit puis remis).
  CI : tâche `service-durci` (score maximal 2,5 et démarrage réel du
  service). Étude des droits réduits sous Windows dans
  `docs/SECURITE.md` : rien changé pour l'instant.
- **Provenance et SBOM des publications** (PR #45) : attestations de
  provenance GitHub (Sigstore) sur chaque paquet, inventaire CycloneDX 1.5
  de toutes les dépendances joint à la publication, essai à blanc du
  workflow à la main. `docs/VERIFIER.md` : empreintes, `gh attestation
  verify`, lecture du SBOM, premiers résultats de reproductibilité (`ctl`
  identique octet pour octet entre deux constructions).
- **Notes de publication détaillées** (PR #46) : générées par
  `scripts/notes-publication.py` depuis ce journal et les noms réels des
  fichiers (« En bref », « À faire après la mise à jour », fichier à
  télécharger, installation par système, vérification, contrôle après
  mise à jour). Sans ces deux sous-sections, la publication est refusée.

### `ctl`
- **`ctl essais`** (PR #49) : rejoue les 12 écritures validées sur le M5,
  chacune écrite, relue, remise à sa valeur d'origine et relue ; arrêt à
  la première anomalie, après une tentative de remise. `--liste` choisit
  les essais (tous par défaut), `--simulation` montre le plan sans rien
  écrire, `--rapport` écrit un compte rendu en Markdown sans donnée
  personnelle. Jamais le nom, le
  multipoint, les connexions ni le profil auditif. Essayé sur le casque
  (micrologiciel 6.21.5, 24/10/2026) : 12 réussis sur 12, état d'origine
  retrouvé. Juste après le démarrage du service, attendre quelques
  secondes : les réglages pas encore lus sont « sautés ».

### Qualité
- **Couverture des tests** (PR #47) : tâche CI `couverture`
  (`cargo-llvm-cov`), échec si le protocole passe sous 80 % des lignes ;
  descriptions des trames (`probe`, journaux) désormais testées.
- **Budget de ressources** (PR #48) : tâche CI `ressources` qui mesure la
  mémoire et le temps processeur du service et du client KDE au repos
  (seuils : 40 Mio et 3 s pour le service, 450 Mio et 15 s pour le
  client) ; script équivalent pour WinUI. Méthode et chiffres dans
  `docs/RESSOURCES.md`.
- **Tests d'interface automatisés** (PR #52), en mode démonstration, à
  chaque PR : client KDE (auto-test `--demo --essai-interface` : chaque
  page, un réglage simulé relu à l'affichage, panneau rapide) et WinUI
  (UI Automation : chaque page par la navigation, anti-vent basculé et
  relu ; capture jointe en cas d'échec). Les interrupteurs de WinUI ont
  désormais un nom accessible (« Anti-vent »… au lieu de « Activé »), lu
  par les lecteurs d'écran.
- CI : YAML de la tâche `couverture` réparé (PR #50), qui empêchait toute
  la CI principale de tourner.

## v0.10.0 — 23/10/2026

Essais sur le casque (M5, micrologiciel 6.21.5, Bazzite, 23/10/2026) :
reconnexion après une déconnexion côté PC, scène enregistrée depuis
l'état puis appliquée, scène « Écoute », retour à l'état d'origine relu ;
diagnostic PipeWire comparé aux réglages son du bureau (sortie par défaut,
profil A2DP, codec aptX HD).

### En bref
Version de confort, surtout pour Linux :
- **Vos scènes plus vite** : un bouton enregistre les réglages actuels du
  casque comme nouvelle scène, sans tout recopier à la main.
- **Vos réglages sur un autre PC** : scènes, préréglages, raccourcis,
  panneau rapide et thème tiennent dans un seul fichier à exporter puis
  importer (rien n'est écrasé sans sauvegarde).
- **Casque décroché ?** Le bouton « Reconnecter le casque » relance la
  connexion Bluetooth du PC (Linux) ou ouvre les paramètres Bluetooth
  (Windows).
- **Linux, son** : la page « Connexion et audio » dit si le casque est
  bien la sortie son, en quel profil (musique ou appel) et avec quel codec.
- **Nouveaux paquets** `.deb` (Debian, Ubuntu) et `.rpm` (Fedora).
- **`ctl` scriptable** : sortie JSON pour toutes les commandes (Stream
  Deck, macros), complétion du shell et page de manuel.

Concerne tout le monde ; les nouveautés audio et paquets ne concernent que
Linux.

### À faire après la mise à jour
- **Tous** : quitter OpenHeadset Control (menu de l'icône > Quitter) et le
  relancer, pour avoir les nouveaux boutons (« Enregistrer l'état actuel
  comme scène », « Reconnecter le casque », export et import des réglages).
- **Flatpak avec le widget Plasma** : le widget n'est pas dans le
  Flatpak ; le mettre à jour depuis l'archive Linux
  (`kpackagetool6 --type Plasma/Applet --upgrade …/plasma/org.openheadset.control.plasmoid`)
  pour avoir le bouton « Reconnecter ».
- **Passage au `.deb` ou au `.rpm`** (nouveaux) : désinstaller d'abord
  l'installation par script (`./installer-linux.sh --desinstaller`) ou le
  Flatpak ; une seule méthode par PC. Les réglages sont gardés.
- **zsh** (installation par l'archive) : ajouter
  `${XDG_DATA_HOME:-$HOME/.local/share}/zsh/site-functions` à `fpath` avant
  `compinit` pour la complétion de `ctl` (bash et fish : rien à faire).
- **Scripts qui appellent `ctl`** : `ctl etat --json` est inchangé ;
  toutes les autres sous-commandes acceptent maintenant `--json`.

### Confort et audio Linux (jalon 0.10)
- **Enregistrer l'état actuel comme scène** (PR #39) : bouton de la page
  Scènes (WinUI, KDE) et `ctl scene-enregistrer <nom> [--remplacer]`.
  Seuls les réglages relus sont écrits ; l'égaliseur devient un
  préréglage du même nom. Rien n'est envoyé au casque.
- **Exporter et importer mes réglages** (PR #40) : un fichier JSON
  versionné (scènes, préréglages, raccourcis, panneau rapide, thème ;
  batterie seulement sur demande, jamais le profil auditif), dans les
  Paramètres et par `ctl reglages exporter|importer [--simulation]`.
  Tout est validé avant d'écrire ; les fichiers remplacés sont gardés en
  `.ancien` ; un export n'écrase jamais un fichier.
- **Diagnostic audio PipeWire** dans la page « Connexion et audio » du
  client KDE (PR #41) : sortie par défaut, profil Bluetooth et codec du
  casque piloté, lus par `pw-dump`, en lecture seule. Le Flatpak reçoit
  l'accès au socket PipeWire (lecture dans le Flatpak pas encore essayée).
- **Reconnecter le casque** (PR #42) par le Bluetooth du système :
  BlueZ (`Device1.Connect`) sous Linux, paramètres Bluetooth ouverts sous
  Windows ; dans l'Accueil hors connexion, le menu de l'icône, le widget
  Plasma et `ctl reconnecter`. Demande suivie, aucune trame GAIA ; refus
  sans casque mémorisé.

### Corrections (relecture de la version)
- Reconnexion d'un casque déjà connecté : « déjà dans cet état » au lieu
  d'un faux échec (BlueZ répond « In Progress » à `Connect`).
- Scènes : le mode audio (égaliseur, Speech Clarity) est relu avant
  d'être choisi ; déjà en place, rien n'est écrit. Le casque refuse un
  mode déjà sélectionné (`0983`, code 80), ce qui arrêtait toute scène
  avec `son = egaliseur` quand l'égaliseur était déjà actif (« Écoute »
  comprise).
- Le résultat d'une scène (`Done`) part après la relecture de l'état,
  comme celui des autres réglages : un client qui relit l'état à ce
  moment voit déjà la scène.
- Export vers un fichier existant : message clair en français, au lieu
  d'une erreur système anglaise répétée.
- Essais de `ctl` sur bus privé : configuration sans dossiers
  d'activation, qui ne peut plus démarrer un service installé sur le poste.
- Publications : fichiers `.sha256` au format de `sha256sum -c`
  (empreinte et nom du fichier).


### `ctl`
- Complétion du shell (`ctl completions bash|zsh|fish|powershell|elvish`)
  et page de manuel (`ctl man`), sans casque ni service. L'archive Linux
  les contient ; `installer-linux.sh` les installe dans les dossiers de
  l'utilisateur, sans sudo.
- Option globale `--json` : un seul objet JSON (version 1) sur la sortie
  standard pour chaque sous-commande, y compris en échec ; messages
  humains sur la sortie d'erreur. Réglages : `ok`, état relu, résultat du
  service, `erreur` ; valeurs non relues à `null`. `ctl etat --json`
  reste identique octet pour octet. Aucune commande ni écriture
  supplémentaire vers le casque. Exemples pour scripts et Stream Deck dans
  le README.

### Paquets
- Paquets `.deb` (Debian 13, Ubuntu 26.04) et `.rpm` (Fedora 43 et 44)
  du client KDE, du service et de `ctl`, avec le widget Plasma,
  l'activation D-Bus, l'unité systemd utilisateur et la fiche AppStream.
  Joints aux publications avec leur empreinte SHA-256 ; construction,
  installation et désinstallation vérifiées en CI dans un conteneur
  propre. Aucun script n'active de service ni ne touche au dossier
  personnel. Sur Bazzite, le Flatpak reste la voie prévue.

### Qualité
- Fuzzing (`cargo-fuzz`) du décodeur de trames, du décodage en flux, du
  parseur SDP et des lectures typées, sur un corpus tiré des tests
  publics : une minute par cible sur chaque PR, dix minutes chaque
  semaine. Aucun plantage trouvé (32 millions de cas en local).

## v0.9.1 — 22/10/2026

### En bref
Version pour KDE Plasma :
- **Panneau rapide** au clic gauche sur l'icône, comme sous Windows :
  batterie, réduction de bruit, curseur ANC ↔ transparence, anti-vent,
  profil, scènes.
- **Widget Plasma plus complet** : suivi de tête, profil personnalisé,
  scènes, et le résultat de chaque réglage affiché.
- **Casque introuvable** : la raison s'affiche (aucun casque connecté,
  profil Bluetooth déjà pris…), et `ctl` répond en quelques secondes au
  lieu de 15.

Windows : seul ce dernier point change.

### À faire après la mise à jour
- **KDE** : quitter le client (menu de l'icône > Quitter) et le relancer :
  l'icône de la zone de notification est réécrite. Choisir le contenu du
  nouveau panneau rapide (clic gauche sur l'icône) dans la page Scènes.
- **Widget Plasma** : la nouvelle version (suivi de tête, profil, scènes)
  s'affiche après une nouvelle ouverture de session, ou avec
  `systemctl --user restart plasma-plasmashell`.

### KDE
- Panneau rapide au clic gauche sur l'icône de la zone de notification,
  comme sous Windows : batterie, contrôle du bruit, curseur ANC ↔
  transparence, anti-vent, profil personnalisé, quatre scènes au plus. Le
  contenu se choisit dans la page Scènes (même fichier `panneau.txt` que
  WinUI). La fenêtre s'ouvre depuis le panneau ou le menu de l'icône.
  Sous Wayland, KWin place le panneau (le client ne choisit pas sa
  position).
- Widget Plasma enrichi : suivi de tête, profil personnalisé, scènes du
  panneau rapide ; chaque réglage passe par une demande suivie (`Submit`)
  et le widget affiche son résultat relu (« appliqué et relu », refus…).
- API D-Bus : méthode `Scenes()` (scènes et celles du panneau rapide).

### Dépendances
- zbus 6 (au lieu de 5) pour le client D-Bus, le service Linux et le
  client KDE : zbus 6 n'a plus d'API bloquante, chaque appel passe par
  `zbus::block_on`.
- Icône de la zone de notification KDE écrite directement sur zbus 6
  (StatusNotifierItem et menu DBusMenu, d'après les spécifications
  freedesktop) au lieu de `ksni` : une seule version de zbus dans le client
  KDE. Elle se réinscrit si Plasma redémarre.

### Service et ligne de commande
- Événement `NotFound(raison)` à chaque recherche ratée du casque (aucun
  casque GAIA connecté, plusieurs sans casque mémorisé, profil Bluetooth
  déjà pris…) ; la raison s'affiche comme incident jusqu'à la connexion.
- `ctl` sans casque s'arrête dès la fin de la recherche en cours (quelques
  secondes au lieu de 15) avec cette raison, sans rien envoyer (code 1).

## v0.9.0 — 22/10/2026

### En bref
Version de fiabilité et de sécurité, après une relecture complète :
- **Chaque réglage dit exactement ce qui s'est passé** : appliqué et
  relu, déjà en place, refusé, ou inconnu après une coupure ; plus de
  réglage présenté comme fait alors qu'il ne l'est pas.
- **Le casque est retrouvé même renommé**, et jamais confondu avec un
  autre appareil.
- **Protection** : les réglages ne sont envoyés qu'à un MOMENTUM 5 en
  micrologiciel 6.21.5 (le seul vérifié) ; sinon, lecture seule.
- **Installateurs sûrs** : tout est vérifié avant de remplacer la version
  en place, qui est remise en cas d'échec.
- **Nouveau** : Flatpak (idéal sur Bazzite) et widget Plasma.

### À faire après la mise à jour
- **Bazzite** : le Flatpak (nouveau) devient la méthode conseillée. Pour y
  passer, désinstaller d'abord l'installation par script
  (`./installer-linux.sh --desinstaller`, nouveau aussi) : un seul service
  à la fois. Le Flatpak range ses réglages ailleurs
  (`~/.var/app/org.openheadset.Control/`) : scènes et raccourcis ne sont
  pas repris automatiquement.
- **Widget Plasma** (nouveau) : l'ajouter au panneau ou au bureau par
  « Ajouter des composants graphiques » > OpenHeadset Control.
- **Scripts qui appellent `ctl`** : codes de sortie distincts (0 confirmé,
  1 refusé ou annulé, 2 non appliqué, 3 résultat inconnu) ; vérifier les
  scripts qui ne testaient que 0 ou 1.
- **Autre micrologiciel que 6.21.5** : le casque passe en lecture seule
  (raison affichée dans le bandeau). C'est voulu : signaler le
  micrologiciel par une issue « Compatibilité ».

### Consolidation (revue du 21/10/2026)
- Suivi des constats F01 à F14 dans `docs/historique/CONSOLIDATION.md`.
- F02 : un casque connecté mais pas encore identifié refuse toute écriture
  (avant, `Headset::new` les autorisait jusqu'à `identify`). Les tests
  obtiennent un casque validé par un constructeur réservé
  (fonctionnalité `essais`, absente des binaires livrés).
- F01, F03, F06, F07 : **demandes suivies**. Chaque commande reçoit un
  numéro (`Submit` sur D-Bus, `Request::Submit` sur le canal Windows) et
  se termine par un seul `Event::Done` : appliquée et relue, déjà dans cet
  état, acquittée, refusée, non appliquée, annulée sans envoi, ou résultat
  inconnu après une coupure (jamais renvoyée). Chaque connexion au casque a
  un numéro ; une demande faite pour une connexion précédente n'est pas
  envoyée, et le `Snapshot` oublie les données de l'ancienne connexion.
  `ctl` n'attend plus que le résultat de sa demande ; WinUI et le client KDE
  montrent un refus immédiat au lieu d'attendre (KDE ne le prend plus pour
  une panne du service). L'ancienne méthode `Command` reste disponible.
  Essayé sur le M5 le 22/10/2026 sous Bazzite et Windows.
- F10 (en partie) : le nom du casque ne va plus dans les messages `info`.
- F04 : le casque est retrouvé **sans dépendre de son nom** (qui peut être
  changé) : parmi les appareils connectés qui annoncent GAIA, le casque
  mémorisé (`casque.txt`, empreinte sans l'adresse), sinon le seul
  candidat, sinon le seul au nom « MOMENTUM » ou « Sennheiser » ; plusieurs
  candidats indistincts : aucun n'est pris au hasard. Sous Windows, seuls
  les appareils connectés sont interrogés (la recherche ne réveille plus
  les autres). Même règle pour `ctl` sans service ; `--device` reste un
  choix explicite.
- F05 : une action multipoint (connecter, déconnecter) vise l'appareil par
  un **identifiant opaque** (empreinte de son adresse, qui reste dans le
  service), même si la liste change d'ordre ou si deux appareils portent
  le même nom ; la confirmation de déconnexion reste liée à l'appareil
  choisi. L'ancienne forme (position et nom) est refusée si le nom n'est
  pas unique.
- F09 : une publication n'est rendue publique qu'une fois **tous** ses
  paquets construits et testés (Windows, Linux, Flatpak) : brouillon,
  vérification des 6 fichiers, puis publication ; l'étiquette doit
  correspondre à la version de `Cargo.toml`.
- F08 : installateurs préparés et récupérables. Windows : tout est vérifié
  et copié à part avant d'arrêter l'application ; sans Windows App
  Runtime 2 ou avec une archive incomplète, rien n'est changé ; la version
  remplacée est gardée et remise si l'interface ne démarre pas. Linux :
  fichier manquant = arrêt avant tout changement ; binaires remplacés
  gardés et remis en cas d'échec ; `--desinstaller`.
- F10 : journaux ordinaires sans nom de casque ni adresse ; les contenus
  de trame de plus de 3 octets sont masqués en `warn` et `debug` ; les
  trames brutes ne vont qu'au niveau `trace`, à activer volontairement.
- F12 : documentation alignée sur l'état réel (feuille de route datée avec
  jalons et critères, essais Linux datés).
- Outillage : version de Rust figée (`rust-toolchain.toml`, 1.99.0) ;
  versions minimales déclarées et vérifiées par la CI (1.89, WinUI 1.95) ;
  audit des dépendances (`cargo-deny` : failles RustSec, licences,
  provenance) ; Dependabot mensuel, mises à jour regroupées.
- F11 : une ancienne fréquence d'échantillonnage n'est plus présentée
  après un changement de codec ; les fréquences de l'égaliseur sont
  documentées comme constante du profil M5.
- F14 : écritures de fichiers partagés sans nom temporaire commun ;
  préréglages relus juste avant chaque modification (un préréglage ajouté
  par l'autre interface n'est plus perdu).
- F13 (en partie) : la CI lance réellement le client KDE (mode
  démonstration, sans écran) et vérifie que le QML se charge sans erreur.
- `docs/PARITE.md` : fonctions de chaque interface (WinUI, client KDE,
  `ctl`, widget) après le retrait de Slint, avec ce qui reste à faire.
- F13 : `ctl` a des codes de sortie distincts (0 confirmé, 1 refusé ou
  annulé, 2 non appliqué, 3 résultat inconnu) ; son attente et le service
  à deux clients simultanés sont testés sans casque ; la CI lance aussi
  WinUI (runtime installé) en mode démonstration.
- F14 : raccourcis et contenu du panneau rapide ne sont plus écrasés s'ils
  ont été modifiés ailleurs depuis leur lecture (relus et signalés).
- Client KDE : le thème **clair ou sombre** s'applique aussi sous Plasma,
  même si Plasma est dans l'autre (jeu de couleurs Breeze pour
  l'application seule).

### Widget Plasma
- `plasma/org.openheadset.control.plasmoid` : widget Plasma 6 en QML,
  client de l'API D-Bus du service : batterie, mode de réduction de bruit,
  curseur ANC ↔ transparence, anti-vent, audio spatial, ouverture de la
  fenêtre. Ne démarre pas le service de lui-même. Installé par
  `installer-linux.sh`, livré dans l'archive Linux.
- Test de contrat : les commandes JSON écrites par le widget sont lues par
  `momentum_client::Command`.
- Essayé sur Bazzite 44 (Plasma 6.7) avec le M5 : état lu, anti-vent
  inversé puis remis par le même appel `Command` (relu).

### Sécurité du protocole
- Écritures réservées au MOMENTUM 5 **en micrologiciel 6.21.5**, le seul
  sur lequel elles ont été vérifiées : à la connexion, le micrologiciel
  (`1201`) est lu après le modèle ; un autre micrologiciel, ou un
  micrologiciel illisible, met le service et `ctl` en lecture seule, avec
  la raison dans le bandeau (« micrologiciel 6.22.0 non validé »).
  `DeviceError::ModelNotValidated` devient `WritesBlocked`.
- Essayé sur le M5 (6.21.5) le 21/10/2026 : écritures toujours permises
  (anti-vent inversé puis remis, relu).

### Contributions
- `CONTRIBUTING.md` : règles du projet (rien d'inventé, lecture seule par
  défaut, données personnelles), environnement, vérifications avant une PR.
- Modèles d'issue (bogue, compatibilité, idée) et de PR.
- README : tableau des modèles et micrologiciels testés.

### Flatpak (Linux)
- Paquet Flatpak `org.openheadset.Control` (environnement KDE 6.11 de
  Flathub) : client KDE, service lancé par activation D-Bus, `ctl`.
  Construit par la CI (`.github/workflows/flatpak.yml`) et joint aux
  publications. Manifeste : `packaging/flatpak/`.
- Fiche AppStream (`org.openheadset.Control.metainfo.xml`) pour Discover.
- Client KDE dans le bac à sable : fichier .desktop à l'identifiant de
  l'application, lancement à l'ouverture de session par le portail
  `Background`, bouton « Modifier dans KDE… » masqué.

## v0.8.0 — 21/10/2026

### En bref
Première version publique, avec de nouvelles interfaces natives :
- **Windows** : nouvelle interface WinUI 3 (style Windows 11), qui
  remplace l'ancienne icône.
- **Linux** : nouveau client KDE Plasma (Qt 6 / Kirigami).
- **Un service** tient seul la connexion au casque ; interfaces et `ctl`
  passent par lui, donc plus de conflit entre programmes.
- Toutes les fonctions de l'ancienne icône sont reprises : égaliseur,
  scènes, raccourcis, historique de la batterie, mode démonstration.

### À faire après la mise à jour
- **Windows** : installer le Windows App Runtime 2 si `installer.ps1` le
  signale (la nouvelle interface WinUI 3 en a besoin). L'ancienne icône
  Slint est retirée automatiquement, démarrage avec Windows compris ;
  l'option `-Interface` de `installer.ps1` n'existe plus.
- **Linux** : l'ancienne icône Slint (`momentum-tray`) et son démarrage
  automatique sont retirés par `installer-linux.sh` ; lancer « OpenHeadset
  Control » (client KDE) depuis le menu, puis activer « Lancer à
  l'ouverture de session » dans son menu si souhaité.

### Retrait de l'icône Slint (étape 4 de docs/ARCHITECTURE.md)
- `momentum-tray` (icône et fenêtre Slint) est retiré : WinUI 3 sous
  Windows et le client KDE en reprennent toutes les fonctions, en clients
  du service. Plus de dépendance à Slint ni à GTK.
- `ctl` ne passe plus que par le service (ou se connecte lui-même sans
  service) ; le canal texte de l'icône (`ipc`, `ipc_server`) est retiré,
  seul le JSON d'état de `ctl etat --json` reste (`momentum_core::json`,
  format inchangé).
- `installer.ps1` n'a plus d'option `-Interface` ; il retire l'ancienne
  icône (`momentum-tray.exe`, entrée de démarrage `momentum-ctl-win`).
  `installer-linux.sh` retire aussi `momentum-tray`, son entrée de menu et
  son démarrage automatique.

### Fonctions reprises de l'icône Slint (WinUI 3 et client KDE)
- Volume des invites et nom du casque ; export du profil ; export et
  import de courbes d'égaliseur ; comparaison A/B.
- Menu complet de l'icône (mode, curseur en 5 crans, anti-vent, audio
  spatial, Speech Clarity, profil, réglages du casque, scènes, démarrage),
  construit par `momentum_core::tray_menu` pour les deux interfaces.
- Éditeur des raccourcis globaux (scènes comprises) ; sous KDE, les
  scènes sont aussi enregistrées auprès de KGlobalAccel.
- Batterie : export CSV et effacement confirmé de l'historique
  (`Command::ClearBatteryHistory`, traité par le service).
- Page « Connexion et audio » : heure des dernières lectures et, sous
  Windows, vérification de la sortie audio du système (lecture seule).
- Panneau rapide (Windows) : contenu choisi dans les Paramètres
  (`panneau.txt`), bascule du profil, boutons de scènes.
- Éditeur de scènes dans la fenêtre (`momentum_core::scene_editor` :
  créer, dupliquer, renommer, déplacer, supprimer ; un renommage suit dans
  `raccourcis.txt` et `panneau.txt`).
- Thème clair ou sombre (`apparence.txt`) ; sans choix, celui du système.
  Sous KDE, appliqué avec Qt 6.8 ou plus récent.
- Mode démonstration `--demo` (`momentum_client::demo`) : casque simulé,
  sans service ni Bluetooth, bandeau permanent.
- Essayé le 21/10/2026 : volume des invites (77 → 50 → 77) et A/B sur le
  M5, valeurs remises ; menu de l'icône (anti-vent) sous Windows et KDE ;
  éditeur de raccourcis, export et effacement de la batterie, éditeur de
  scènes (fichiers sauvegardés puis remis) ; captures des autres pages.

### Service et API (étape 1 de docs/ARCHITECTURE.md, Linux)
- `momentum-daemon` : service sans fenêtre, seul propriétaire de la
  connexion ; historique de la batterie et notifications ; API D-Bus
  `org.openheadset.Control1` (commande et état en JSON, signal `Event`,
  propriétés `Connected`, `Battery`, `Name`).
- `momentum-client` : messages `Command`, `Event`, `Snapshot` (sérialisés en
  JSON ; types d'état de `momentum-core` sérialisables) et client D-Bus
  (`zbus` 5.19, API bloquante).
- `ctl` (Linux) passe par le service s'il tourne, et le lance au besoin
  (activation D-Bus) ; installé avec l'unité systemd utilisateur par
  `installer-linux.sh`. Essayé sur le M5 le 20/10/2026 : lecture, et
  écriture (anti-vent coupé puis remis par `ctl`, relu par le service).

### Installation et publication (étape 5)
- `installer.ps1` : interface WinUI 3 (WinUI, service et `ctl`, démarrage
  caché à l'ouverture de session) ; avertit si le Windows App Runtime 2
  manque ; `-Desinstaller` retire tout.
- `installer-linux.sh` : fonctionne aussi depuis une archive publiée
  (binaires et `assets` à côté du script).
- Publication : archives `openheadset-control-vX.Y.Z-windows-x86_64.zip`
  (WinUI, service, ctl, probe) et
  `openheadset-control-vX.Y.Z-linux-x86_64.tar.gz` (client KDE, service,
  ctl), avec leur empreinte SHA-256.

### Client WinUI 3 (Windows)
- `momentum-winui` : client du service en WinUI 3 natif, écrit en Rust
  avec `windows-reactor` 0.100 (Microsoft). NavigationView, fond Mica,
  thème du système, contrôles Fluent (RadioButtons, ToggleSwitch, InfoBar,
  ComboBox) ; pages Accueil (batterie, réduction de bruit, fonctions
  rapides, appareils appairés), Égaliseur (mode audio, 8 bandes,
  préréglages), Paramètres, À propos. Confirmation avant de couper le
  Multipoint ou de déconnecter un appareil.
- Logo intégré à l'exécutable (même `assets/logo/embed_logo.rs` que
  l'icône Slint).
- Intégration au bureau : icône de la zone de notification (logo teinté
  selon le mode, infobulle, menu : ouvrir, contrôle du bruit, quitter),
  fermer la fenêtre la cache, une seule instance (un deuxième lancement
  montre la fenêtre), raccourcis globaux de `raccourcis.txt` (partagé avec
  l'icône Slint), lancement à l'ouverture de session (Paramètres,
  démarrage caché `--cache`), `momentum-daemon.exe` lancé s'il ne tourne
  pas. `windows-reactor` ne gère ni la fermeture ni le masquage : la
  fenêtre WinUI est sous-classée en Win32 (`desktop.rs`).
- Pages Scènes (liste de `scenes.txt`, application par le service avec
  compte rendu, « Modifier scenes.txt »), Batterie (courbe tenue par le
  service sur 24 h, 7 ou 30 jours, estimation, détails) et « Copier le
  diagnostic » (À propos), comme le client KDE.
- Panneau rapide au clic gauche sur l'icône : petite fenêtre WinUI
  (batterie, mode de bruit, curseur ANC ↔ transparence, anti-vent, « Ouvrir
  OpenHeadset Control »), placée près de l'icône (`ui::panel_position`),
  hors de la barre des tâches, fermée quand elle perd le focus ; client du
  service avec les mêmes garde-fous. `--panneau` l'ouvre au lancement.
- `battery_log::chart_polylines` : courbe réduite en lignes brisées pour
  les interfaces qui dessinent des segments ; `system::os_version` déplacé
  de l'icône Slint vers `momentum-service`.
- Essayé le 21/10/2026 sur le M5 en lecture : pages affichées avec l'état
  réel, aucune écriture à l'ouverture (état et égaliseur relus).

### Service sous Windows
- `momentum-daemon` tourne aussi sous Windows, sans console : canal nommé
  de l'utilisateur (`openheadset-control-<SID>`), protocole JSON
  `momentum_client::wire` (état, événements numérotés, commandes), journal
  `momentum-daemon.log`.
- `momentum_client::Client` : même client sous Linux (D-Bus) et Windows
  (canal nommé) ; `ctl` passe par le service sous Windows aussi.
- Service restructuré : partie commune (état, commandes, batterie,
  notifications) et un transport par système.
- Essayé le 21/10/2026 sur le M5 (Windows 11) : `ctl etat` et
  `ctl connexions` par le service ; service Linux réinstallé et relu.

### Client KDE : pages et intégration (Linux)
- Accueil : appareils appairés au casque, avec connecter / déconnecter
  (confirmation avant de déconnecter ; aucun bouton pour ce PC ni en
  lecture seule).
- Pages Scènes (application avec relecture et compte rendu, `scenes.txt`
  ouvert dans l'éditeur) et Batterie (courbe sur 24 h, 7 ou 30 jours,
  estimation, tenue par le service).
- À propos : « Copier le diagnostic » (expurgé : adresses, noms d'appareils,
  dossier personnel).
- Lancement à l'ouverture de session (`~/.config/autostart`, démarrage
  caché `--cache`) et instance unique par D-Bus.
- `momentum_core::viewmodel::connection_row` et
  `diagnostic::os_release_name` partagés avec l'icône Slint.
- Essayé sur Plasma 6 le 21/10/2026 : accueil et appareils, deuxième
  lancement, démarrage caché.

### Client KDE, étape 2 de docs/ARCHITECTURE.md (Linux)
- `momentum-kirigami` est client du service `momentum-daemon` : il ne tient
  plus la connexion au casque, démarre le service au besoin et se
  reconnecte s'il redémarre. `ctl` et la fenêtre fonctionnent ensemble.
- Icône de la zone de notification KDE (StatusNotifierItem, `ksni` 0.3.7) :
  logo teinté selon le mode, infobulle, menu (ouvrir, contrôle du bruit,
  quitter). Fermer la fenêtre la cache.
- Raccourcis globaux KDE (KGlobalAccel) : Ctrl+Alt+N, Ctrl+Alt+P,
  Ctrl+Alt+M, modifiables dans Configuration du système > Raccourcis.
- `momentum_core::hotkeys::profile_toggle` : règle du raccourci « profil »
  commune à Slint et Kirigami.
- Essayé sur Plasma 6 (Bazzite) le 21/10/2026 : état lu par le service,
  icône enregistrée, raccourcis déclarés, fenêtre cachée puis rouverte par
  Ctrl+Alt+M.

### Logo sous Windows
- Le logo est intégré à `momentum-tray.exe` (Explorateur, menu Démarrer,
  barre des tâches, Alt+Tab) et affiché dans l'en-tête des notifications.
- L'icône de la zone de notification reprend le logo : casque blanc sur un
  carré arrondi dont la couleur suit le mode (bleu réduction, turquoise
  adaptatif, orange transparence, ardoise arrêt, gris translucide sans
  casque). Même dessin pour l'icône Slint sous Linux.
- `installer.ps1` ajoute « OpenHeadset Control » au menu Démarrer (retiré
  par `-Desinstaller`).

### Client KDE (Qt 6 / Kirigami)
- `momentum-kirigami` : client natif KDE pour Linux (style Breeze, suit le
  thème Plasma, tiroir de navigation). Accueil (casque, batterie,
  micrologiciel, modes de bruit, curseur ANC ↔ transparence, anti-vent,
  Multipoint avec confirmation, audio spatial, suivi de tête, commandes
  tactiles, Smart Pause), Égaliseur (mode audio, 8 bandes lues sur le
  casque, basses, préréglages), Paramètres, À propos. Même worker et mêmes
  modèles de vue que l'icône ; un réglage n'apparaît qu'une fois relu.
  Essayé sur le M5 le 20/10/2026 (Bazzite 44, Wayland).

### Logo et intégration Linux
- Logo d'OpenHeadset Control (`assets/logo/openheadset.svg`), utilisé pour la
  fenêtre Slint (barre de titre, barre des tâches) et le client Kirigami.
- `scripts/installer-linux.sh` : binaires, logo (SVG et PNG de 16 à 256 px)
  et entrées de menu pour l'utilisateur, sans sudo.
- Client Kirigami : nom d'application, fichier .desktop et icône transmis à
  Qt (petite cale C++) ; sous Wayland, Qt envoyait « aucune icône » et la
  barre des tâches de Plasma affichait une icône vide.
- `docs/ARCHITECTURE.md` : direction choisie (service unique, interfaces
  natives clientes, tout en Rust) et étapes.
- CI Linux : compilation du client Kirigami (Qt 6) et archive des binaires.

## v0.7.0 — 20/10/2026

### Interface OpenHeadset Control
- Correction : le premier geste sur un curseur (ANC ↔ transparence,
  bandes de l'égaliseur, volume des invites) ne faisait que donner le focus
  et n'envoyait rien au casque. Le curseur ANC ↔ transparence est toujours
  affiché (le casque passe en Personnalisé dès qu'on le règle). Validé sur
  le M5 sous Windows le 20/10/2026.
- Nouvelle fenêtre (même fonctions, même lien avec le casque) : thème bleu
  nuit et thème clair, cartes, icônes vectorielles originales, illustration
  du casque, animations courtes. Navigation en cinq sections : Accueil,
  Appareil, Égaliseur, Commandes, Paramètres.
- Disposition adaptative selon la largeur réelle : barre latérale, rail
  d'icônes ou navigation en bas ; tableau de bord sur deux colonnes ou une.
- État « envoi au casque » : un réglage n'apparaît appliqué qu'une fois
  relu sur le casque (attente visible sur l'interrupteur ou la tuile).
- Carte du casque : modèle, micrologiciel et révision lus (jamais le numéro
  de série) ; batterie en pourcentage.
- `--demo` (données simulées, clairement signalées) et `--capture <dossier>`
  (rendus PNG à plusieurs tailles).
- Libellés système neutres (« Paramètres de son de Windows/Linux »).


### Journal
- Correction : les lignes du worker (connexion, perte, refus) manquaient au
  journal depuis la réorganisation en espace de travail.
- L'icône note son arrêt : « arrêt demandé : menu Quitter » puis « arrêt
  de momentum-tray », ou un avertissement si la boucle d'événements se
  termine sans « Quitter ». Un plantage est écrit dans le journal avant
  l'arrêt (sinon invisible en release). Un arrêt forcé de l'extérieur ne
  laisse pas de ligne : son absence le signale.

### Organisation du dépôt
- Espace de travail Cargo : `crates/momentum-core` (protocole, casque,
  modèles d'affichage), `crates/momentum-service` (worker, canal local,
  intégration système), `crates/momentum-cli` (`ctl`, `probe`) et
  `frontends/slint` (icône). Aucun changement de comportement ; les
  binaires gardent leur nom. `frontends/README.md` décrit comment ajouter
  une autre interface (WinUI, Kirigami, GTK…).

### Linux (étape 1)
- `ctl` compile et se connecte sous Linux par BlueZ : casque appairé et
  connecté annonçant l'UUID GAIA du M5, profil client BlueZ ou canal imposé
  (`--canal`). Données dans `~/.local/share/momentum-ctl-win`.
- Validé en lecture le 20/10/2026 sur Bazzite 44 (KDE) : `ctl etat` lit
  tout l'état sans canal imposé ; la lecture audio continue pendant et
  après. Aucun réglage écrit sous Linux pour l'instant.
- Étape 2 : l'icône `momentum-tray` tourne sous Linux (KDE Plasma,
  Wayland). Icône StatusNotifierItem par GTK, menu, infobulle et fenêtre
  identiques à Windows ; notifications par D-Bus ; lancement à l'ouverture
  de session (`~/.config/autostart`). Validé en lecture le 20/10/2026 sur
  Bazzite 44 (connexion BlueZ, état affiché, son non interrompu). Pas encore
  sous Linux : panneau rapide (clic gauche), raccourcis globaux, lecture
  des sorties audio, canal local pour `ctl`.
- CI : job Ubuntu (clippy, tests, binaire `ctl` Linux en artefact).
- Guide d'essai : `docs/LINUX.md` (dual boot, lecture seule d'abord).

## v0.6.1 — 12/10/2026

### Corrections
- Sélection du profil personnalisé : le mode audio est relu (`0804`) juste
  avant l'écriture. S'il est déjà sur le profil, rien n'est écrit (le casque
  refusait le `0803` redondant par `0983 [80]`), et le résultat le dit
  (« déjà sélectionné à la lecture ») au lieu d'annoncer une écriture. Une
  notification reçue pendant cette lecture (mode, profil, spatial réactivé)
  l'annule : l'écriture normale part alors. Le cache de l'application n'est
  jamais utilisé pour cette décision.
- Refus de `0803` : erreur dédiée avec le code brut et son sens propre à
  cette commande d'après l'app officielle (80 déjà sélectionné, 81 non
  configuré, 82 non pris en charge, 83 erreur générique ; seul 80 observé).
  Un refus n'est jamais converti en succès.
- Réponses de la sélection validées strictement (`2001 [02]`, `3605 [00|01]`,
  `0804 [00, mode]`).

### Limites
- Garde vérifiée sans casque (trames synthétiques) ; pas encore observée
  sur le MOMENTUM 5.

### Installation
Décompresser l'archive, puis lancer `installer.ps1` (clic droit > Exécuter
avec PowerShell ; si Windows bloque les scripts :
`powershell -ExecutionPolicy Bypass -File installer.ps1`). Les fichiers de
l'utilisateur sont conservés.

## v0.6.0 — 12/10/2026

### Ajouts
- Page **Connexion et audio** (lecture seule) : explique les cas « casque
  connecté, mais pas de son ». Elle sépare trois sources, chacune avec son
  heure de lecture :
  - le pilotage du casque (état brut de ce PC dans la liste du casque,
    autres appareils connectés) ;
  - la sortie audio de Windows (sortie par défaut, liaison Bluetooth ou USB,
    stéréo ou mains libres, format de mixage, volume et muet) ;
  - le flux rapporté par le casque (codec, fréquence).
  Constats : son envoyé vers une autre sortie, muet ou volume à 0, profil
  mains libres, aucune sortie audio active vers le casque, pas de lecture,
  Multipoint. Bouton vers les paramètres de son de Windows ; rien n'est
  changé automatiquement, aucune commande nouvelle n'est envoyée au casque.
- Page **Scènes** : créer, renommer, dupliquer, supprimer et réordonner les
  scènes sans modifier `scenes.txt` à la main ; aperçu des étapes et
  vérification des règles avant l'enregistrement. Enregistrer n'envoie rien
  au casque ; « Appliquer au casque » est une action séparée. L'ancien
  fichier est gardé dans `scenes.txt.bak` ; un fichier qui contient des
  erreurs, ou modifié à la main pendant l'édition, n'est pas écrasé. Les
  raccourcis et le panneau suivent un renommage ou une suppression.
- **Panneau rapide** au choix (fichier `panneau.txt`) : contrôle du bruit,
  curseur, profil personnalisé, et jusqu'à 4 scènes choisies.

### Corrections
- Diagnostic : lectures présentées en listes (« lues : … ; non lues : … »)
  au lieu de « langue lu ».

### Essais d'usage (12/10/2026, version de test sur le PC)
- Bouton « Copier » du diagnostic : texte collé dans le Bloc-notes, sans
  nom de casque ni adresse.
- Raccourcis : ouvrir la fenêtre, mode de bruit suivant (trois appuis,
  retour au mode de départ), profil personnalisé / égaliseur (aller-retour),
  modification d'un raccourci puis retour à la valeur d'origine. Casque
  relu ensuite : état de départ retrouvé.

### Installation
Décompresser l'archive, puis lancer `installer.ps1` (clic droit > Exécuter
avec PowerShell ; si Windows bloque les scripts :
`powershell -ExecutionPolicy Bypass -File installer.ps1`). Il arrête l'icône
en cours, la remplace et la relance. Les fichiers de l'utilisateur sont
conservés.

## v0.5.2 — 11/10/2026

### Corrections (essai d'usage réel)
- Panneau rapide : **Échap** le ferme dès l'ouverture (le clavier n'allait
  pas au panneau tant qu'on n'avait pas cliqué dedans).
- Panneau rapide : un clic sur l'icône le ferme sans le rouvrir aussitôt
  (le clic passe d'abord par la barre des tâches, ce qui fermait le
  panneau ; l'icône le rouvrait ensuite).
- Vérifié sur le PC par un vrai clic sur l'icône : ouverture, Échap, clic
  sur l'icône, clic ailleurs.

### Installation
Décompresser l'archive, puis lancer `installer.ps1` (clic droit > Exécuter
avec PowerShell ; si Windows bloque les scripts :
`powershell -ExecutionPolicy Bypass -File installer.ps1`). Il arrête l'icône
en cours, la remplace et la relance. Les fichiers de l'utilisateur sont
conservés.

## v0.5.1 — 10/10/2026

### Corrections (audit indépendant de la v0.5.0, sans casque)
- Égaliseur : dans un même lot de commandes, « remettre à plat » puis
  « restaurer la courbe » pouvait laisser le casque à plat (la restauration
  était comparée à un état périmé). `set_eq_band` et `set_eq_gains` tiennent
  maintenant l'état à jour à chaque bande acquittée, et le worker relit
  l'égaliseur avant une commande d'égaliseur qui suit une scène.
- Lot de commandes : deux actions distinctes (connexion de deux appareils,
  deux exports) ne se remplacent plus. Seules les valeurs absolues sont
  fusionnées, et jamais par-dessus un réglage dont elles dépendent (audio
  spatial et suivi de tête, mode de bruit et niveau).
- Connexions : l'appareil visé est retrouvé par son adresse (gardée en
  mémoire, jamais affichée), et non plus par sa position et son nom ; deux
  appareils du même nom restent distincts. Rien n'est envoyé si l'appareil
  est déjà dans l'état demandé.
- Diagnostic : le masquage des noms ne plante plus sur un texte dont la
  longueur change en minuscules (`İ`, `ẞ`).
- Tests : parcours du worker sur `MockTransport` (lot, scène puis courbe,
  bande refusée, délai dépassé, connexions) et tests de l'audit
  (`tests/audit_v050.rs`).

### Installation
Décompresser l'archive, puis lancer `installer.ps1` (clic droit > Exécuter
avec PowerShell) : il arrête l'icône en cours, la remplace et la relance.
Les fichiers de l'utilisateur sont conservés. Vérifier l'archive avec le
fichier `.sha256` publié (exécutables non signés).

## v0.5.0 — 10/10/2026

### Ajouts (validés sur le M5)
- `ctl suivi-tete on|off` : suivi de tête de Dolby Atmos (`3602`, relu par
  `3603`), refusé quand l'audio spatial est coupé, comme dans l'app.
- `ctl multipoint on|off` : Multipoint (`001D:0E00`, relu par `0495:1409`).
  Le couper ne garde qu'un appareil : depuis le PC, le casque a gardé le PC.
- Fenêtre (Accueil) : interrupteur « Suivi de tête » sous l'audio spatial
  (réglable seulement quand il est actif) et interrupteur « Multipoint »
  dans les appareils appairés, avec confirmation avant de le couper. Validés
  depuis la fenêtre sur le M5. `ctl etat --json` ajoute `suivi_tete`.

### Corrections
- Liste des connexions : un appareil connecté en lecture audio (état 3)
  s'affichait « non connecté ».
- La liste des connexions est relue 3 s après un changement (Multipoint,
  connexion ou déconnexion) : le casque ne notifie pas toujours la
  déconnexion d'un autre appareil.
- Ce PC est toujours affiché « Connecté (ce PC) » : l'état lu sur le casque
  pour lui (lien audio) varie d'une lecture à l'autre alors que la connexion
  de contrôle fonctionne.

### Recherche (étape 4)
- Sidetone : absent de l'app pour le M5, lecture seule.
- Suivi de tête : flux de position `368D` décodé en partie (lacet et
  tangage en degrés, hypothèse).
- Profil personnalisé : calculé par une bibliothèque propriétaire, piste
  arrêtée.
- USB (lecture seule) : composite `3542:1004` (audio USB, HID multimédia et
  téléphonie, HID générique non exploré) ; le contrôle par Bluetooth
  fonctionne câble branché.

### Limites connues
- Exécutables non signés : Windows SmartScreen peut demander une
  confirmation. Vérifier l'archive avec le fichier `.sha256` publié.
- Le suivi de tête n'est réglable qu'avec l'audio spatial actif, et l'audio
  spatial n'est pas disponible tant que le profil personnalisé est
  sélectionné (comme dans l'app).
- Couper le Multipoint ne garde qu'un appareil connecté : dans les deux
  essais (depuis l'app et depuis le PC), le casque a gardé le PC et
  déconnecté le téléphone ; la règle exacte n'est pas établie.
- Langue des invites et priorité du mode audio restent en lecture seule.

### Installation
Décompresser l'archive, puis lancer `installer.ps1` (clic droit > Exécuter
avec PowerShell) : il arrête l'icône en cours, la remplace et la relance.
Les fichiers de l'utilisateur sont conservés.

## v0.4.0 — 09/10/2026

### Ajouts
- **Scènes** : fichier `scenes.txt` (trois exemples créés au premier
  lancement), boutons dans l'Accueil, sous-menu « Scènes » de l'icône,
  `ctl scenes` et `ctl scene <nom>`. Uniquement des réglages déjà validés
  (mode audio, audio spatial, bruit, curseur, anti-vent, commandes tactiles,
  préréglage d'égaliseur, basses). Cohérence vérifiée à la lecture du
  fichier ; application une étape à la fois, arrêt à la première erreur et
  rapport de ce qui a été appliqué. Validé sur le M5 : « Travail » puis
  « Transport », depuis `ctl` et depuis la fenêtre, relus et revenus à
  l'état de départ.
- **Canal local `ctl` ↔ icône** : named pipe réservé à l'utilisateur
  courant, sans accès réseau, liste fermée de requêtes. `ctl etat`,
  `ctl etat --json` (JSON versionné, `null` pour une valeur non lue),
  `ctl scenes` et `ctl scene` fonctionnent pendant que l'icône tourne ; les
  autres sous-commandes le signalent au lieu d'échouer sur une connexion
  occupée.

- **Historique de la batterie** (page « Batterie ») : mesures déjà lues par
  l'icône, sans commande supplémentaire, gardées 30 jours sur le PC
  (`batterie.csv`) ; courbe sur 24 h, 7 ou 30 jours, interruptions et silences
  de plus de 30 min laissés vides ; estimation du temps restant seulement
  après une heure de décharge continue et 5 points perdus ; export CSV et
  effacement confirmé.
- **Diagnostic expurgé** (page « À propos ») : versions, modèle,
  micrologiciel, réglages lus ou non, incidents récents ; noms, adresses
  Bluetooth, chemins personnels retirés. Montré avant la copie.

- **Égaliseur** : saisie des 8 gains au clavier (dB, virgule décimale,
  bornes du casque vérifiées) ; export de la courbe dans Documents et import
  par la boîte « Ouvrir » de Windows (format texte versionné avec modèle,
  nombre de bandes, gains et basses ; refus d'un autre modèle) ; comparaison
  A/B des gains.
- **Raccourcis éditables** dans la page Réglages, y compris un raccourci par
  scène (`scene:Nom` dans `raccourcis.txt`) ; enregistrés et réactivés sans
  relancer l'icône.

- **Panneau rapide** au clic gauche sur l'icône (la fenêtre complète reste
  accessible par le panneau et le menu) : batterie, modes de bruit, curseur,
  profil personnalisé, scènes ; placé au-dessus ou au-dessous de l'icône dans
  la zone de travail de l'écran ; fermé par Échap ou dès qu'une autre fenêtre
  passe au premier plan. Option `--panneau` pour l'ouvrir au lancement.

### Fiabilité
- Le journal détaillé (`RUST_LOG=…=debug`) ne contient plus les adresses
  Bluetooth de l'identifiant du service RFCOMM.
- Une erreur pendant l'envoi d'une commande ou pendant l'attente de sa
  réponse abandonne désormais la session, comme un délai dépassé : les octets
  ont pu partir, et une réponse tardive serait prise pour celle de la
  commande suivante. Aucune écriture n'est renvoyée automatiquement ; l'icône
  se reconnecte et relit l'état. Tests synthétiques ajoutés (accusé tardif
  après un envoi en échec, connexion fermée pendant l'attente).

### Documentation
- Roadmap réorganisée : correspondance actuelle avec l'app, prochaines
  étapes proposées, historique daté des phases.
- Commentaires du protocole mis à jour (statuts périmés).

### Pas encore essayé sur le casque
- Gains saisis au clavier, import d'une courbe et comparaison A/B : même
  écriture bande par bande que l'égaliseur (validée), mais pas rejouée en
  mode égaliseur depuis ces nouveaux boutons.
- Clic réel sur l'icône de la barre système (le panneau a été essayé par
  l'option `--panneau`, même code).
- Bouton « Copier » du diagnostic.

### Limites connues
- Exécutables non signés : Windows SmartScreen peut demander une
  confirmation. Vérifier l'archive avec le fichier `.sha256` publié.
- `ctl` hors de `etat`, `scenes` et `scene`, ainsi que `probe`, demandent
  de quitter l'icône (une seule connexion GAIA à la fois).
- Langue des invites et priorité du mode audio restent en lecture seule.
- Dépôt privé : la publication n'est téléchargeable qu'avec un accès au
  dépôt.

### Installation
Décompresser l'archive, puis lancer `installer.ps1` (clic droit > Exécuter
avec PowerShell) : il arrête l'icône en cours, la remplace et la relance.
Les fichiers de l'utilisateur (`prereglages.txt`, `raccourcis.txt`,
`scenes.txt`, `batterie.csv`) sont conservés.

## v0.3.0 — 09/10/2026

### Ajouts (validés sur le M5)
- **Volume des invites** : curseur en % dans Réglages et `ctl volume-invites
  <0-100>`. Échelle relevée dans l'app : valeur du casque de −20 (0 %) à +6
  (100 %), 0 = 77 %.
- **Nom du casque** : champ « Nom du casque » dans Réglages et `ctl nom
  [nouveau]`. Le titre de la fenêtre affiche le nom lu sur le casque.
  Limite du projet : 32 caractères ASCII imprimables (longueur maximale et
  accents non relevés). Windows et le téléphone peuvent garder l'ancien nom
  jusqu'à la prochaine connexion.
- **Gestion des connexions** : liste des appareils appairés au casque dans
  l'Accueil, avec Connecter / Déconnecter ; `ctl connexions`, `ctl connecter
  <n>`, `ctl deconnecter <n>`. Le PC qui pilote le casque ne peut pas se
  déconnecter lui-même. Les adresses Bluetooth ne sont ni affichées, ni
  journalisées, ni exportées.

### Vérifié, sans nouvelle commande
- **Persistance du profil personnalisé** : identique octet pour octet et
  toujours sélectionné après une extinction complète.

### Restent en lecture seule, volontairement
- **Langue des invites** : en changer installe un pack de voix sur le casque
  (transfert assimilable à une mise à jour, exclu du projet).
- **Priorité du mode audio** (haute résolution, sans perte) : le changement
  redémarre le casque, et l'app du téléphone est restée bloquée deux fois sur
  trois jusqu'à une extinction manuelle.
- Non exposés : suppression d'un appairage, interrupteur Multipoint, mise à
  jour du micrologiciel, réinitialisation d'usine, nouveau test auditif.

### Limites connues
- Exécutables non signés : Windows SmartScreen peut demander une
  confirmation. Vérifier l'archive avec le fichier `.sha256` publié.
- Une seule connexion GAIA à la fois sur le PC : quitter l'icône avant
  d'utiliser `ctl` ou `probe`.
- Seul le MOMENTUM 5 (préfixe de modèle `M5AEBT`) est autorisé en écriture ;
  un autre modèle s'ouvre en lecture seule.
- Dépôt privé : la publication n'est téléchargeable qu'avec un accès au
  dépôt.

### Installation
Décompresser l'archive, puis lancer `installer.ps1` (clic droit > Exécuter
avec PowerShell). Il installe l'icône pour l'utilisateur courant, sans droits
administrateur, et l'inscrit au démarrage de Windows (décochable dans le menu
de l'icône). Désinstallation : `installer.ps1 -Desinstaller`.

## v0.2.0 — 09/10/2026

- Fenêtre principale complète (Slint, thème Fluent) : Accueil (bruit, ANC ↔
  transparence, anti-vent, audio spatial, commandes tactiles), Mon son
  (égaliseur 8 bandes, basses, préréglages, Speech Clarity, sélection et
  export du profil personnalisé), Réglages (Smart Pause, réponse automatique,
  appels confortables, extinction automatique, invites, protection de la
  batterie), À propos.
- Raccourcis clavier globaux (Ctrl+Alt+N bruit, Ctrl+Alt+P profil,
  Ctrl+Alt+M fenêtre), notifications Windows (batterie faible, connexion
  perdue ou retrouvée).
- Archive publiée par la CI avec empreinte SHA-256 et installateur par
  utilisateur.
