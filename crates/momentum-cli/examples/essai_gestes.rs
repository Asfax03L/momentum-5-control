//! Essai d'observation des gestes tactiles (piste « gestes envoyés au PC »,
//! docs/ROADMAP.md). Outil de développement, jamais livré.
//!
//! Question posée : un geste sur le pavé tactile du casque produit-il une
//! notification GAIA que le PC pourrait suivre ? L'outil n'envoie que :
//! - les deux lectures d'identité (`1206`, `1201`) ;
//! - les abonnements que le service envoie déjà à chaque connexion
//!   (`0007 [feature]`, `Headset::register_notifications`).
//!
//! Aucune lecture de réglage, aucune écriture. Ensuite, il **écoute
//! seulement**, fenêtre par fenêtre : une fenêtre de repos sans geste, puis
//! une fenêtre par geste, annoncée par « MAINTENANT ». Chaque notification
//! reçue est notée avec sa fenêtre.
//!
//! Arrêt sans rien envoyer de plus si l'identité n'est pas exactement
//! M5AEBT 6.21.5, au premier refus d'abonnement, expiration ou perte du
//! transport.
//!
//! Usage : cargo run --release -p momentum-cli --example essai_gestes -- --journal <fichier>

#[path = "commun/exclusion.rs"]
mod exclusion;

use std::io::Write;
use std::time::{Duration, Instant};

use anyhow::{Context, bail};
use clap::Parser;
use momentum_core::client::RawEvent;
use momentum_core::device::Headset;
use momentum_core::hex::to_hex;
use momentum_core::protocol::Frame;
use momentum_core::transport::Transport;

#[derive(Parser)]
struct Args {
    /// Journal privé (CSV : temps relatif, événement, détail).
    #[arg(long)]
    journal: std::path::PathBuf,
    /// Délai d'une requête, en millisecondes.
    #[arg(long, default_value_t = 3000)]
    timeout_ms: u64,
    /// Durée de chaque fenêtre d'écoute, en secondes.
    #[arg(long, default_value_t = 8, value_parser = clap::value_parser!(u64).range(3..=30))]
    fenetre_s: u64,
    /// Délai de préparation avant chaque fenêtre, en secondes.
    #[arg(long, default_value_t = 5, value_parser = clap::value_parser!(u64).range(1..=30))]
    preparation_s: u64,
}

/// Fenêtres d'écoute, dans l'ordre : (étiquette, consigne affichée).
const WINDOWS: [(&str, &str); 7] = [
    ("repos", "NE TOUCHEZ PLUS au casque"),
    ("appui", "UN SEUL APPUI bref au centre du pavé droit"),
    (
        "double-appui",
        "DEUX APPUIS rapides au centre du pavé droit",
    ),
    (
        "glisser-avant",
        "GLISSEZ le doigt VERS L'AVANT sur le pavé droit, une fois",
    ),
    (
        "glisser-arriere",
        "GLISSEZ le doigt VERS L'ARRIÈRE sur le pavé droit, une fois",
    ),
    (
        "glisser-haut",
        "GLISSEZ le doigt VERS LE HAUT sur le pavé droit, une fois",
    ),
    (
        "glisser-bas",
        "GLISSEZ le doigt VERS LE BAS sur le pavé droit, une fois",
    ),
];

/// Lignes du compte rendu (sans nom d'appareil ni adresse).
struct Report {
    start: Instant,
    lines: Vec<String>,
    /// Notifications reçues par fenêtre (étiquette, nombre).
    counts: Vec<(String, usize)>,
}

impl Report {
    fn new() -> Self {
        Self {
            start: Instant::now(),
            lines: vec!["ms;evenement;detail".to_string()],
            counts: Vec::new(),
        }
    }

    fn note(&mut self, event: &str, detail: &str) {
        let line = format!("{};{event};{detail}", self.start.elapsed().as_millis());
        println!("{line}");
        self.lines.push(line);
    }

    /// Note chaque notification, rattachée à la fenêtre `window`.
    fn notifications(&mut self, window: &str, frames: &[Frame]) {
        for f in frames {
            let detail = format!(
                "[{window}] vendor {:04X} id {:04X} payload {}",
                f.vendor,
                f.command.raw(),
                to_hex(&f.payload)
            );
            self.note("notification", &detail);
        }
        match self.counts.iter_mut().find(|(w, _)| w == window) {
            Some((_, n)) => *n += frames.len(),
            None => self.counts.push((window.to_string(), frames.len())),
        }
    }

    fn summary(&mut self) {
        let parts: Vec<String> = self
            .counts
            .iter()
            .map(|(w, n)| format!("{w} = {n}"))
            .collect();
        self.note("bilan", &parts.join(", "));
    }
}

/// Lit l'identité ; refuse tout autre couple que M5AEBT 6.21.5.
fn check_identity<T: Transport>(
    headset: &mut Headset<T>,
    report: &mut Report,
) -> anyhow::Result<()> {
    let model = headset.identify();
    match headset.write_block_reason() {
        None => {
            report.note("identite", &format!("{model} / 6.21.5"));
            Ok(())
        }
        Some(reason) => {
            report.note("identite-refusee", reason);
            bail!("identité non établie ({reason}) : essai arrêté sans abonnement");
        }
    }
}

/// Écoute pendant `duration`, par tranches de 250 ms au plus.
fn listen<T: Transport>(
    headset: &mut Headset<T>,
    window: &str,
    duration: Duration,
    report: &mut Report,
) -> anyhow::Result<()> {
    let end = Instant::now() + duration;
    loop {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(());
        }
        let frames = headset
            .poll_notifications(left.min(Duration::from_millis(250)))
            .context("réception des notifications")?;
        report.notifications(window, &frames);
    }
}

/// Déroulé complet sur un casque déjà connecté.
fn run<T: Transport>(
    headset: &mut Headset<T>,
    preparation: Duration,
    window: Duration,
    report: &mut Report,
) -> anyhow::Result<()> {
    check_identity(headset, report)?;
    report.note("envoi", "abonnements du service (0007 [feature])");
    if let Err(e) = headset.register_notifications() {
        report.note("echec-abonnement", &e.to_string());
        bail!("abonnement refusé ou sans réponse : essai arrêté ({e})");
    }
    // Notifications arrivées avec les accusés d'abonnement.
    let frames = headset.client().take_unsolicited();
    report.notifications("abonnement", &frames);

    for (i, (label, action)) in WINDOWS.iter().enumerate() {
        report.note(
            "consigne",
            &format!(
                "ÉTAPE {} SUR {} : PRÉPAREZ-VOUS. Dans {} s : {action}.",
                i + 1,
                WINDOWS.len(),
                preparation.as_secs()
            ),
        );
        // La préparation écoute aussi : un geste en avance reste visible.
        listen(
            headset,
            &format!("{label}-preparation"),
            preparation,
            report,
        )?;
        report.note(
            "consigne",
            &format!(
                ">>> MAINTENANT : {action}. Puis plus rien pendant {} s. <<<",
                window.as_secs()
            ),
        );
        listen(headset, label, window, report)?;
    }
    report.note("consigne", "FIN : vous pouvez laisser le casque.");
    report.summary();
    Ok(())
}

#[cfg(windows)]
fn connect() -> anyhow::Result<momentum_core::transport::windows_rfcomm::RfcommTransport> {
    use momentum_core::transport::windows_rfcomm::{RfcommTransport, list_gaia_services};
    use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
    // SAFETY: appel unique au démarrage, avant tout objet WinRT.
    let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
    let found = list_gaia_services().context("recherche du service GAIA")?;
    match found.as_slice() {
        [one] => RfcommTransport::connect(&one.service).context("connexion RFCOMM au casque"),
        [] => bail!("aucun casque GAIA connecté à ce PC"),
        _ => bail!("plusieurs appareils GAIA connectés : essai arrêté (un seul casque attendu)"),
    }
}

#[cfg(target_os = "linux")]
fn connect() -> anyhow::Result<momentum_core::transport::bluez_rfcomm::BluezTransport> {
    use momentum_core::transport::bluez_rfcomm::{BluezTransport, list_gaia_devices};
    let found = list_gaia_devices().context("recherche du casque dans BlueZ")?;
    match found.as_slice() {
        [one] => BluezTransport::connect(one, None).context("connexion RFCOMM au casque"),
        [] => bail!("aucun casque GAIA connecté à ce PC"),
        _ => bail!("plusieurs appareils GAIA connectés : essai arrêté (un seul casque attendu)"),
    }
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let mut report = Report::new();
    // Aucun autre client du casque ni autre essai en cours (R07).
    exclusion::verifier()?;
    let transport = connect()?;
    report.note(
        "connexion",
        "canal GAIA ouvert (appareil non nommé dans ce journal)",
    );
    let mut headset = Headset::new(transport, Duration::from_millis(args.timeout_ms));
    headset.client().record_raw_log(true);

    let result = run(
        &mut headset,
        Duration::from_secs(args.preparation_s),
        Duration::from_secs(args.fenetre_s),
        &mut report,
    );
    if let Err(e) = &result {
        report.note("arret", &e.to_string());
    }
    // Octets bruts envoyés et reçus, à garder en privé.
    for event in headset.client().take_raw_log() {
        let (sens, bytes) = match event {
            RawEvent::Sent(b) => ("brut-envoye", b),
            RawEvent::Received(b) => ("brut-recu", b),
        };
        report.lines.push(format!("-;{sens};{}", to_hex(&bytes)));
    }
    let mut file = std::fs::File::create(&args.journal)
        .with_context(|| format!("journal {}", args.journal.display()))?;
    file.write_all((report.lines.join("\n") + "\n").as_bytes())?;
    println!("journal privé : {}", args.journal.display());
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use momentum_core::hex::from_hex;
    use momentum_core::transport::MockTransport;

    const T: Duration = Duration::from_millis(20);

    fn h(hex: &str) -> Vec<u8> {
        from_hex(hex).unwrap()
    }

    /// Identité M5AEBT 6.21.5.
    fn identified() -> MockTransport {
        MockTransport::new()
            .expect(
                &h("FF 03 00 00 04 95 12 06"),
                &h("FF 03 00 07 04 95 13 06 4D 35 41 45 42 54 00"),
            )
            .expect(
                &h("FF 03 00 00 04 95 12 01"),
                &h("FF 03 00 06 04 95 13 01 00 06 00 15 00 05"),
            )
    }

    /// Identité puis les sept abonnements du service, tous acceptés.
    fn subscribed() -> MockTransport {
        let mut mock = identified();
        for feature in ["03", "0D", "1B", "08", "04", "0B", "02"] {
            mock = mock.expect(
                &h(&format!("FF 03 00 01 04 95 00 07 {feature}")),
                &h("FF 03 00 00 04 95 01 07"),
            );
        }
        mock
    }

    #[test]
    fn only_identity_and_service_subscriptions_are_sent() {
        let mut mock = subscribed();
        // Une notification de commandes tactiles (1687) arrive en écoute.
        mock.push_incoming(&h("FF 03 00 01 04 95 16 87 00"));
        let mut headset = Headset::new(mock, T);
        let mut report = Report::new();
        run(&mut headset, T, T, &mut report).unwrap();
        assert!(headset.client().transport().is_exhausted());
        // 2 identité + 7 abonnements, rien d'autre.
        assert_eq!(headset.client().transport().sent().len(), 9);
        assert!(
            report
                .lines
                .iter()
                .any(|l| l.contains("notification") && l.contains("id 1687")),
            "{:?}",
            report.lines
        );
        assert!(report.lines.iter().any(|l| l.contains("MAINTENANT")));
        assert!(report.lines.iter().any(|l| l.contains("bilan")));
    }

    #[test]
    fn unknown_identity_stops_before_any_subscription() {
        let mock = MockTransport::new().expect(
            &h("FF 03 00 00 04 95 12 06"),
            &h("FF 03 00 02 04 95 13 06 4D 00"),
        );
        let mut headset = Headset::new(mock, T);
        let mut report = Report::new();
        assert!(run(&mut headset, T, T, &mut report).is_err());
        assert_eq!(headset.client().transport().sent().len(), 1);
    }

    #[test]
    fn refused_subscription_stops_the_trial() {
        let mock = identified().expect(
            &h("FF 03 00 01 04 95 00 07 03"),
            &h("FF 03 00 01 04 95 01 87 01"),
        );
        let mut headset = Headset::new(mock, T);
        let mut report = Report::new();
        assert!(run(&mut headset, T, T, &mut report).is_err());
        // 2 identité + 1 abonnement refusé, aucune écoute.
        assert_eq!(headset.client().transport().sent().len(), 3);
        assert!(!report.lines.iter().any(|l| l.contains("MAINTENANT")));
    }
}
