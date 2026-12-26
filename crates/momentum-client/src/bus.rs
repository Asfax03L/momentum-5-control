//! Connexion au bus de session.
//!
//! Dans un Flatpak, le bus passe par `xdg-dbus-proxy`, fourni par le système.
//! Avant sa version 0.1.6 (Ubuntu 24.04, Debian 12), il a deux défauts que
//! zbus 6 ne contourne plus (`xdg-dbus-proxy` nos 21 et 46) :
//!
//! - il comprend mal `NEGOTIATE_UNIX_FD` envoyé avec le reste de la poignée
//!   de main ;
//! - il coupe la connexion si les numéros de série des messages n'arrivent
//!   pas en ordre croissant, ce que des envois simultanés ne garantissent pas.
//!
//! Sur ces systèmes, un relais interne parle au proxy à la place de zbus : il
//! répond lui-même qu'aucun descripteur ne passe (le projet n'en envoie pas)
//! et numérote les messages dans l'ordre où ils partent. Ailleurs, zbus se
//! connecte directement.

use std::collections::HashMap;
use std::io::{self, BufRead, Read, Write};
use std::sync::Mutex;

/// En-tête fixe d'un message D-Bus, longueur des champs comprise.
const HEADER: usize = 16;
/// Taille maximale d'un message selon la spécification D-Bus (128 Mio).
const MAX_MESSAGE: usize = 128 * 1024 * 1024;
/// Ligne de poignée de main : bien plus courte en pratique.
const MAX_LINE: u64 = 16 * 1024;

const METHOD_CALL: u8 = 1;
const METHOD_RETURN: u8 = 2;
const ERROR: u8 = 3;
const NO_REPLY_EXPECTED: u8 = 1;
/// Champ d'en-tête `REPLY_SERIAL`.
const REPLY_SERIAL: u8 = 5;

/// Numéros donnés par le relais, et le numéro d'origine des appels qui
/// attendent une réponse.
#[derive(Debug, Default)]
struct Serials {
    last: u32,
    waiting: HashMap<u32, u32>,
}

impl Serials {
    fn assign(&mut self, original: u32, expects_reply: bool) -> u32 {
        // Zéro est interdit par D-Bus.
        self.last = self.last.checked_add(1).unwrap_or(1);
        if expects_reply {
            self.waiting.insert(self.last, original);
        }
        self.last
    }
}

fn invalid(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason.to_string())
}

fn read_u32(bytes: &[u8], at: usize, little: bool) -> Option<u32> {
    let raw: [u8; 4] = bytes.get(at..at.checked_add(4)?)?.try_into().ok()?;
    Some(if little {
        u32::from_le_bytes(raw)
    } else {
        u32::from_be_bytes(raw)
    })
}

fn write_u32(bytes: &mut [u8], at: usize, value: u32, little: bool) {
    let raw = if little {
        value.to_le_bytes()
    } else {
        value.to_be_bytes()
    };
    bytes[at..at + 4].copy_from_slice(&raw);
}

fn is_little(message: &[u8]) -> io::Result<bool> {
    match message.first() {
        Some(b'l') => Ok(true),
        Some(b'B') => Ok(false),
        _ => Err(invalid("ordre des octets D-Bus inconnu")),
    }
}

fn align(at: usize, to: usize) -> usize {
    at.div_ceil(to) * to
}

/// Message entier, ou `None` à la fin de la connexion.
fn read_message(input: &mut impl Read) -> io::Result<Option<Vec<u8>>> {
    let mut message = vec![0; HEADER];
    let mut have = 0;
    while have < HEADER {
        match input.read(&mut message[have..]) {
            Ok(0) if have == 0 => return Ok(None),
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(n) => have += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    let little = is_little(&message)?;
    let size = |at| read_u32(&message, at, little).and_then(|n| usize::try_from(n).ok());
    let (Some(body), Some(fields)) = (size(4), size(12)) else {
        return Err(invalid("longueur de message D-Bus illisible"));
    };
    if body > MAX_MESSAGE || fields > MAX_MESSAGE {
        return Err(invalid("message D-Bus trop long"));
    }
    let total = align(HEADER + fields, 8) + body;
    if total > MAX_MESSAGE {
        return Err(invalid("message D-Bus trop long"));
    }
    message.resize(total, 0);
    input.read_exact(&mut message[HEADER..])?;
    Ok(Some(message))
}

/// Place du numéro auquel une réponse répond.
fn reply_serial_at(message: &[u8], little: bool) -> Option<usize> {
    let end = HEADER.checked_add(usize::try_from(read_u32(message, 12, little)?).ok()?)?;
    let mut at = HEADER;
    while at < end {
        // Champ : code, puis variante (signature d'un caractère, valeur).
        at = align(at, 8);
        let code = *message.get(at)?;
        let (length, kind) = (*message.get(at + 1)?, *message.get(at + 2)?);
        if length != 1 {
            return None;
        }
        at += 4;
        match kind {
            b'u' => {
                at = align(at, 4);
                if code == REPLY_SERIAL {
                    return (at.checked_add(4)? <= end).then_some(at);
                }
                at += 4;
            }
            b's' | b'o' => {
                at = align(at, 4);
                let text = usize::try_from(read_u32(message, at, little)?).ok()?;
                at = at.checked_add(text)?.checked_add(5)?;
            }
            b'g' => at += usize::from(*message.get(at)?) + 2,
            _ => return None,
        }
    }
    None
}

/// Une ligne de la poignée de main, fin de ligne comprise.
fn read_line(input: &mut impl BufRead) -> io::Result<Vec<u8>> {
    let mut line = Vec::new();
    input.by_ref().take(MAX_LINE).read_until(b'\n', &mut line)?;
    if line.ends_with(b"\r\n") {
        Ok(line)
    } else {
        Err(invalid("poignée de main D-Bus interrompue"))
    }
}

/// Poignée de main, une commande à la fois, jusqu'à `BEGIN`.
fn handshake(
    from_client: &mut impl BufRead,
    to_client: &mut impl Write,
    from_bus: &mut impl BufRead,
    to_bus: &mut impl Write,
) -> io::Result<()> {
    loop {
        // L'octet nul du début part avec la première ligne.
        let line = read_line(from_client)?;
        let command = line.strip_prefix(b"\0").unwrap_or(&line);
        if command.starts_with(b"NEGOTIATE_UNIX_FD") {
            to_client.write_all(b"ERROR\r\n")?;
            continue;
        }
        to_bus.write_all(&line)?;
        to_bus.flush()?;
        if command.starts_with(b"BEGIN") {
            return Ok(());
        }
        to_client.write_all(&read_line(from_bus)?)?;
        to_client.flush()?;
    }
}

/// Du programme vers le bus : numéros croissants dans l'ordre d'envoi.
fn pump_to_bus(
    from_client: &mut impl Read,
    to_bus: &mut impl Write,
    serials: &Mutex<Serials>,
) -> io::Result<()> {
    while let Some(mut message) = read_message(from_client)? {
        let little = is_little(&message)?;
        let original =
            read_u32(&message, 8, little).ok_or_else(|| invalid("message sans numéro"))?;
        let expects_reply = message[1] == METHOD_CALL && message[2] & NO_REPLY_EXPECTED == 0;
        let serial = serials
            .lock()
            .map_err(|_| invalid("relais D-Bus arrêté"))?
            .assign(original, expects_reply);
        write_u32(&mut message, 8, serial, little);
        to_bus.write_all(&message)?;
        to_bus.flush()?;
    }
    Ok(())
}

/// Du bus vers le programme : chaque réponse retrouve le numéro d'origine.
fn pump_to_client(
    from_bus: &mut impl Read,
    to_client: &mut impl Write,
    serials: &Mutex<Serials>,
) -> io::Result<()> {
    while let Some(mut message) = read_message(from_bus)? {
        if matches!(message[1], METHOD_RETURN | ERROR) {
            let little = is_little(&message)?;
            if let Some(at) = reply_serial_at(&message, little) {
                let given = read_u32(&message, at, little).unwrap_or(0);
                let original = serials
                    .lock()
                    .map_err(|_| invalid("relais D-Bus arrêté"))?
                    .waiting
                    .remove(&given);
                if let Some(original) = original {
                    write_u32(&mut message, at, original, little);
                }
            }
        }
        to_client.write_all(&message)?;
        to_client.flush()?;
    }
    Ok(())
}

/// Le Flatpak du système (`/.flatpak-info`) est antérieur à la 1.16, donc
/// peut-être accompagné d'un proxy défectueux.
fn needs_relay(flatpak_info: &str) -> bool {
    let version = flatpak_info
        .lines()
        .find_map(|line| line.trim().strip_prefix("flatpak-version="));
    let Some(version) = version else {
        return false;
    };
    let mut parts = version.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    let release = (parts.next().unwrap_or(0), parts.next().unwrap_or(0));
    release < (1, 16)
}

/// Chemin du socket dans `DBUS_SESSION_BUS_ADDRESS`.
fn socket_path(address: &str) -> Option<&str> {
    let path = address
        .split(';')
        .next()?
        .strip_prefix("unix:")?
        .split(',')
        .find_map(|part| part.strip_prefix("path="))?;
    // Caractères échappés : jamais dans un Flatpak (`/run/flatpak/bus`).
    (!path.is_empty() && !path.contains('%')).then_some(path)
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::io::BufReader;
    use std::net::Shutdown;
    use std::os::unix::net::UnixStream;
    use std::sync::Arc;
    use std::thread;

    /// Constructeur de connexion au bus de session.
    pub fn session_builder() -> zbus::connection::Builder<'static> {
        let old_proxy =
            std::fs::read_to_string("/.flatpak-info").is_ok_and(|info| needs_relay(&info));
        if old_proxy {
            let address = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_default();
            if let Some(stream) = socket_path(&address).and_then(|path| relay(path).ok()) {
                return zbus::connection::Builder::unix_stream(stream);
            }
        }
        zbus::connection::Builder::session()
    }

    /// Connexion au bus de session.
    pub async fn session() -> zbus::Result<zbus::Connection> {
        session_builder().build().await
    }

    /// Ouvre le bus à `path` et rend le côté du relais destiné à zbus. Les
    /// fils s'arrêtent avec la connexion, d'un côté comme de l'autre.
    pub(super) fn relay(path: &str) -> io::Result<UnixStream> {
        let bus = UnixStream::connect(path)?;
        let (client, ours) = UnixStream::pair()?;
        let (bus_out, client_out) = (bus.try_clone()?, ours.try_clone()?);
        thread::Builder::new()
            .name("relais-dbus".into())
            .spawn(move || {
                if let Err(e) = run(bus, bus_out, ours, client_out) {
                    eprintln!("relais D-Bus : {e}");
                }
            })?;
        Ok(client)
    }

    fn run(
        bus: UnixStream,
        mut bus_out: UnixStream,
        ours: UnixStream,
        mut client_out: UnixStream,
    ) -> io::Result<()> {
        let mut from_bus = BufReader::new(bus);
        let mut from_client = BufReader::new(ours);
        let started = handshake(
            &mut from_client,
            &mut client_out,
            &mut from_bus,
            &mut bus_out,
        );
        let close = |a: &UnixStream, b: &UnixStream| {
            let _ = a.shutdown(Shutdown::Both);
            let _ = b.shutdown(Shutdown::Both);
        };
        if let Err(e) = started {
            close(&bus_out, &client_out);
            return Err(e);
        }
        let serials = Arc::new(Mutex::new(Serials::default()));
        let back = Arc::clone(&serials);
        let (bus_end, client_end) = (bus_out.try_clone()?, client_out.try_clone()?);
        thread::Builder::new()
            .name("relais-dbus-retour".into())
            .spawn(move || {
                let _ = pump_to_client(&mut from_bus, &mut client_out, &back);
                close(&bus_end, &client_end);
            })?;
        let ended = pump_to_bus(&mut from_client, &mut bus_out, &serials);
        let _ = bus_out.shutdown(Shutdown::Both);
        ended
    }
}

#[cfg(target_os = "linux")]
pub use linux::{session, session_builder};

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// Message sans corps, avec les champs `fields` (déjà alignés).
    fn message(kind: u8, flags: u8, serial: u32, fields: &[u8], body: &[u8]) -> Vec<u8> {
        let mut m = vec![b'l', kind, flags, 1];
        m.extend(u32::try_from(body.len()).unwrap().to_le_bytes());
        m.extend(serial.to_le_bytes());
        m.extend(u32::try_from(fields.len()).unwrap().to_le_bytes());
        m.extend(fields);
        m.resize(align(m.len(), 8), 0);
        m.extend(body);
        m
    }

    /// Champs d'une réponse : destination, signature, puis le numéro.
    fn reply_fields(serial: u32) -> Vec<u8> {
        let mut f = vec![6, 1, b's', 0];
        f.extend(5u32.to_le_bytes());
        f.extend(b":1.42\0");
        f.resize(align(f.len(), 8), 0);
        f.extend([8, 1, b'g', 0, 1, b's', 0]);
        f.resize(align(f.len(), 8), 0);
        f.extend([REPLY_SERIAL, 1, b'u', 0]);
        f.extend(serial.to_le_bytes());
        f
    }

    fn serial_of(m: &[u8]) -> u32 {
        read_u32(m, 8, true).unwrap()
    }

    #[test]
    fn messages_leave_with_increasing_serials_and_replies_find_theirs() {
        let mut out_of_order = message(METHOD_CALL, 0, 12, &[], b"abc");
        out_of_order.extend(message(4, NO_REPLY_EXPECTED, 9, &[], b""));
        out_of_order.extend(message(METHOD_CALL, 0, 7, &[], b""));
        let serials = Mutex::new(Serials::default());
        let mut sent = Vec::new();
        pump_to_bus(&mut Cursor::new(out_of_order), &mut sent, &serials).unwrap();

        let mut sent = Cursor::new(sent);
        let mut seen = Vec::new();
        while let Some(m) = read_message(&mut sent).unwrap() {
            seen.push(serial_of(&m));
        }
        assert_eq!(seen, [1, 2, 3]);

        // Le bus répond au troisième message, puis au premier.
        let mut replies = message(METHOD_RETURN, 0, 50, &reply_fields(3), b"");
        replies.extend(message(ERROR, 0, 51, &reply_fields(1), b"xy"));
        let mut received = Vec::new();
        pump_to_client(&mut Cursor::new(replies), &mut received, &serials).unwrap();
        let mut received = Cursor::new(received);
        let mut answered = Vec::new();
        while let Some(m) = read_message(&mut received).unwrap() {
            let at = reply_serial_at(&m, true).unwrap();
            answered.push((serial_of(&m), read_u32(&m, at, true).unwrap()));
        }
        assert_eq!(answered, [(50, 7), (51, 12)]);
        assert!(serials.lock().unwrap().waiting.is_empty());
    }

    #[test]
    fn a_signal_from_the_bus_is_untouched() {
        let signal = message(4, 0, 3, &reply_fields(1), b"corps");
        let serials = Mutex::new(Serials::default());
        serials.lock().unwrap().assign(77, true);
        let mut received = Vec::new();
        pump_to_client(&mut Cursor::new(signal.clone()), &mut received, &serials).unwrap();
        assert_eq!(received, signal);
    }

    #[test]
    fn the_handshake_goes_one_command_at_a_time_without_descriptors() {
        let client = b"\0AUTH EXTERNAL 31303030\r\nNEGOTIATE_UNIX_FD\r\nBEGIN\r\nmessage";
        let mut from_client = Cursor::new(&client[..]);
        let mut from_bus = Cursor::new(&b"OK 1234deadbeef\r\nsuite"[..]);
        let (mut to_client, mut to_bus) = (Vec::new(), Vec::new());
        handshake(&mut from_client, &mut to_client, &mut from_bus, &mut to_bus).unwrap();
        assert_eq!(to_bus, b"\0AUTH EXTERNAL 31303030\r\nBEGIN\r\n");
        assert_eq!(to_client, b"OK 1234deadbeef\r\nERROR\r\n");
        // Rien de la suite n'est perdu.
        let mut rest = String::new();
        from_client.read_to_string(&mut rest).unwrap();
        assert_eq!(rest, "message");
    }

    #[test]
    fn broken_input_is_an_error_not_a_panic() {
        for bytes in [&b"l"[..], b"x\x01\0\x01", &[b'l'; 16], &[b'B'; 40]] {
            assert!(read_message(&mut Cursor::new(bytes)).is_err());
        }
        let mut huge = message(METHOD_CALL, 0, 1, &[], b"");
        huge[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(read_message(&mut Cursor::new(huge)).is_err());
        // Champs coupés ou de type inconnu : la réponse passe telle quelle.
        for fields in [
            &[5, 1, b'u'][..],
            &[5, 9, b'u', 0, 1, 0, 0, 0],
            &[1, 1, b's', 0, 255, 255, 255, 255],
        ] {
            let m = message(METHOD_RETURN, 0, 1, fields, b"");
            assert_eq!(reply_serial_at(&m, true), None);
        }
        assert!(read_line(&mut Cursor::new(b"OK sans fin")).is_err());
    }

    #[test]
    fn the_relay_is_only_for_old_flatpaks() {
        let info = |v: &str| format!("[Application]\nname=x\n\n[Instance]\nflatpak-version={v}\n");
        for old in ["1.14.6", "1.12.7", "1.15.8"] {
            assert!(needs_relay(&info(old)), "{old}");
        }
        for recent in ["1.16.0", "1.18.4", "2.0"] {
            assert!(!needs_relay(&info(recent)), "{recent}");
        }
        assert!(!needs_relay("[Application]\n"));
    }

    #[test]
    fn the_socket_path_comes_from_the_address() {
        assert_eq!(
            socket_path("unix:path=/run/flatpak/bus"),
            Some("/run/flatpak/bus")
        );
        assert_eq!(socket_path("unix:guid=1,path=/a;tcp:host=b"), Some("/a"));
        for other in ["", "tcp:host=x", "unix:abstract=/tmp/x", "unix:path=/a%20b"] {
            assert_eq!(socket_path(other), None);
        }
    }
}
