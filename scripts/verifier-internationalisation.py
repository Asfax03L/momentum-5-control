"""Vérifie les liens des pages anglaises et les deux ressources Inno Setup."""

from pathlib import Path
import re
import runpy
import sys
from urllib.parse import unquote, urlsplit


RACINE = Path(__file__).resolve().parents[1]
TECHNIQUE = runpy.run_path(str(RACINE / "scripts/verifier-documentation.py"))
RACINE_EN = ("README.md", "CONTRIBUTING.md", "SECURITY.md")
# Les annexes de protocole citent les observations françaises par leur ancre.
SOURCES_HISTORIQUES = {"MOMENTUM5.en.md", "ROADMAP.en.md"}


def verifier_pages(erreurs):
    pages = [*(RACINE / nom for nom in RACINE_EN), *sorted((RACINE / "docs").glob("*.en.md"))]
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
                if url.fragment and page.name in SOURCES_HISTORIQUES:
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


def main():
    erreurs = []
    verifier_pages(erreurs)
    verifier_installateur(erreurs)
    for erreur in erreurs:
        print(erreur)
    print(f"{len(erreurs)} erreur(s) d'internationalisation")
    return bool(erreurs)


if __name__ == "__main__":
    sys.exit(main())
