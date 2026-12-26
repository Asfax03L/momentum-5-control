//! Lieux des scènes automatiques (Rust pur) : un point et un rayon, écrits
//! `lieu:48.8584,2.2945,200` dans `scenes.txt`. Le lieu et la position
//! restent sur le PC : jamais journalisés, ni montrés dans un libellé.

use crate::i18n::{tr, trf};

/// Rayon par défaut et bornes, en mètres. Sous 50 m, la position par Wi-Fi
/// n'est pas assez précise.
const DEFAULT_RADIUS: u32 = 200;
const RADIUS: std::ops::RangeInclusive<u32> = 50..=50_000;
/// Marge minimale pour considérer un lieu quitté, en mètres.
const LEAVE_MARGIN: f64 = 50.0;
const EARTH_RADIUS: f64 = 6_371_000.0;

/// Un point (dix-millièmes de degré, environ 11 m) et un rayon en mètres.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Place {
    latitude: i32,
    longitude: i32,
    radius: u32,
}

/// Position du PC : degrés, et précision annoncée en mètres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    pub latitude: f64,
    pub longitude: f64,
    pub accuracy: f64,
}

fn degrees(text: &str, limit: f64) -> Option<i32> {
    let value: f64 = text.trim().parse().ok()?;
    // La conversion est exacte : au plus 1 800 000.
    (value.is_finite() && value.abs() <= limit).then(|| (value * 10_000.0).round() as i32)
}

impl Place {
    /// `latitude, longitude` puis, au choix, le rayon en mètres.
    pub fn parse(text: &str) -> Result<Self, String> {
        let bad = || {
            trf(
                "lieu : latitude, longitude, rayon en mètres ({} à {}), par exemple 48.8584, 2.2945, 200",
                &[RADIUS.start(), RADIUS.end()],
            )
        };
        let mut parts = text.split(',');
        let place = (|| {
            Some(Self {
                latitude: degrees(parts.next()?, 90.0)?,
                longitude: degrees(parts.next()?, 180.0)?,
                radius: match parts.next() {
                    None => DEFAULT_RADIUS,
                    Some(radius) => radius.trim().parse().ok()?,
                },
            })
        })()
        .ok_or_else(bad)?;
        if parts.next().is_some() || !RADIUS.contains(&place.radius) {
            return Err(bad());
        }
        Ok(place)
    }

    /// Lieu autour de la position actuelle, avec un rayon adapté à sa
    /// précision.
    pub fn around(position: &Position) -> Option<Self> {
        let radius = (position.accuracy * 1.5).max(f64::from(DEFAULT_RADIUS));
        if !position.accuracy.is_finite() || radius > f64::from(*RADIUS.end()) {
            return None;
        }
        Some(Self {
            latitude: degrees(&position.latitude.to_string(), 90.0)?,
            longitude: degrees(&position.longitude.to_string(), 180.0)?,
            radius: radius.round() as u32,
        })
    }

    /// Texte relu par [`Place::parse`].
    pub fn code(&self) -> String {
        format!(
            "{:.4},{:.4},{}",
            f64::from(self.latitude) / 10_000.0,
            f64::from(self.longitude) / 10_000.0,
            self.radius
        )
    }

    /// Libellé sans coordonnées.
    pub fn label(&self) -> String {
        trf("en arrivant à un lieu (rayon {} m)", &[&self.radius])
    }

    /// Distance en mètres (haversine).
    fn distance(&self, position: &Position) -> f64 {
        let latitude = (f64::from(self.latitude) / 10_000.0).to_radians();
        let longitude = (f64::from(self.longitude) / 10_000.0).to_radians();
        let there = position.latitude.to_radians();
        let half_lat = ((there - latitude) / 2.0).sin();
        let half_lon = ((position.longitude.to_radians() - longitude) / 2.0).sin();
        let a = half_lat * half_lat + latitude.cos() * there.cos() * half_lon * half_lon;
        2.0 * EARTH_RADIUS * a.sqrt().min(1.0).asin()
    }
}

/// Suivi des arrivées. Le premier relevé ne déclenche rien ; une position
/// trop vague laisse tout en l'état.
#[derive(Debug, Default)]
pub struct Arrivals {
    inside: Vec<(Place, Option<bool>)>,
}

impl Arrivals {
    /// Lieux où l'on vient d'arriver, parmi `places`.
    pub fn observe(&mut self, places: &[Place], position: &Position) -> Vec<Place> {
        self.inside.retain(|(place, _)| places.contains(place));
        for place in places {
            if !self.inside.iter().any(|(known, _)| known == place) {
                self.inside.push((*place, None));
            }
        }
        let mut arrived = Vec::new();
        for (place, inside) in &mut self.inside {
            let radius = f64::from(place.radius);
            let distance = place.distance(position);
            let precise = position.accuracy <= radius.max(100.0) * 2.0;
            if !distance.is_finite() || !precise {
                continue;
            }
            if distance <= radius {
                if *inside == Some(false) {
                    arrived.push(*place);
                }
                *inside = Some(true);
            } else if distance > radius + position.accuracy.max(LEAVE_MARGIN) {
                *inside = Some(false);
            }
        }
        arrived
    }
}

/// Raison montrée quand la position n'est pas lisible.
pub fn unavailable() -> String {
    tr("Position indisponible : autorisez la localisation pour les applications de bureau, dans les paramètres de confidentialité de Windows.").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(latitude: f64, longitude: f64, accuracy: f64) -> Position {
        Position {
            latitude,
            longitude,
            accuracy,
        }
    }

    #[test]
    fn places_are_written_and_read_back() {
        for (text, code) in [
            ("48.8584, 2.2945, 200", "48.8584,2.2945,200"),
            ("-33.85681,151.2153", "-33.8568,151.2153,200"),
            ("0,-0.0001,50000", "0.0000,-0.0001,50000"),
        ] {
            let place = Place::parse(text).unwrap();
            assert_eq!(place.code(), code);
            assert_eq!(Place::parse(&place.code()), Ok(place));
            assert!(!place.label().contains('.'), "aucune coordonnée affichée");
        }
        for bad in [
            "",
            "48.8",
            "91,0",
            "0,181",
            "a,b",
            "NaN,0",
            "inf,0",
            "1,2,49",
            "1,2,50001",
            "1,2,3.5",
            "1,2,200,4",
            "1,2,-200",
        ] {
            assert!(Place::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn distances_are_right() {
        // Un degré de latitude : environ 111,2 km.
        let place = Place::parse("48,2").unwrap();
        assert!((place.distance(&at(49.0, 2.0, 0.0)) - 111_195.0).abs() < 5.0);
        // De part et d'autre du 180e méridien : voisins.
        let place = Place::parse("0,179.9999").unwrap();
        assert!(place.distance(&at(0.0, -179.9999, 0.0)) < 30.0);
    }

    #[test]
    fn only_an_arrival_triggers() {
        let place = Place::parse("48,2,200").unwrap();
        let (here, far) = (at(48.0, 2.0, 30.0), at(48.1, 2.0, 30.0));
        let mut arrivals = Arrivals::default();
        // Déjà sur place au démarrage : rien.
        assert!(arrivals.observe(&[place], &here).is_empty());
        assert!(arrivals.observe(&[place], &far).is_empty());
        assert_eq!(arrivals.observe(&[place], &here), [place]);
        assert!(arrivals.observe(&[place], &here).is_empty());
        // Au bord (environ 222 m) : ni départ, ni nouvelle arrivée.
        assert!(
            arrivals
                .observe(&[place], &at(48.002, 2.0, 30.0))
                .is_empty()
        );
        assert!(arrivals.observe(&[place], &here).is_empty());
        // Position trop vague : ignorée.
        assert!(
            arrivals
                .observe(&[place], &at(48.1, 2.0, 5_000.0))
                .is_empty()
        );
        assert!(arrivals.observe(&[place], &here).is_empty());
        assert!(
            arrivals
                .observe(&[place], &at(48.1, 2.0, f64::NAN))
                .is_empty()
        );
        // Lieu modifié : nouveau premier relevé.
        let other = Place::parse("48,2,300").unwrap();
        assert!(arrivals.observe(&[other], &here).is_empty());
    }

    #[test]
    fn a_place_can_be_made_from_the_current_position() {
        assert_eq!(
            Place::around(&at(48.0, 2.0, 40.0)).unwrap().code(),
            "48.0000,2.0000,200"
        );
        assert_eq!(
            Place::around(&at(48.0, 2.0, 400.0)).unwrap().code(),
            "48.0000,2.0000,600"
        );
        assert_eq!(Place::around(&at(48.0, 2.0, 90_000.0)), None);
        assert_eq!(Place::around(&at(f64::NAN, 2.0, 40.0)), None);
    }
}
