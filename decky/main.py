"""Extension Decky Loader d'OpenHeadset Control (mode jeu).

Cliente de l'API du service momentum-daemon, par `ctl --json
--service-requis` : jamais de connexion directe au casque, mêmes refus que
les interfaces (casque absent, lecture seule, scène inconnue). Seules les
actions de la liste ci-dessous sont acceptées depuis l'interface.
"""

import asyncio
import json
import os
import shutil

import decky

# Identifiant du Flatpak (v0.13.0 et suivantes).
FLATPAK_ID = "io.github.asfax03l.openheadset-control"
# Les scènes disposent de 15 s de connexion et 90 s de traitement, plus une marge.


def _home():
    return getattr(decky, "DECKY_USER_HOME", None) or os.path.expanduser("~")


def _ctl():
    """Commande ctl de l'installation présente : archive, paquet, Flatpak."""
    home = _home()
    for path in (os.path.join(home, ".local", "bin", "ctl"), "/usr/bin/ctl"):
        if os.access(path, os.X_OK):
            return [path]
    flatpak = shutil.which("flatpak")
    if flatpak and os.path.isdir(os.path.join(home, ".local", "share", "flatpak", "app", FLATPAK_ID)):
        return [flatpak, "run", "--command=ctl", FLATPAK_ID]
    return None


def _environment():
    """Bus de session de l'utilisateur du mode jeu (service activable)."""
    env = dict(os.environ)
    home = _home()
    uid = os.stat(home).st_uid
    runtime = f"/run/user/{uid}"
    env["HOME"] = home
    env.setdefault("XDG_RUNTIME_DIR", runtime)
    env.setdefault("DBUS_SESSION_BUS_ADDRESS", f"unix:path={runtime}/bus")
    return env


def _arguments(action, value):
    """Arguments de ctl pour une action de l'interface ; None : refusée."""
    if action == "mode" and value in ("arret", "adaptatif"):
        return ["mode", value]
    if action == "niveau" and type(value) is int and 0 <= value <= 100:
        return ["niveau", str(value)]
    if action in ("anti-vent", "spatial") and value in ("on", "off"):
        return [action, value]
    if action == "scene" and isinstance(value, str) and value.strip():
        return ["scene", value]
    return None


def _valid_state(value):
    """Contrat des champs de l'état v1 affichés dans le panneau."""
    if value.get("connecte") is False:
        return True
    if value.get("connecte") is not True:
        return False
    battery, noise = value.get("batterie"), value.get("bruit")
    if type(battery) is not int or not 0 <= battery <= 100 or not isinstance(noise, dict):
        return False
    mode, level = noise.get("mode"), noise.get("niveau")
    if mode not in ("arret", "adaptatif", "personnalise") or type(noise.get("anti_vent")) is not bool:
        return False
    if mode == "personnalise":
        if type(level) is not int or not 0 <= level <= 100:
            return False
    elif level is not None:
        return False
    return value.get("audio_spatial") is None or type(value["audio_spatial"]) is bool


async def _run(arguments):
    ctl = _ctl()
    if ctl is None:
        return {"ok": False, "erreur": "OpenHeadset Control n'est pas installé (ctl introuvable)"}
    reading = arguments[0] in ("etat", "scenes")
    timeout = 120 if arguments[0] == "scene" else 25 if reading else 45
    try:
        process = await asyncio.create_subprocess_exec(
            *ctl, "--json", "--service-requis", *arguments,
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.DEVNULL,
            env=_environment(),
        )
    except OSError:
        return {"ok": False, "erreur": "lancement de ctl impossible"}
    try:
        out, _ = await asyncio.wait_for(process.communicate(), timeout)
    except (asyncio.TimeoutError, asyncio.CancelledError) as error:
        try:
            process.kill()
        except ProcessLookupError:
            pass
        await process.communicate()
        if isinstance(error, asyncio.CancelledError):
            raise
        return {"ok": False, "erreur": "pas de réponse du service" if reading else "résultat inconnu, relire l'état"}
    invalid = {"ok": False, "erreur": "réponse illisible de ctl"}
    try:
        value = json.loads(out.decode("utf-8"))
    except ValueError:
        return invalid
    if not isinstance(value, dict):
        return invalid
    if process.returncode != 0 or value.get("ok", True) is not True:
        reason = value.get("erreur")
        return {"ok": False, "erreur": reason} if isinstance(reason, str) and reason else invalid
    if type(value.get("version")) is not int or value["version"] != 1:
        return invalid
    if value.get("erreur") is not None or not isinstance(value.get("resultat"), (str, type(None))):
        return invalid
    if arguments[0] == "etat":
        if not _valid_state(value):
            return invalid
    elif arguments[0] == "scenes":
        names = value.get("scenes")
        if not isinstance(names, list) or not all(isinstance(s, str) for s in names):
            return invalid
    elif value.get("ok") is not True:
        return invalid
    value["ok"] = True
    return value


class Plugin:
    async def etat(self):
        """État relu sur le casque (format de `ctl --json etat`)."""
        return await _run(["etat"])

    async def scenes(self):
        """Noms des scènes (`ctl --json scenes`)."""
        value = await _run(["scenes"])
        names = value.get("scenes")
        return names if isinstance(names, list) else []

    async def appliquer(self, action, value):
        """Envoie une action de la liste au service ; résultat de ctl."""
        arguments = _arguments(action, value)
        if arguments is None:
            return {"ok": False, "erreur": "action refusée par l'extension"}
        result = await _run(arguments)
        if not result.get("ok"):
            decky.logger.warning("action refusée par le service")
        return result

    async def _main(self):
        ctl = _ctl()
        kind = "absent" if not ctl else "Flatpak" if len(ctl) > 1 else "local"
        decky.logger.info("OpenHeadset Control : installation %s", kind)

    async def _unload(self):
        pass
