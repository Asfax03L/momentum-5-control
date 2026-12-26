// Les guides et liens GitHub restent utilisables si cette amélioration échoue.
(() => {
  const depot = "Asfax03L/momentum-5-control";
  const francais = document.documentElement.lang === "fr";
  const langue = francais ? "fr" : "en";
  const messages = francais ? {
    conseilWindows: "Windows détecté. Vérifiez que votre PC est en x86-64 avant de télécharger.",
    conseilLinux: "Linux détecté. Choisissez votre distribution et vérifiez l’architecture de votre PC.",
    conseilAutre: "Aucun système pris en charge n’a été détecté. Vous pouvez choisir un paquet manuellement.",
    architecture: "Une autre architecture a été détectée. Les paquets ci-dessous ciblent les PC x86-64.",
    erreur: "Détails indisponibles. Ouvrez le lien vers la dernière publication stable pour voir les fichiers.",
    fichier: "Télécharger",
  } : {
    conseilWindows: "Windows detected. Check that your PC is x86-64 before downloading.",
    conseilLinux: "Linux detected. Choose your distribution and check your PC architecture.",
    conseilAutre: "No supported system was detected. You can still choose a package manually.",
    architecture: "A different architecture was detected. The packages below target x86-64 PCs.",
    erreur: "Release details unavailable. Open the latest stable release link to see the files.",
    fichier: "Download",
  };

  async function conseiller() {
    const indication = document.querySelector("#conseil-systeme");
    const hints = navigator.userAgentData;
    const plateForme = hints?.platform || navigator.platform || "";
    let infos;
    try {
      infos = await hints?.getHighEntropyValues?.(["architecture", "bitness"]);
    } catch {
      // Certains navigateurs ou politiques n'exposent pas cette information.
    }
    const autreArchitecture = /arm|aarch64/i.test(navigator.userAgent)
      || (infos?.architecture && infos.architecture !== "x86")
      || infos?.bitness === "32";
    let texte = messages.conseilAutre;
    if (autreArchitecture) {
      texte = messages.architecture;
    } else if (/^Win/i.test(plateForme)) {
      texte = messages.conseilWindows;
    } else if (/^Linux/i.test(plateForme) && !/Android/i.test(navigator.userAgent)) {
      texte = messages.conseilLinux;
    }
    indication.textContent = texte;
    indication.hidden = false;
  }

  async function charger() {
    const etat = document.querySelector("#etat-publication");
    try {
      const reponse = await fetch(`https://api.github.com/repos/${depot}/releases/latest`, {
        credentials: "omit",
        signal: AbortSignal.timeout(5000),
      });
      if (!reponse.ok) throw new Error("GitHub");
      const publication = await reponse.json();
      const tag = publication.tag_name;
      if (!/^v\d+\.\d+\.\d+$/.test(tag) || publication.prerelease || publication.draft
          || !Array.isArray(publication.assets)) {
        throw new Error("Publication");
      }
      const version = tag.slice(1);
      const fichiers = {
        exe: `openheadset-control-${tag}-windows-x86_64-installateur.exe`,
        zip: `openheadset-control-${tag}-windows-x86_64.zip`,
        portable: `openheadset-control-${tag}-windows-x86_64-portable.zip`,
        flatpak: `openheadset-control-${tag}-x86_64.flatpak`,
        rpm: `openheadset-control-${version}-1.x86_64.rpm`,
        deb: `openheadset-control_${version}-1_amd64.deb`,
        archive: `openheadset-control-${tag}-linux-x86_64.tar.gz`,
      };
      const prefixe = `https://github.com/${depot}/releases/download/${tag}/`;
      const actifs = new Map(publication.assets.map(actif => [actif.name, actif]));
      const taille = new Intl.NumberFormat(langue, { maximumFractionDigits: 1 });
      // Absente des versions antérieures à la 1.10.
      if (!actifs.has(fichiers.portable)) delete fichiers.portable;
      let affiches = 0;
      for (const bloc of document.querySelectorAll("[data-paquet]")) {
        const nom = fichiers[bloc.dataset.paquet];
        const actif = actifs.get(nom);
        if (actif?.browser_download_url !== prefixe + nom) continue;
        const lien = document.createElement("a");
        lien.href = actif.browser_download_url;
        lien.textContent = `${messages.fichier} ${tag}`;
        bloc.append(lien);
        if (Number.isSafeInteger(actif.size) && actif.size > 0) {
          bloc.append(` · ${taille.format(actif.size / 1000000)} ${francais ? "Mo" : "MB"}`);
        }
        const somme = actifs.get(nom + ".sha256");
        if (somme?.browser_download_url === prefixe + nom + ".sha256") {
          const verification = document.createElement("a");
          verification.href = somme.browser_download_url;
          verification.textContent = "SHA-256";
          verification.setAttribute("aria-label", `SHA-256 — ${nom}`);
          bloc.append(" · ", verification);
        }
        bloc.hidden = false;
        affiches++;
      }
      if (affiches < Object.keys(fichiers).length) etat.textContent = messages.erreur;
    } catch {
      etat.textContent = messages.erreur;
    }
  }

  conseiller();
  charger();
})();
