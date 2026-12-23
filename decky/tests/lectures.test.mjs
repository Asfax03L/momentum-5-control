import test from "node:test";
import assert from "node:assert/strict";
import { lectures } from "../dist/tests/lectures.js";

function attente() {
  let finir;
  const resultat = new Promise(resolve => { finir = resolve; });
  return { resultat, finir };
}

for (const lectureAvant of [true, false]) {
  test("une seule relecture fraîche, ancienne lecture terminée en premier : " + lectureAvant, async () => {
    const ancien = attente(), action = attente();
    let appels = 0, envois = 0;
    const vus = [];
    const p = lectures(() => ++appels === 1 ? ancien.resultat : Promise.resolve(42),
      x => vus.push(x), assert.fail, () => {});
    p.ouvrir();
    await p.relire();
    const envoi = p.envoyer(() => { envois++; return action.resultat; }, assert.fail);
    await p.envoyer(() => { envois++; }, assert.fail);
    if (lectureAvant) {
      ancien.finir(12);
      await ancien.resultat;
      assert.equal(appels, 1);
    }
    action.finir();
    await envoi;
    if (!lectureAvant) ancien.finir(12);
    await new Promise(resolve => setImmediate(resolve));
    assert.deepEqual(vus, [42]);
    assert.equal(appels, 2);
    assert.equal(envois, 1);
    p.fermer();
  });
}

test("fermeture pendant l'action et la lecture", async () => {
  const lu = attente(), action = attente(), avis = [];
  let appels = 0;
  const p = lectures(() => { appels++; return lu.resultat; },
    x => avis.push(x), () => avis.push("erreur"), x => avis.push(x));
  p.ouvrir();
  const envoi = p.envoyer(() => action.resultat, x => avis.push(x));
  p.fermer();
  lu.finir(80);
  action.finir("refus");
  await envoi;
  await p.relire();
  assert.equal(appels, 1);
  assert.deepEqual(avis, [true]);
});
