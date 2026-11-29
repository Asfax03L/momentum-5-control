"""Vérifie les liens des pages anglaises et les deux ressources Inno Setup."""

from pathlib import Path
import re
import runpy
import subprocess
import sys
from urllib.parse import unquote, urlsplit


RACINE = Path(__file__).resolve().parents[1]
TECHNIQUE = runpy.run_path(str(RACINE / "scripts/verifier-documentation.py"))
RACINE_EN = ("README.md", "CONTRIBUTING.md", "SECURITY.md")
# Les annexes de protocole citent les observations françaises par leur ancre.
SOURCES_HISTORIQUES = {
    ("GAIA-CAPTURES.en.md", "MOMENTUM5.md"),
    ("MOMENTUM5.en.md", "MOMENTUM5.md"),
    ("ROADMAP.en.md", "ROADMAP.md"),
}
PAIRES_DE_CAMPAGNE = (
    ("docs/QUALIFICATION-STABLE.md", "docs/QUALIFICATION-STABLE.en.md"),
    ("docs/ESSAIS-CANDIDAT-1.8.0.md", "docs/ESSAIS-CANDIDAT-1.8.0.en.md"),
    ("docs/ESSAI-SAMSUNG-1.8.0.md", "docs/ESSAI-SAMSUNG-1.8.0.en.md"),
    ("docs/WEB-01.md", "docs/WEB-01.en.md"),
    ("web-01/README.md", "web-01/README.en.md"),
)


def verifier_pages(erreurs):
    pages = [*(RACINE / nom for nom in RACINE_EN), *sorted((RACINE / "docs").glob("*.en.md"))]
    pages.extend((RACINE / "web-01").glob("*.en.md"))
    for page in pages:
        nom = page.relative_to(RACINE).as_posix()
        prose, _, ouvert = TECHNIQUE["contenu"](page.read_text(encoding="utf-8"))
        if ouvert:
            erreurs.append(f"{nom} : bloc de code non fermé")
        homologue = page.with_name(page.name.removesuffix(".en.md") + ".md")
        for ligne in prose.splitlines():
            for lien in TECHNIQUE["LIEN"].findall(ligne):
                url = urlsplit(lien)
                if url.scheme or url.netloc:
                    continue
                cible = (page.parent / unquote(url.path)).resolve() if url.path else page
                if not cible.exists():
                    erreurs.append(f"{nom} : lien absent {lien}")
                    continue
                if url.fragment and cible.suffix == ".md":
                    if unquote(url.fragment) not in TECHNIQUE["ancres"](cible.read_text(encoding="utf-8")):
                        erreurs.append(f"{nom} : ancre absente {lien}")
                if ligne.startswith("|") and nom == "README.md":
                    continue  # Tableau bilingue à deux colonnes.
                if cible.suffix != ".md" or cible == homologue:
                    continue
                if (page.name, cible.name) in SOURCES_HISTORIQUES:
                    continue
                traduction = cible.with_suffix(".en.md")
                if traduction.is_file():
                    erreurs.append(f"{nom} : lien {lien} vers une page disponible en anglais")


def verifier_installateur(erreurs):
    chemin = RACINE / "packaging/windows/openheadset-control.iss"
    texte = chemin.read_text(encoding="utf-8-sig")
    marque = re.compile(r"^(fr|en)\.([\w]+)=(.*)$", re.MULTILINE)
    cles = {"fr": {}, "en": {}}
    for langue, cle, valeur in marque.findall(texte):
        if cle in cles[langue] or not valeur.strip():
            erreurs.append(f"Inno Setup : {langue}.{cle} en double ou vide")
        cles[langue][cle] = valeur
    if not all(cles.values()):
        erreurs.append("Inno Setup : ressources françaises ou anglaises absentes")
    for cle in sorted(cles["fr"].keys() ^ cles["en"].keys()):
        erreurs.append(f"Inno Setup : traduction manquante pour {cle}")
    for cle in cles["fr"].keys() & cles["en"].keys():
        parametres = [sorted(re.findall(r"%\d+", cles[langue][cle])) for langue in cles]
        if parametres[0] != parametres[1]:
            erreurs.append(f"Inno Setup : paramètres divergents pour {cle}")


def verifier_paires(base, erreurs):
    paires = [(nom.removesuffix(".md") + ".fr.md", nom) for nom in RACINE_EN]
    for paire in PAIRES_DE_CAMPAGNE:
        # Les traductions de qualification et du Web arrivent dans leurs PR.
        # Dès qu'une version anglaise existe, contrôler les deux sens.
        if not (RACINE / paire[1]).exists():
            continue
        paires.append(paire)
        for fichier, autre in (paire, tuple(reversed(paire))):
            chemin = RACINE / fichier
            if not chemin.is_file():
                erreurs.append(f"{fichier} : document absent")
            elif Path(autre).name not in TECHNIQUE["LIEN"].findall(chemin.read_text(encoding="utf-8")):
                erreurs.append(f"{fichier} : lien vers {autre} manquant")
    if base:
        changements = subprocess.check_output(
            ["git", "diff", "--name-only", base, "HEAD"], cwd=RACINE, text=True
        ).splitlines()
        for fr, en in paires:
            if fr in changements and en not in changements:
                print(f"::warning file={en}::Relire la traduction après modification de {fr}")


def main(base):
    erreurs = []
    verifier_pages(erreurs)
    verifier_installateur(erreurs)
    verifier_paires(base, erreurs)
    for erreur in erreurs:
        print(erreur)
    print(f"{len(erreurs)} erreur(s) d'internationalisation")
    return bool(erreurs)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else None))
