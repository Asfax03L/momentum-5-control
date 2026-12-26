#!/bin/sh
# Mise à jour d'un Flatpak installé et en marche, comme les notes de version
# la décrivent : arrêter le service, installer le nouveau fichier, relancer.
# À lancer dans un bus de session jetable, avec un dossier personnel jetable :
#   dbus-run-session -- sh scripts/essai-maj-flatpak.sh <identifiant> <nouveau.flatpak>
# L'ancienne version est déjà installée pour l'utilisateur.
#   1. le service de l'ancienne version répond ;
#   2. contre-épreuve : installer sans l'arrêter laisse l'ancien en marche ;
#   3. après `flatpak kill`, c'est la version installée qui répond.
set -eu
app=$1
nouveau=$2
commande() {
    timeout --kill-after=5s 30s flatpak run --command=ctl "$app" "$@"
}
# Révision des instances en marche, et révision installée (12 caractères).
en_marche() {
    flatpak ps --columns=application,commit |
        awk -v app="$app" '$1 == app { print substr($2, 1, 12) }' | sort -u
}
installee() { flatpak info --user --show-commit "$app" | cut -c1-12; }
arreter() {
    flatpak kill "$app" > /dev/null 2>&1 || :
    for _ in 1 2 3 4 5 6 7 8 9 10; do
        [ -n "$(en_marche)" ] || return 0
        sleep 1
    done
    echo "Le service ne s'arrête pas." >&2
    return 1
}

commande --service-requis --json etat > /dev/null
ancienne=$(installee)
echo "avant : installée $ancienne, en marche $(en_marche)"
test "$(en_marche)" = "$ancienne"

flatpak install --user --reinstall --noninteractive --assumeyes --no-deps --no-related "$nouveau"
installee=$(installee)
test "$installee" != "$ancienne"
echo "nouveau fichier installé sans arrêt : installée $installee, en marche $(en_marche)"
if [ "$(en_marche)" = "$ancienne" ]; then
    echo "contre-épreuve : sans arrêt, l'ancien service reste en mémoire"
else
    echo "contre-épreuve : le service a changé sans arrêt, consigne à revoir"
fi

arreter
commande --service-requis --json etat > /dev/null
echo "après arrêt et relance : installée $installee, en marche $(en_marche)"
test "$(en_marche)" = "$installee"
arreter
echo "Mise à jour du Flatpak réussie."
