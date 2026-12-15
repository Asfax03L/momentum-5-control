// Une seule lecture, même si le minuteur se déclenche pendant une action.
// Un changement ou une fermeture invalide toute réponse antérieure.
export function lectures<T>(lire: () => Promise<T>, afficher: (etat: T) => void,
                             erreur: () => void, occupe: (envoi: boolean) => void) {
  let actif = false;
  let lecture = false;
  let mutation = false;
  let generation = 0;

  async function relire() {
    if (!actif || lecture || mutation) return;
    lecture = true;
    const numero = generation;
    try {
      const lu = await lire();
      if (actif && numero === generation) afficher(lu);
    } catch {
      if (actif && numero === generation) erreur();
    } finally {
      lecture = false;
      if (actif && numero !== generation && !mutation) void relire();
    }
  }

  return {
    relire,
    ouvrir() {
      actif = true;
      void relire();
    },
    fermer() {
      actif = false;
      generation++;
    },
    async envoyer(action: () => Promise<string | undefined>, signaler: (message: string) => void) {
      if (!actif || mutation) return;
      mutation = true;
      const numero = ++generation;
      occupe(true);
      try {
        const message = await action();
        if (actif && numero === generation && message) signaler(message);
      } catch {
        if (actif && numero === generation) signaler("résultat inconnu, relire l'état");
      } finally {
        mutation = false;
        if (actif) {
          occupe(false);
          await relire();
        }
      }
    },
  };
}
