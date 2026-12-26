#!/bin/sh
# Flatpak installé sur un système dont `xdg-dbus-proxy` est antérieur à la
# 0.1.6 (Ubuntu 24.04, Debian 12) : le service démarre à la demande, puis
# garde sa connexion au bus sous des demandes simultanées.
#
# Usage, dans un bus de session dédié :
#   dbus-run-session -- sh scripts/essai-flatpak-ancien.sh identifiant
set -eu
app=$1
erreurs=$(mktemp)
proprietaire() {
    gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus \
        --method org.freedesktop.DBus.GetNameOwner org.openheadset.Control
}
etat() {
    timeout --kill-after=5s 25s flatpak run --command=ctl "$app" --service-requis --json etat 2>"$erreurs" |
        python3 -c 'import json,sys; assert json.load(sys.stdin)["version"] == 1'
}
trap 'flatpak kill "$app" >/dev/null 2>&1 || :' EXIT

for tentative in 1 2 3; do
    etat || { echo "réponse $tentative : ÉCHEC"; cat "$erreurs"; exit 1; }
    echo "réponse $tentative : le service répond"
done
avant=$(proprietaire)
# Le service répond à plusieurs programmes à la fois : c'est là que des
# numéros de message en désordre faisaient couper la connexion.
for vague in 1 2 3; do
    echecs=$(mktemp)
    for n in 1 2 3 4 5 6 7 8; do
        { etat || echo "$n" >>"$echecs"; } &
    done
    wait
    if [ -s "$echecs" ]; then
        echo "vague $vague : $(wc -l <"$echecs") demande(s) sans réponse"
        exit 1
    fi
    rm -f "$echecs"
    echo "vague $vague : 8 demandes simultanées servies"
done
test "$(proprietaire)" = "$avant"
echo "même connexion du service du début à la fin : $avant"
echo "ESSAI FLATPAK SUR SYSTÈME ANCIEN RÉUSSI"
