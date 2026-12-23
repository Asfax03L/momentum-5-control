//! Fin du service vue par une interface : faux service sur un bus privé,
//! aucun accès au casque ni au service du poste.
#![cfg(target_os = "linux")]

mod common;

use std::process::Command;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;

use momentum_client::{BUS_NAME, Client, ClientError, Event, OBJECT_PATH, Snapshot};
use zbus::object_server::SignalEmitter;

const SCENARIO: &str = "OPENHEADSET_SCENARIO_SERVICE_TEST";
/// Délai large pour une machine lente ; sans suivi du propriétaire, le flux
/// ne finit jamais.
const LIMIT: Duration = Duration::from_secs(2);

struct Fake;

#[zbus::interface(name = "org.openheadset.Control1")]
impl Fake {
    fn snapshot(&self) -> String {
        serde_json::to_string(&Snapshot::default()).unwrap()
    }

    #[zbus(signal)]
    async fn event(emitter: &SignalEmitter<'_>, json: &str) -> zbus::Result<()>;
}

/// Faux service, sans nom sur le bus.
fn service() -> zbus::Connection {
    zbus::block_on(async {
        zbus::connection::Builder::session()
            .serve_at(OBJECT_PATH, Fake)
            .build()
            .await
            .unwrap()
    })
}

fn publish(service: &zbus::Connection, event: &Event) {
    let json = serde_json::to_string(event).unwrap();
    zbus::block_on(async {
        let iface = service
            .object_server()
            .interface::<_, Fake>(OBJECT_PATH)
            .await
            .unwrap();
        Fake::event(iface.signal_emitter(), &json).await.unwrap();
    });
}

/// Événements lus dans un fil, comme les interfaces ; le canal se ferme à la
/// fin du flux.
fn follow(client: &Client) -> Receiver<Event> {
    let events = client.events().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for event in events {
            if tx.send(event).is_err() {
                return;
            }
        }
    });
    rx
}

#[test]
fn service_témoin() {
    // Lancé seulement par l'essai suivant, avec l'adresse du bus privé.
    let Ok(scenario) = std::env::var(SCENARIO) else {
        return;
    };
    let first = service();
    zbus::block_on(first.request_name(BUS_NAME)).unwrap();
    let client = Client::connect().unwrap();
    let events = follow(&client);
    publish(&first, &Event::Searching);
    assert_eq!(events.recv_timeout(LIMIT), Ok(Event::Searching));
    match scenario.as_str() {
        "arret" => {
            zbus::block_on(first.close()).unwrap();
            assert_eq!(
                events.recv_timeout(LIMIT),
                Err(RecvTimeoutError::Disconnected)
            );
            assert!(matches!(
                Client::connect_running(),
                Err(ClientError::NoService)
            ));
        }
        // Relance rapide : les demandes de l'ancien service sont perdues.
        "relance" => {
            let second = service();
            zbus::block_on(async {
                first.release_name(BUS_NAME).await.unwrap();
                second.request_name(BUS_NAME).await.unwrap();
            });
            assert_eq!(
                events.recv_timeout(LIMIT),
                Err(RecvTimeoutError::Disconnected)
            );
            let events = follow(&Client::connect_running().unwrap());
            publish(&second, &Event::Searching);
            assert_eq!(events.recv_timeout(LIMIT), Ok(Event::Searching));
        }
        _ => panic!("scénario inconnu : {scenario}"),
    }
}

/// Un processus par scénario : le client lit l'adresse du bus de session dans
/// l'environnement.
#[test]
fn la_fin_du_service_termine_ses_événements() {
    for scenario in ["arret", "relance"] {
        let bus = common::PrivateBus::start();
        let sortie = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "service_témoin"])
            .env(SCENARIO, scenario)
            .env("DBUS_SESSION_BUS_ADDRESS", bus.address.as_str())
            .env_remove("FLATPAK_ID")
            .output()
            .expect("lancer le processus témoin");
        assert!(sortie.status.success(), "{scenario} : {sortie:?}");
        // Un filtre incorrect de libtest réussirait avec zéro essai.
        assert!(String::from_utf8_lossy(&sortie.stdout).contains("1 passed"));
    }
}
