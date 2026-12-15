"""Essais du backend de l'extension Decky, sans Decky ni casque :
un faux module `decky` et un faux `ctl` qui note ses arguments.

    python3 -m unittest discover -s decky/tests
"""

import asyncio
import importlib
import json
import os
import stat
import sys
import tempfile
import types
import unittest
from unittest.mock import AsyncMock, Mock, patch

ICI = os.path.dirname(os.path.abspath(__file__))
FAUX_CTL = """#!/bin/sh
printf '%s\\n' "$*" >> "$HOME/arguments.txt"
case "$*" in
    *" etat") echo '{"version":1,"connecte":true,"batterie":80,"bruit":{"mode":"adaptatif","niveau":null,"anti_vent":true}}' ;;
    *" scenes") echo '{"version":1,"scenes":["Transport","Travail"],"avertissements":[]}' ;;
    *"scene Inconnue") echo '{"version":1,"ok":false,"erreur":"scène inconnue : Inconnue"}'; exit 1 ;;
    *) echo '{"version":1,"ok":true,"resultat":"appliqué et relu"}' ;;
esac
"""


class Backend(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.home = temp.name
        os.makedirs(os.path.join(self.home, ".local", "bin"))
        ctl = os.path.join(self.home, ".local", "bin", "ctl")
        with open(ctl, "w", encoding="utf-8") as f:
            f.write(FAUX_CTL)
        os.chmod(ctl, stat.S_IRWXU)
        avertissements = []
        logger = types.SimpleNamespace(
            info=lambda *a: None, warning=lambda *a: avertissements.append(a)
        )
        sys.modules["decky"] = types.SimpleNamespace(DECKY_USER_HOME=self.home, logger=logger)
        sys.path.insert(0, os.path.dirname(ICI))
        self.main = importlib.import_module("main")
        importlib.reload(self.main)
        self.plugin = self.main.Plugin()
        self.avertissements = avertissements
        self.enterContext(patch.dict(os.environ, HOME=self.home))
        if os.name == "nt":
            # Même contrat JSON que le faux ctl POSIX, sans shell sur Windows.
            fake = """
import json, sys, os
args = " ".join(sys.argv[1:])
with open(os.path.join(os.environ["HOME"], "arguments.txt"), "a", encoding="utf-8") as f:
    print(args, file=f)
result = {"version":1,"ok":True}
if args.endswith(" etat"):
    result = {"version":1,"connecte":True,"batterie":80,"bruit":{"mode":"adaptatif","niveau":None,"anti_vent":True}}
elif args.endswith(" scenes"):
    result = {"version":1,"scenes":["Transport","Travail"]}
elif args.endswith("scene Inconnue"):
    result = {"version":1,"ok":False,"erreur":"scène inconnue : Inconnue"}
print(json.dumps(result))
sys.exit(0 if result.get("ok", True) else 1)
"""
            self.enterContext(patch.object(self.main, "_ctl", side_effect=lambda: [sys.executable, "-c", fake] if os.path.exists(ctl) else None))

    def arguments(self):
        chemin = os.path.join(self.home, "arguments.txt")
        if not os.path.exists(chemin):
            return []
        with open(chemin, encoding="utf-8") as f:
            return f.read().splitlines()

    def run_async(self, coroutine):
        return asyncio.run(coroutine)

    def test_etat_et_scenes_par_le_service(self):
        etat = self.run_async(self.plugin.etat())
        self.assertEqual(etat["batterie"], 80)
        self.assertEqual(self.run_async(self.plugin.scenes()), ["Transport", "Travail"])
        # Toujours --json --service-requis : jamais de connexion directe.
        self.assertEqual(self.arguments(), ["--json --service-requis etat", "--json --service-requis scenes"])

    def test_actions_de_la_liste_seulement(self):
        for action, valeur, attendu in [
            ("mode", "arret", "mode arret"),
            ("niveau", 100, "niveau 100"),
            ("anti-vent", "off", "anti-vent off"),
            ("scene", "Transport", "scene Transport"),
        ]:
            self.assertTrue(self.run_async(self.plugin.appliquer(action, valeur))["ok"])
            self.assertEqual(self.arguments()[-1], f"--json --service-requis {attendu}")
        envoyes = len(self.arguments())
        for action, valeur in [
            ("mode", "personnalise"),
            ("niveau", 101),
            ("niveau", "50"),
            ("niveau", True),
            ("nom", "Casque"),
            ("scene", " "),
            ("reinitialiser", None),
        ]:
            r = self.run_async(self.plugin.appliquer(action, valeur))
            self.assertFalse(r["ok"], (action, valeur))
        self.assertEqual(len(self.arguments()), envoyes)

    def test_refus_du_service_rendu_tel_quel(self):
        r = self.run_async(self.plugin.appliquer("scene", "Inconnue"))
        self.assertFalse(r["ok"])
        self.assertEqual(r["erreur"], "scène inconnue : Inconnue")
        self.assertEqual(len(self.avertissements), 1)

    def test_echecs_et_journaux(self):
        for out, code in [(b"", 0), (b"{", 0), (b"[]", 0), (b'{"version":1}', 0),
                          (b'{"version":1,"ok":true}', 1), (b'{"ok":false,"erreur":"Test/Prive"}', 1)]:
            proc = Mock(returncode=code, communicate=AsyncMock(return_value=(out, None)))
            with patch.object(asyncio, "create_subprocess_exec", AsyncMock(return_value=proc)):
                self.assertFalse(self.run_async(self.plugin.appliquer("scene", "Test/Prive"))["ok"])
        self.assertNotIn("Prive", str(self.avertissements))
        with patch.object(self.main.decky.logger, "info") as info:
            self.run_async(self.plugin._main())
            self.assertNotIn(self.home, str(info.call_args))

    def test_contradictions_et_types(self):
        normal = {"version": 1, "connecte": True, "batterie": 80,
                  "bruit": {"mode": "adaptatif", "niveau": None, "anti_vent": True}}
        for args, reply in [
            (["scene", "Test"], {"version": 1, "ok": True, "erreur": "refus"}),
            (["etat"], dict(normal, batterie="invalide", bruit=[])),
            (["etat"], dict(normal, batterie=True)),
            (["etat"], dict(normal, bruit=dict(normal["bruit"], niveau=False))),
            (["etat"], dict(normal, audio_spatial="oui")),
            (["etat"], dict(normal, version=1.0)),
        ]:
            proc = Mock(returncode=0, communicate=AsyncMock(return_value=(json.dumps(reply).encode(), None)))
            with self.subTest(reply=reply), patch.object(asyncio, "create_subprocess_exec", AsyncMock(return_value=proc)):
                self.assertFalse(self.run_async(self.main._run(args))["ok"])

    def test_le_processus_lent_est_termine_sans_relance(self):
        lancer, attendre = asyncio.create_subprocess_exec, asyncio.wait_for
        enfants = []

        async def lent(*args, **kwargs):
            enfant = await lancer(sys.executable, "-c", "import time; time.sleep(20)", **kwargs)
            enfants.append(enfant)
            return enfant

        async def court(coro, timeout):
            self.assertEqual(timeout, 120)
            return await attendre(coro, 0.1)

        with patch.object(asyncio, "create_subprocess_exec", lent), patch.object(asyncio, "wait_for", court):
            result = self.run_async(self.plugin.appliquer("scene", "Test"))
        self.assertIn("inconnu", result["erreur"])
        self.assertEqual(len(enfants), 1)
        self.assertIsNotNone(enfants[0].returncode)

    def test_delai_et_lancement(self):
        proc = Mock(communicate=AsyncMock(side_effect=[asyncio.TimeoutError(), (b"", None)]))
        with patch.object(asyncio, "create_subprocess_exec", AsyncMock(return_value=proc)) as launch:
            result = self.run_async(self.plugin.appliquer("scene", "Test"))
            self.assertIn("inconnu", result["erreur"])
            launch.assert_awaited_once()
            proc.kill.assert_called_once()
            self.assertEqual(proc.communicate.await_count, 2)
        with patch.object(asyncio, "create_subprocess_exec", AsyncMock(side_effect=OSError())):
            self.assertFalse(self.run_async(self.plugin.etat())["ok"])

    def test_sans_installation(self):
        os.remove(os.path.join(self.home, ".local", "bin", "ctl"))
        self.enterContext(patch.object(self.main.shutil, "which", return_value=None))
        if os.access("/usr/bin/ctl", os.X_OK):
            self.skipTest("ctl installé sur ce système")
        r = self.run_async(self.plugin.etat())
        self.assertFalse(r["ok"])
        self.assertIn("ctl introuvable", r["erreur"])


if __name__ == "__main__":
    unittest.main()
