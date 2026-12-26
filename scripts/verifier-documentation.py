"""Vérifie les paires techniques entretenues et signale les écarts à relire."""
import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit


RACINE = Path(__file__).resolve().parents[1]
PAIRES = (
    "COMPATIBILITE", "FAQ", "GUIDE", "INSTALLATION",
    "ARCHITECTURE", "CTL", "DEVELOPPEMENT", "INTERFACES", "LINUX", "MOMENTUM5", "PARITE", "RESSOURCES",
    "ROADMAP", "SECURITE", "SOUMISSIONS", "VERIFIER", "VERSIONS",
)
README = ("README.fr.md", "README.md")
ANNEXES = (*README, "docs/README.md", "docs/GAIA-CAPTURES.en.md")
LIEN = re.compile(r"\]\(([^)\s]+)\)")
TITRE = re.compile(r"^#{1,6} +(.+?) *#*$", re.MULTILINE)
BLOC = re.compile(r"^\s*(`{3,}|~{3,})(\S*)\s*$")


def fichiers(paquet):
    return (f"docs/{paquet}.md", f"docs/{paquet}.en.md")


def contenu(texte):
    """Extrait les lignes hors des fences et les blocs de commandes intacts."""
    prose, commandes = [], []
    fence, langage = "", ""
    for ligne in texte.splitlines():
        marque = BLOC.fullmatch(ligne)
        if not fence:
            if marque:
                fence, langage = marque.groups()
                lignes = []
            else:
                prose.append(ligne)
        elif marque and not marque[2] and marque[1].startswith(fence):
            if langage in {"bash", "sh", "powershell"}:
                commandes.append(tuple(lignes))
            fence = ""
        else:
            lignes.append(ligne)
    return "\n".join(prose), commandes, bool(fence)


def ancres(texte):
    vues, repetitions = set(), {}
    for titre in TITRE.findall(contenu(texte)[0]):
        base = re.sub(r"[^\w\- ]", "", titre.lower()).replace(" ", "-")
        n = repetitions.get(base, 0)
        repetitions[base] = n + 1
        vues.add(f"{base}-{n}" if n else base)
    return vues


def verifier_liens(chemin, fichier, liens, erreurs):
    for lien in liens:
        url = urlsplit(lien)
        if url.scheme or url.netloc:
            continue
        cible = chemin.parent / unquote(url.path) if url.path else chemin
        if not cible.exists():
            erreurs.append(f"{fichier} : {lien} absent")
        elif url.fragment and cible.suffix == ".md":
            if unquote(url.fragment) not in ancres(cible.read_text(encoding="utf-8")):
                erreurs.append(f"{fichier} : ancre {lien} absente")


def verifier_table_readme(fichier, prose, erreurs):
    """Chaque guide bilingue cité dans le sommaire doit avoir son pendant sur la même ligne."""
    section = re.search(r"^## Documentation[ \t]*$(.*?)(?=^## |\Z)", prose, re.M | re.S)
    if not section or not re.search(r"^\|.*Français.*\|", section[1], re.M):
        erreurs.append(f"{fichier} : table de documentation bilingue absente")
        return
    paires = [fichiers(nom) for nom in PAIRES]
    paires.extend([("CONTRIBUTING.fr.md", "CONTRIBUTING.md"), ("SECURITY.fr.md", "SECURITY.md")])
    for ligne in section[1].splitlines():
        if not ligne.startswith("|"):
            continue
        cellules = ligne.strip().strip("|").split("|")
        if len(cellules) != 3:
            erreurs.append(f"{fichier} : trois colonnes attendues dans la table de documentation")
            continue
        _, gauche, droite = cellules
        colonne_fr, colonne_en = (gauche, droite) if fichier == "README.fr.md" else (droite, gauche)
        fr = {urlsplit(lien).path for lien in LIEN.findall(colonne_fr)}
        en = {urlsplit(lien).path for lien in LIEN.findall(colonne_en)}
        for francais, anglais in paires:
            if francais in en or anglais in fr or (francais in fr) != (anglais in en):
                erreurs.append(f"{fichier} : liens FR/EN à vérifier pour {francais} et {anglais}")


def verifier(base):
    erreurs = []
    for nom in PAIRES:
        for fichier in fichiers(nom):
            if not (RACINE / fichier).is_file():
                erreurs.append(f"{fichier} : document absent")
    for nom in PAIRES:
        francais, anglais = fichiers(nom)
        if any(not (RACINE / f).is_file() for f in (francais, anglais)):
            continue
        blocs = {}
        for fichier, autre in ((francais, anglais), (anglais, francais)):
            chemin = RACINE / fichier
            prose, blocs[fichier], ouvert = contenu(chemin.read_text(encoding="utf-8"))
            if ouvert:
                erreurs.append(f"{fichier} : bloc de code non fermé")
            liens = LIEN.findall(prose)
            if Path(autre).name not in liens:
                erreurs.append(f"{fichier} : lien vers {autre} manquant")
            verifier_liens(chemin, fichier, liens, erreurs)
        if nom in {"CTL", "INTERFACES", "LINUX", "SOUMISSIONS", "VERIFIER"} and blocs[francais] != blocs[anglais]:
            erreurs.append(f"{nom} : les exemples de commandes doivent rester identiques")

    for fichier in ANNEXES:
        chemin = RACINE / fichier
        if not chemin.is_file():
            erreurs.append(f"{fichier} : document absent")
            continue
        prose, _, ouvert = contenu(chemin.read_text(encoding="utf-8"))
        if ouvert:
            erreurs.append(f"{fichier} : bloc de code non fermé")
        verifier_liens(chemin, fichier, LIEN.findall(prose), erreurs)
        if fichier in README:
            verifier_table_readme(fichier, prose, erreurs)

    if base:
        diff = subprocess.check_output(
            ["git", "diff", "--name-only", base, "HEAD"], cwd=RACINE, text=True
        ).splitlines()
        for nom in PAIRES:
            francais, anglais = fichiers(nom)
            if francais in diff and anglais not in diff:
                print(f"::warning file={anglais}::Relire la traduction après modification de {francais}")

    for erreur in erreurs:
        print(erreur)
    print(f"{len(erreurs)} erreur(s) de documentation")
    return bool(erreurs)


if __name__ == "__main__":
    sys.exit(verifier(sys.argv[1] if len(sys.argv) > 1 else None))
