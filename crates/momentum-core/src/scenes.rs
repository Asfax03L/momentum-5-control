//! Scènes : ensembles nommés de réglages déjà validés, appliqués d'un coup.
//!
//! Fichier `scenes.txt` : un titre `[Nom]` par scène, puis des lignes
//! `réglage = valeur` ; `#` commence un commentaire. Liste fermée de
//! réglages (voir [`KEYS`]) : uniquement des écritures capturées dans l'app
//! puis validées sur le MOMENTUM 5. Priorité du mode audio, langue des
//! invites, profil auditif, connexions et nom en sont exclus.
//!
//! Une scène n'est pas une transaction : ses étapes partent une par une, dans
//! un ordre fixe, et l'application s'arrête à la première erreur. Le rapport
//! dit ce qui a été appliqué, ce qui a échoué et ce qui n'a pas été tenté.

use crate::device::{
    AudioMode, DeviceError, EqState, Headset, HeadsetState, NoiseModeRequest, ProfileSelection,
};
use crate::i18n::{tr, trf};
use crate::place::Place;
use crate::presets::Preset;
use crate::transport::Transport;

/// Longueur maximale d'un nom de scène.
pub const MAX_NAME_CHARS: usize = 32;

/// Réglages acceptés dans une scène, dans l'ordre d'application.
pub const KEYS: [&str; 8] = [
    "son",
    "spatial",
    "bruit",
    "niveau",
    "anti-vent",
    "tactile",
    "egaliseur",
    "basses",
];

/// Exemples écrits dans `scenes.txt` s'il n'existe pas encore.
pub const DEFAULT_SCENES: &str = "\
# Scènes de momentum-ctl-win : un titre [Nom] puis des lignes « réglage = valeur ».
# Réglages possibles :
#   son       = egaliseur | voix | profil   (voix = Speech Clarity)
#   spatial   = on | off                    (audio spatial Dolby Atmos)
#   bruit     = adaptatif | personnalise | arret
#   niveau    = 0 à 100                     (0 = ANC max, 100 = transparence max)
#   anti-vent = on | off
#   tactile   = on | off                    (commandes tactiles)
#   egaliseur = nom d'un préréglage         (exige son = egaliseur)
#   basses    = on | off                    (exige son = egaliseur)
#   auto      = connexion | HH:MM | application:NOM | reseau:NOM
#               | lieu:LATITUDE,LONGITUDE,RAYON
#               (application automatique, facultative : à la connexion du
#               casque, chaque jour à cette heure, au lancement d'un
#               programme, à la connexion du PC à un réseau ou, sous
#               Windows, en arrivant à un lieu, rayon en mètres ; une seule
#               scène par déclenchement)
# Les réglages s'appliquent un par un ; l'application s'arrête à la première erreur.

[Travail]
bruit = adaptatif
anti-vent = off

[Transport]
bruit = personnalise
niveau = 0
anti-vent = on

[Écoute]
son = egaliseur
egaliseur = Neutre
basses = off
bruit = adaptatif
";

/// Mode audio demandé par une scène.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneSound {
    Equalizer,
    SpeechClarity,
    Profile,
}

/// Une étape, dans l'ordre d'application.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Sound(SceneSound),
    Spatial(bool),
    Noise(NoiseModeRequest),
    Level(u8),
    AntiWind(bool),
    Touch(bool),
    Equalizer(String),
    BassBoost(bool),
}

impl Step {
    /// Libellé pour les rapports et l'aperçu, dans la langue de l'interface.
    pub fn label(&self) -> String {
        let on_off = |on: bool| if on { tr("activé") } else { tr("désactivé") };
        match self {
            Step::Sound(SceneSound::Equalizer) => tr("mode audio : égaliseur").to_string(),
            Step::Sound(SceneSound::SpeechClarity) => tr("mode audio : Speech Clarity").to_string(),
            Step::Sound(SceneSound::Profile) => tr("mode audio : profil personnalisé").to_string(),
            Step::Spatial(on) => trf("audio spatial {}", &[&on_off(*on)]),
            Step::Noise(NoiseModeRequest::Adaptive) => tr("bruit : adaptatif").to_string(),
            Step::Noise(NoiseModeRequest::Custom) => tr("bruit : personnalisé").to_string(),
            Step::Noise(NoiseModeRequest::Off) => tr("bruit : arrêt").to_string(),
            Step::Level(level) => trf("niveau ANC ↔ transparence : {}", &[level]),
            Step::AntiWind(on) => trf("anti-vent {}", &[&on_off(*on)]),
            Step::Touch(on) => trf(
                "commandes tactiles {}",
                &[&if *on {
                    tr("actives")
                } else {
                    tr("désactivées")
                }],
            ),
            Step::Equalizer(name) => trf("égaliseur : « {} »", &[name]),
            Step::BassBoost(on) => trf("amplification des basses {}", &[&on_off(*on)]),
        }
    }
}

/// Scène lue dans le fichier. Chaque réglage est facultatif ; au moins un
/// est présent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scene {
    pub name: String,
    pub sound: Option<SceneSound>,
    pub spatial: Option<bool>,
    pub noise: Option<NoiseModeRequest>,
    pub level: Option<u8>,
    pub anti_wind: Option<bool>,
    pub touch: Option<bool>,
    pub equalizer: Option<String>,
    pub bass_boost: Option<bool>,
    /// Application automatique (clé `auto`), facultative.
    pub auto: Option<Trigger>,
}

/// Déclenchement automatique d'une scène.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trigger {
    /// À chaque connexion du casque.
    Connection,
    /// Chaque jour à cette heure locale, si le casque est connecté.
    At { hour: u8, minute: u8 },
    /// Au lancement de ce programme (`firefox`, `firefox.exe`), si le
    /// casque est connecté.
    App(String),
    /// Quand le PC se connecte à ce réseau (nom du Wi-Fi ou du profil
    /// réseau), si le casque est connecté.
    Network(String),
    /// En arrivant à ce lieu, si le casque est connecté (Windows).
    Place(Place),
}

/// Préfixes des déclenchements par programme et par réseau.
const APP_PREFIX: &str = "application:";
const NETWORK_PREFIX: &str = "reseau:";
const PLACE_PREFIX: &str = "lieu:";
/// Longueur maximale d'un nom de programme ou de réseau.
const MAX_TRIGGER_NAME_CHARS: usize = 64;

/// Nom de programme comparable : minuscules, sans `.exe`.
pub fn program_key(name: &str) -> String {
    let lower = name.trim().to_lowercase();
    lower.strip_suffix(".exe").unwrap_or(&lower).to_string()
}

/// Nom de programme ou de réseau valide : non vide, une ligne, borné.
fn trigger_name(value: &str, what: &str) -> Result<String, String> {
    let name = value.trim();
    if name.is_empty()
        || name.chars().count() > MAX_TRIGGER_NAME_CHARS
        || name.chars().any(|c| c.is_control() || c == '#')
    {
        return Err(trf(
            "auto : nom de {} attendu ({} caractères au plus, sans #)",
            &[&what, &MAX_TRIGGER_NAME_CHARS],
        ));
    }
    Ok(name.to_string())
}

impl Trigger {
    /// `connexion` ou `HH:MM`.
    pub fn parse(value: &str) -> Result<Self, String> {
        let value = value.trim();
        if value == "connexion" {
            return Ok(Trigger::Connection);
        }
        if let Some(name) = value.strip_prefix(APP_PREFIX) {
            return trigger_name(name, tr("programme")).map(Trigger::App);
        }
        if let Some(name) = value.strip_prefix(NETWORK_PREFIX) {
            return trigger_name(name, tr("réseau")).map(Trigger::Network);
        }
        if let Some(place) = value.strip_prefix(PLACE_PREFIX) {
            return Place::parse(place).map(Trigger::Place);
        }
        let bad = || {
            tr("auto : connexion, une heure HH:MM (00:00 à 23:59), application:NOM ou reseau:NOM")
                .to_string()
        };
        let (h, m) = value.split_once(':').ok_or_else(bad)?;
        if h.len() != 2 || m.len() != 2 {
            return Err(bad());
        }
        match (h.parse::<u8>(), m.parse::<u8>()) {
            (Ok(hour), Ok(minute)) if hour < 24 && minute < 60 => Ok(Trigger::At { hour, minute }),
            _ => Err(bad()),
        }
    }

    /// Valeur écrite dans `scenes.txt`.
    pub fn code(&self) -> String {
        match self {
            Trigger::Connection => "connexion".to_string(),
            Trigger::At { hour, minute } => format!("{hour:02}:{minute:02}"),
            Trigger::App(name) => format!("{APP_PREFIX}{name}"),
            Trigger::Network(name) => format!("{NETWORK_PREFIX}{name}"),
            Trigger::Place(place) => format!("{PLACE_PREFIX}{}", place.code()),
        }
    }

    /// Même déclenchement (programmes sans tenir compte de la casse ni de
    /// `.exe`, réseaux à la casse près).
    pub fn same(&self, other: &Trigger) -> bool {
        match (self, other) {
            (Trigger::App(a), Trigger::App(b)) => program_key(a) == program_key(b),
            _ => self == other,
        }
    }

    /// Libellé affiché.
    pub fn label(&self) -> String {
        match self {
            Trigger::Connection => tr("à la connexion du casque").to_string(),
            Trigger::At { hour, minute } => {
                trf("chaque jour à {}", &[&format!("{hour:02}:{minute:02}")])
            }
            Trigger::App(name) => trf("au lancement de {}", &[name]),
            Trigger::Network(name) => trf("sur le réseau {}", &[name]),
            Trigger::Place(place) => place.label(),
        }
    }
}

/// Scène à appliquer à la connexion du casque.
pub fn scene_on_connection(scenes: &[Scene]) -> Option<&Scene> {
    scenes.iter().find(|s| s.auto == Some(Trigger::Connection))
}

/// Scènes à lancer pour les programmes qui viennent de démarrer : ceux de
/// `now` absents de `before` (noms comparés par [`program_key`]).
pub fn scenes_for_new_programs<'a>(
    scenes: &'a [Scene],
    before: &[String],
    now: &[String],
) -> Vec<&'a Scene> {
    let before: std::collections::HashSet<String> = before.iter().map(|n| program_key(n)).collect();
    let started: std::collections::HashSet<String> = now
        .iter()
        .map(|n| program_key(n))
        .filter(|k| !before.contains(k))
        .collect();
    scenes
        .iter()
        .filter(
            |s| matches!(&s.auto, Some(Trigger::App(name)) if started.contains(&program_key(name))),
        )
        .collect()
}

/// Scènes à lancer pour les réseaux qui viennent d'être connectés.
pub fn scenes_for_new_networks<'a>(
    scenes: &'a [Scene],
    before: &[String],
    now: &[String],
) -> Vec<&'a Scene> {
    scenes
        .iter()
        .filter(|s| {
            matches!(&s.auto, Some(Trigger::Network(name))
                if now.contains(name) && !before.contains(name))
        })
        .collect()
}

/// Scène prévue à cette heure locale.
pub fn scene_at(scenes: &[Scene], hour: u8, minute: u8) -> Option<&Scene> {
    scenes
        .iter()
        .find(|s| s.auto == Some(Trigger::At { hour, minute }))
}

/// Scène construite avec les seules lectures connues ; la courbe reste sur le PC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapturedScene {
    pub scene: Scene,
    pub preset: Option<Preset>,
}

/// Rien n'est enregistré si le nom ou les lectures ne permettent pas une scène valide.
#[derive(Debug, thiserror::Error)]
pub enum CaptureError {
    #[error("{}", trf("nom refusé : {}", &[&.0]))]
    Name(&'static str),
    #[error("{}", trf("état non enregistrable : {}", &[&.0]))]
    State(String),
    #[error("{}", trf("{} existe déjà ; choisir un autre nom ou autoriser le remplacement", &[&.0]))]
    Exists(String),
    #[error("{0}")]
    File(String),
    #[error("{}", trf("enregistrement impossible : {}", &[&.0]))]
    Io(#[from] std::io::Error),
}

/// Capture pure de l'état déjà relu par le service, sans accès au casque.
/// Les réglages latents (curseur hors mode personnalisé, courbe hors mode
/// égaliseur) sont omis pour ne pas changer de mode à la réapplication.
pub fn from_state(
    name: &str,
    state: &HeadsetState,
    eq: Option<&EqState>,
) -> Result<CapturedScene, CaptureError> {
    let name = validate_name(name).map_err(CaptureError::Name)?;
    let sound = match state.audio_mode {
        Some(AudioMode::Equalizer) => Some(SceneSound::Equalizer),
        Some(AudioMode::SpeechClarity) => Some(SceneSound::SpeechClarity),
        Some(AudioMode::Personalization) => Some(SceneSound::Profile),
        Some(AudioMode::Unknown(_)) | None => None,
    };
    let noise = if !state.noise.anc_enabled {
        NoiseModeRequest::Off
    } else if state.noise.adaptive {
        NoiseModeRequest::Adaptive
    } else {
        NoiseModeRequest::Custom
    };
    let mut scene = Scene {
        name: name.clone(),
        sound,
        spatial: state.spatial_audio,
        noise: Some(noise),
        level: (noise == NoiseModeRequest::Custom).then_some(state.noise.level),
        anti_wind: Some(state.noise.anti_wind),
        touch: state.touch_controls,
        ..Scene::default()
    };
    let preset = if sound == Some(SceneSound::Equalizer) {
        eq.map(|eq| {
            let name = crate::presets::validate_name(&name).map_err(CaptureError::Name)?;
            if eq.gains.is_empty() || eq.gains.iter().any(|&g| eq.check_gain(g).is_err()) {
                return Err(CaptureError::State(
                    tr("courbe d'égaliseur absente ou hors limites").into(),
                ));
            }
            scene.equalizer = Some(name.clone());
            scene.bass_boost = Some(eq.bass_boost);
            Ok(Preset {
                name,
                gains: eq.gains.clone(),
                builtin: false,
                topology: None,
            })
        })
        .transpose()?
    } else {
        None
    };
    check_scene(&scene).map_err(CaptureError::State)?;
    // check_scene ne reçoit normalement que des valeurs déjà bornées par le formulaire.
    if scene.level.is_some_and(|level| level > 100) {
        return Err(CaptureError::State(
            tr("niveau hors limites (0 à 100)").into(),
        ));
    }
    Ok(CapturedScene { scene, preset })
}

impl Scene {
    /// Étapes dans l'ordre fixe d'application. Un niveau sans mode de bruit
    /// impose le mode Personnalisé (le curseur n'agit que dans ce mode).
    pub fn steps(&self) -> Vec<Step> {
        let noise = self.noise.or(self.level.map(|_| NoiseModeRequest::Custom));
        [
            self.sound.map(Step::Sound),
            self.spatial.map(Step::Spatial),
            noise.map(Step::Noise),
            self.level.map(Step::Level),
            self.anti_wind.map(Step::AntiWind),
            self.touch.map(Step::Touch),
            self.equalizer.clone().map(Step::Equalizer),
            self.bass_boost.map(Step::BassBoost),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// Règles de cohérence entre réglages (voir le module).
    fn check(&self) -> Result<(), &'static str> {
        if self.steps().is_empty() {
            return Err(tr("scène vide"));
        }
        if self.level.is_some() && matches!(self.noise, Some(n) if n != NoiseModeRequest::Custom) {
            return Err(tr(tr(
                "« niveau » exige « bruit = personnalise » (ou pas de « bruit »)",
            )));
        }
        if (self.equalizer.is_some() || self.bass_boost.is_some())
            && self.sound != Some(SceneSound::Equalizer)
        {
            return Err(tr(tr(
                "« egaliseur » et « basses » exigent « son = egaliseur » dans la scène",
            )));
        }
        if self.spatial == Some(true) && self.sound == Some(SceneSound::Profile) {
            return Err(tr(tr(
                "« spatial = on » est incompatible avec « son = profil »",
            )));
        }
        Ok(())
    }
}

fn on_off(value: &str) -> Result<bool, &'static str> {
    match value {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(tr("valeur attendue : on ou off")),
    }
}

/// Vérifie un nom de scène.
pub fn validate_name(name: &str) -> Result<String, &'static str> {
    let name = name.trim();
    if name.is_empty() {
        return Err(tr("nom de scène vide"));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(tr("nom de scène trop long (32 caractères au plus)"));
    }
    if name.contains(['[', ']', '=', '#', '\n', '\r']) {
        return Err(tr("caractères [ ] = # interdits dans un nom de scène"));
    }
    Ok(name.to_string())
}

/// Ajoute un réglage à la scène en cours.
fn set_key(scene: &mut Scene, key: &str, value: &str) -> Result<(), String> {
    fn once<T>(slot: &mut Option<T>, value: T, key: &str) -> Result<(), String> {
        if slot.is_some() {
            return Err(trf("« {} » apparaît deux fois", &[&key]));
        }
        *slot = Some(value);
        Ok(())
    }
    let value = value.trim();
    match key {
        "son" => {
            let sound = match value {
                "egaliseur" => SceneSound::Equalizer,
                "voix" => SceneSound::SpeechClarity,
                "profil" => SceneSound::Profile,
                _ => return Err(tr("son : egaliseur, voix ou profil").to_string()),
            };
            once(&mut scene.sound, sound, key)
        }
        "spatial" => once(&mut scene.spatial, on_off(value)?, key),
        "bruit" => {
            let mode = match value {
                "adaptatif" => NoiseModeRequest::Adaptive,
                "personnalise" => NoiseModeRequest::Custom,
                "arret" => NoiseModeRequest::Off,
                _ => return Err(tr("bruit : adaptatif, personnalise ou arret").to_string()),
            };
            once(&mut scene.noise, mode, key)
        }
        "niveau" => match value.parse::<u8>() {
            Ok(level) if level <= 100 => once(&mut scene.level, level, key),
            _ => Err(tr("niveau : nombre entier de 0 à 100").to_string()),
        },
        "anti-vent" => once(&mut scene.anti_wind, on_off(value)?, key),
        "tactile" => once(&mut scene.touch, on_off(value)?, key),
        "egaliseur" => {
            if value.is_empty() {
                return Err(tr("egaliseur : nom de préréglage attendu").to_string());
            }
            once(&mut scene.equalizer, value.to_string(), key)
        }
        "basses" => once(&mut scene.bass_boost, on_off(value)?, key),
        "auto" => once(&mut scene.auto, Trigger::parse(value)?, key),
        _ => Err(trf(
            "réglage inconnu « {} » (possibles : {})",
            &[&key, &(KEYS.join(", "))],
        )),
    }
}

/// Lit le fichier des scènes. Une scène qui contient une erreur est écartée
/// en entier ; les erreurs sont rendues avec leur numéro de ligne.
pub fn parse_scenes(text: &str) -> (Vec<Scene>, Vec<String>) {
    let mut scenes: Vec<Scene> = Vec::new();
    let mut errors = Vec::new();
    // Scène en cours, avec son numéro de ligne et son état (valide ou non).
    let mut current: Option<(usize, Scene, bool)> = None;

    let finish = |current: Option<(usize, Scene, bool)>,
                  scenes: &mut Vec<Scene>,
                  errors: &mut Vec<String>| {
        let Some((line, scene, valid)) = current else {
            return;
        };
        if !valid {
            return;
        }
        if let Err(e) = scene.check() {
            errors.push(trf(
                "ligne {} : scène « {} » : {}",
                &[&line, &scene.name, &e],
            ));
        } else if scenes
            .iter()
            .any(|s| s.name.to_lowercase() == scene.name.to_lowercase())
        {
            errors.push(trf(
                "ligne {} : scène « {} » déjà définie plus haut",
                &[&line, &scene.name],
            ));
        } else if let Some(other) = scene.auto.as_ref().and_then(|t| {
            scenes
                .iter()
                .find(|s| s.auto.as_ref().is_some_and(|o| o.same(t)))
        }) {
            errors.push(trf(
                "ligne {} : scène « {} » : déclenchement déjà utilisé par « {} »",
                &[&line, &scene.name, &other.name],
            ));
        } else {
            scenes.push(scene);
        }
    };

    for (index, raw) in text.lines().enumerate() {
        let number = index + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(title) = line.strip_prefix('[') {
            finish(current.take(), &mut scenes, &mut errors);
            let parsed = title
                .strip_suffix(']')
                .ok_or(tr("titre de scène attendu sous la forme [Nom]"))
                .and_then(validate_name);
            current = Some(match parsed {
                Ok(name) => (
                    number,
                    Scene {
                        name,
                        ..Scene::default()
                    },
                    true,
                ),
                Err(e) => {
                    errors.push(trf("ligne {} : {}", &[&number, &e]));
                    (number, Scene::default(), false)
                }
            });
            continue;
        }
        let Some((_, scene, valid)) = current.as_mut() else {
            errors.push(trf(
                "ligne {} : réglage hors d'une scène (ajouter un titre [Nom] avant)",
                &[&number],
            ));
            continue;
        };
        let result = match line.split_once('=') {
            Some((key, value)) => set_key(scene, key.trim(), value),
            None => Err(tr("ligne attendue : réglage = valeur").to_string()),
        };
        if let Err(e) = result {
            if *valid {
                errors.push(trf(
                    "ligne {} : {} (scène « {} » ignorée)",
                    &[&number, &e, &scene.name],
                ));
            }
            *valid = false;
        }
    }
    finish(current.take(), &mut scenes, &mut errors);
    (scenes, errors)
}

/// Vérifie une scène modifiée dans l'éditeur : nom et cohérence.
pub fn check_scene(scene: &Scene) -> Result<(), String> {
    let name = validate_name(&scene.name).map_err(str::to_string)?;
    if name != scene.name {
        return Err(tr("espaces en trop au début ou à la fin du nom").to_string());
    }
    scene
        .check()
        .map_err(|e| trf("scène « {} » : {}", &[&scene.name, &e]))
}

/// Vérifie toutes les scènes avant l'écriture : chacune valide, noms
/// distincts (sans tenir compte de la casse).
pub fn check_scenes(scenes: &[Scene]) -> Result<(), String> {
    for (i, scene) in scenes.iter().enumerate() {
        check_scene(scene)?;
        if scenes[..i]
            .iter()
            .any(|s| s.name.to_lowercase() == scene.name.to_lowercase())
        {
            return Err(trf("deux scènes s'appellent « {} »", &[&scene.name]));
        }
        if let Some(other) = scene.auto.as_ref().and_then(|t| {
            scenes[..i]
                .iter()
                .find(|s| s.auto.as_ref().is_some_and(|o| o.same(t)))
        }) {
            return Err(trf(
                "« {} » et « {} » ont le même déclenchement automatique",
                &[&other.name, &scene.name],
            ));
        }
    }
    Ok(())
}

/// Texte de `scenes.txt` pour ces scènes : le mode d'emploi des exemples,
/// puis une section par scène, réglages dans l'ordre de [`KEYS`]. Relu par
/// [`parse_scenes`], il redonne les mêmes scènes.
pub fn format_scenes(scenes: &[Scene]) -> String {
    let mut out: String = DEFAULT_SCENES
        .lines()
        .take_while(|l| l.starts_with('#'))
        .map(|l| format!("{l}\n"))
        .collect();
    out.push_str("# Fichier écrit par l'éditeur de scènes (fenêtre, page Scènes).\n");
    let on_off = |b: bool| if b { "on" } else { "off" };
    for scene in scenes {
        out.push_str(&format!("\n[{}]\n", scene.name));
        let mut line = |key: &str, value: &str| out.push_str(&format!("{key} = {value}\n"));
        if let Some(sound) = scene.sound {
            line(
                "son",
                match sound {
                    SceneSound::Equalizer => "egaliseur",
                    SceneSound::SpeechClarity => "voix",
                    SceneSound::Profile => "profil",
                },
            );
        }
        if let Some(on) = scene.spatial {
            line("spatial", on_off(on));
        }
        if let Some(mode) = scene.noise {
            line(
                "bruit",
                match mode {
                    NoiseModeRequest::Adaptive => "adaptatif",
                    NoiseModeRequest::Custom => "personnalise",
                    NoiseModeRequest::Off => "arret",
                },
            );
        }
        if let Some(level) = scene.level {
            line("niveau", &level.to_string());
        }
        if let Some(on) = scene.anti_wind {
            line("anti-vent", on_off(on));
        }
        if let Some(on) = scene.touch {
            line("tactile", on_off(on));
        }
        if let Some(name) = &scene.equalizer {
            line("egaliseur", name);
        }
        if let Some(on) = scene.bass_boost {
            line("basses", on_off(on));
        }
        if let Some(trigger) = &scene.auto {
            line("auto", &trigger.code());
        }
    }
    out
}

/// Cherche une scène par son nom, sans tenir compte de la casse.
pub fn find<'a>(scenes: &'a [Scene], name: &str) -> Option<&'a Scene> {
    let name = name.trim().to_lowercase();
    scenes.iter().find(|s| s.name.to_lowercase() == name)
}

/// Résultat de l'application d'une scène.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SceneReport {
    pub scene: String,
    pub applied: Vec<String>,
    /// Étape en échec et raison.
    pub failed: Option<(String, String)>,
    /// Étapes non tentées après l'échec.
    pub skipped: Vec<String>,
}

/// Compare les seuls champs demandés. Une divergence connue suffit à
/// invalider la scène, même quand un autre champ n'est pas disponible.
pub fn compare_scene(
    scene: &Scene,
    presets: &[Preset],
    state: &HeadsetState,
    eq: Option<&EqState>,
) -> Option<bool> {
    let n = &state.noise;
    let mut complete = true;
    for step in scene.steps() {
        let matches = match step {
            Step::Sound(mode) => state.audio_mode.and_then(|m| match m {
                AudioMode::Unknown(_) => None,
                _ => Some(
                    m == match mode {
                        SceneSound::Equalizer => AudioMode::Equalizer,
                        SceneSound::SpeechClarity => AudioMode::SpeechClarity,
                        SceneSound::Profile => AudioMode::Personalization,
                    },
                ),
            }),
            Step::Spatial(on) => state.spatial_audio.map(|v| v == on),
            Step::Noise(mode) => Some(match mode {
                NoiseModeRequest::Off => !n.anc_enabled,
                NoiseModeRequest::Adaptive => n.anc_enabled && n.adaptive,
                NoiseModeRequest::Custom => n.anc_enabled && !n.adaptive,
            }),
            Step::Level(level) => Some(n.level == level),
            Step::AntiWind(on) => Some(n.anti_wind == on),
            Step::Touch(on) => state.touch_controls.map(|v| v == on),
            Step::BassBoost(on) => eq.map(|v| v.bass_boost == on),
            Step::Equalizer(name) => eq.and_then(|v| {
                let p = presets
                    .iter()
                    .find(|p| p.name.eq_ignore_ascii_case(&name))?;
                let topology = crate::presets::EqTopology::momentum5(v)?;
                p.check_topology(&topology).ok()?;
                Some(p.gains == v.gains)
            }),
        };
        match matches {
            Some(false) => return Some(false),
            None => complete = false,
            Some(true) => {}
        }
    }
    complete.then_some(true)
}

impl SceneReport {
    /// À appeler une seule fois après la dernière étape, avant toute annonce.
    pub fn conclude(
        &self,
        scene: &Scene,
        presets: &[Preset],
        read: Option<(&HeadsetState, Option<&EqState>)>,
    ) -> crate::request::Outcome {
        use crate::request::Outcome;
        if read.is_none() {
            Outcome::Unknown(tr("connexion perdue avant la relecture").into())
        } else if !self.is_complete() {
            Outcome::NotApplied(tr("scène appliquée en partie").into())
        } else {
            match read.and_then(|(state, eq)| compare_scene(scene, presets, state, eq)) {
                Some(true) => Outcome::Applied,
                Some(false) => Outcome::NotApplied(
                    tr("la relecture ne montre pas la valeur demandée (changée ailleurs ?)").into(),
                ),
                None => Outcome::Unknown(tr("Relecture incomplète").into()),
            }
        }
    }

    /// Copie destinée aux anciens clients. Le rapport d'acquittement reste intact.
    pub fn for_display(&self, outcome: &crate::request::Outcome) -> Self {
        use crate::request::Outcome;
        let mut display = self.clone();
        if let Outcome::NotApplied(reason) | Outcome::Unknown(reason) = outcome {
            display
                .failed
                .get_or_insert_with(|| (tr("Relecture finale").into(), reason.clone()));
        }
        display
    }

    /// Toutes les étapes ont été acquittées par le casque. Ce n'est pas une
    /// comparaison avec une relecture : l'appelant relit l'état ensuite.
    pub fn is_complete(&self) -> bool {
        self.failed.is_none()
    }

    /// Phrase courte pour une notification ou un bandeau.
    pub fn summary(&self) -> String {
        match &self.failed {
            None => trf("Scène « {} » appliquée.", &[&self.scene]),
            Some((step, reason)) if step == tr("Relecture finale") => {
                trf("Scène « {} » non confirmée : {}", &[&self.scene, reason])
            }
            Some((step, reason)) => trf(
                "Scène « {} » appliquée en partie : {} sur {} réglages, échec sur « {} » ({}).",
                &[
                    &self.scene,
                    &self.applied.len(),
                    &(self.applied.len() + 1 + self.skipped.len()),
                    step,
                    reason,
                ],
            ),
        }
    }

    /// Rapport détaillé, une ligne par étape.
    pub fn details(&self) -> String {
        let mut out = vec![self.summary()];
        out.extend(self.applied.iter().map(|s| format!("  ✓ {s}")));
        if let Some((step, reason)) = &self.failed {
            out.push(format!("  ✗ {step} : {reason}"));
        }
        out.extend(
            self.skipped
                .iter()
                .map(|s| format!("  – {}", trf("{} (non tenté)", &[s]))),
        );
        out.join("\n")
    }
}

/// Précision ajoutée au rapport quand le profil était déjà sélectionné.
pub const ALREADY_SELECTED_NOTE: &str = "déjà sélectionné à la lecture, rien n'a été écrit";

/// Applique une étape. `sound` est le mode audio fixé par la scène, s'il y
/// en a un. `Ok(Some(précision))` : étape déjà en place, sans écriture.
fn apply_step<T: Transport>(
    headset: &mut Headset<T>,
    step: &Step,
    sound: Option<SceneSound>,
    presets: &[Preset],
) -> Result<Option<&'static str>, String> {
    let err = |e: DeviceError| e.to_string();
    let written = match step {
        Step::Sound(wanted @ (SceneSound::Equalizer | SceneSound::SpeechClarity)) => {
            let speech = *wanted == SceneSound::SpeechClarity;
            let target = if speech {
                AudioMode::SpeechClarity
            } else {
                AudioMode::Equalizer
            };
            // Le casque refuse un mode déjà sélectionné (`0983`, code 80,
            // relevé sur le M5) : mode relu d'abord (`0804`), rien n'est
            // écrit s'il est déjà le bon.
            if headset.audio_mode().map_err(err)? == target {
                return Ok(Some(tr(ALREADY_SELECTED_NOTE)));
            }
            headset.set_speech_clarity(speech).map_err(err)
        }
        Step::Sound(SceneSound::Profile) => match headset.select_sound_profile() {
            Ok(ProfileSelection::AlreadySelectedAtRead) => {
                return Ok(Some(tr(ALREADY_SELECTED_NOTE)));
            }
            Ok(ProfileSelection::WriteAcknowledged) => Ok(()),
            Err(e) => Err(err(e)),
        },
        Step::Spatial(true) => {
            // Le profil personnalisé exclut Dolby Atmos (comme dans l'app) :
            // on n'envoie rien plutôt que de laisser le casque trancher.
            if sound.is_none() && headset.audio_mode().map_err(err)? == AudioMode::Personalization {
                return Err(
                    tr("le profil personnalisé est sélectionné ; ajouter « son = egaliseur » ou « son = voix »")
                        .to_string(),
                );
            }
            headset.set_spatial_audio(true).map_err(err)
        }
        Step::Spatial(false) => headset.set_spatial_audio(false).map_err(err),
        Step::Noise(mode) => headset.set_mode(*mode).map_err(err),
        Step::Level(level) => headset.set_level(*level).map_err(err),
        Step::AntiWind(on) => headset.set_anti_wind(*on).map_err(err),
        Step::Touch(on) => headset.set_touch_controls(*on).map_err(err),
        Step::Equalizer(name) => {
            let preset = presets
                .iter()
                .find(|p| p.name.eq_ignore_ascii_case(name))
                .ok_or_else(|| trf("préréglage « {} » introuvable", &[&name]))?;
            let mut eq = headset.read_eq().map_err(err)?;
            let topology = crate::presets::EqTopology::momentum5(&eq)
                .ok_or_else(|| tr("Topologie de l'égaliseur non disponible.").to_string())?;
            preset.check_topology(&topology).map_err(str::to_string)?;
            headset.set_eq_gains(&mut eq, &preset.gains).map_err(err)
        }
        Step::BassBoost(on) => headset.set_bass_boost(*on).map_err(err),
    };
    written.map(|()| None)
}

/// Applique une scène étape par étape et s'arrête à la première erreur.
/// L'appelant relit ensuite l'état du casque (et, si la session est
/// désynchronisée, la rouvre).
pub fn apply_scene<T: Transport>(
    headset: &mut Headset<T>,
    scene: &Scene,
    presets: &[Preset],
) -> SceneReport {
    let mut report = SceneReport {
        scene: scene.name.clone(),
        applied: Vec::new(),
        failed: None,
        skipped: Vec::new(),
    };
    // Refuser un préréglage non associé avant de changer le mode audio ou
    // tout autre réglage de la scène. Une seconde lecture à l'étape EQ
    // protège encore contre un changement intervenu entre les étapes.
    if let Some(name) = &scene.equalizer {
        let checked = (|| -> Result<(), String> {
            let preset = presets
                .iter()
                .find(|p| p.name.eq_ignore_ascii_case(name))
                .ok_or_else(|| trf("préréglage « {} » introuvable", &[&name]))?;
            if preset.topology.is_none() {
                return Err(tr("Préréglage ancien sans topologie : associez-le explicitement à cet égaliseur avant de l'appliquer.").into());
            }
            let eq = headset.read_eq().map_err(|e| e.to_string())?;
            let topology = crate::presets::EqTopology::momentum5(&eq)
                .ok_or_else(|| tr("Topologie de l'égaliseur non disponible.").to_string())?;
            preset.check_topology(&topology).map_err(str::to_string)
        })();
        if let Err(reason) = checked {
            report.failed = Some((Step::Equalizer(name.clone()).label(), reason));
            report.skipped = scene
                .steps()
                .iter()
                .filter(|s| !matches!(s, Step::Equalizer(_)))
                .map(Step::label)
                .collect();
            return report;
        }
    }
    for step in scene.steps() {
        if report.failed.is_some() {
            report.skipped.push(step.label());
            continue;
        }
        match apply_step(headset, &step, scene.sound, presets) {
            Ok(None) => report.applied.push(step.label()),
            Ok(Some(note)) => report.applied.push(format!("{} ({note})", step.label())),
            Err(reason) => report.failed = Some((step.label(), reason)),
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_compare_only_requested_fields() {
        let mut scene = Scene {
            anti_wind: Some(false),
            ..Default::default()
        };
        let mut state = HeadsetState::default();
        assert_eq!(compare_scene(&scene, &[], &state, None), Some(true));
        scene.touch = Some(true);
        assert_eq!(compare_scene(&scene, &[], &state, None), None);
        state.noise.anti_wind = true;
        assert_eq!(compare_scene(&scene, &[], &state, None), Some(false));
        let scene = Scene {
            equalizer: Some("Neutre".into()),
            ..Default::default()
        };
        let mut presets = crate::presets::builtin_presets(8);
        let mut eq = EqState {
            min_gain: -60,
            max_gain: 60,
            gains: vec![0; 8],
            bass_boost: true,
        };
        assert_eq!(
            compare_scene(&scene, &presets, &state, Some(&eq)),
            Some(true)
        );
        eq.gains[7] = 1;
        assert_eq!(
            compare_scene(&scene, &presets, &state, Some(&eq)),
            Some(false)
        );
        presets[0].topology = None;
        assert_eq!(compare_scene(&scene, &presets, &state, Some(&eq)), None);
    }

    #[test]
    fn automatic_scenes() {
        let text = "[Matin]\nbruit = adaptatif\nauto = 08:30\n\n[Branché]\nanti-vent = on\nauto = connexion\n\n[Doublon]\nanti-vent = off\nauto = connexion\n\n[Mauvaise]\nanti-vent = off\nauto = 8h30\n";
        let (scenes, errors) = parse_scenes(text);
        assert_eq!(scenes.len(), 2, "{errors:?}");
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(errors[0].contains("Doublon") && errors[0].contains("Branché"));
        assert_eq!(scene_on_connection(&scenes).unwrap().name, "Branché");
        assert_eq!(scene_at(&scenes, 8, 30).unwrap().name, "Matin");
        assert!(scene_at(&scenes, 8, 31).is_none());
        // Écrit puis relu : mêmes scènes.
        assert_eq!(parse_scenes(&format_scenes(&scenes)).0, scenes);
        // Deux fois le même déclenchement : refusé avant l'écriture.
        let mut twice = scenes.clone();
        twice[0].auto = Some(Trigger::Connection);
        assert!(check_scenes(&twice).is_err());
        for bad in [
            "24:00",
            "08:60",
            "8:30",
            "connexion2",
            "",
            "application:",
            "reseau:  ",
            "lieu:",
            "lieu:95,0,200",
            "application:a#b",
        ] {
            assert!(Trigger::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn program_and_network_triggers() {
        let text = "[Jeu]\nbruit = arret\nauto = application:Steam.exe\n\n[Bureau]\nbruit = adaptatif\nauto = reseau:Wifi Bureau\n\n[Doublon]\nbruit = arret\nauto = application:steam\n";
        let (scenes, errors) = parse_scenes(text);
        assert_eq!(scenes.len(), 2, "{errors:?}");
        assert!(errors[0].contains("Doublon"), "{errors:?}");
        assert_eq!(parse_scenes(&format_scenes(&scenes)).0, scenes);
        assert_eq!(
            scenes[0].auto.as_ref().unwrap().label(),
            "au lancement de Steam.exe"
        );
        let names = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // Programme démarré entre deux relevés : une fois seulement.
        let started = scenes_for_new_programs(
            &scenes,
            &names(&["explorer.exe"]),
            &names(&["explorer.exe", "STEAM.EXE"]),
        );
        assert_eq!(started.len(), 1);
        assert_eq!(started[0].name, "Jeu");
        assert!(
            scenes_for_new_programs(&scenes, &names(&["steam"]), &names(&["steam.exe"])).is_empty()
        );
        // Réseau : à la connexion, nom exact.
        let joined = scenes_for_new_networks(&scenes, &[], &names(&["Wifi Bureau"]));
        assert_eq!(joined.len(), 1);
        assert!(
            scenes_for_new_networks(&scenes, &names(&["Wifi Bureau"]), &names(&["Wifi Bureau"]))
                .is_empty()
        );
        assert!(scenes_for_new_networks(&scenes, &[], &names(&["wifi bureau"])).is_empty());
    }
    use crate::hex::from_hex;
    use crate::presets::builtin_presets;
    use crate::transport::MockTransport;
    use std::time::Duration;

    const T: Duration = Duration::from_millis(50);

    fn h(s: &str) -> Vec<u8> {
        from_hex(s).unwrap()
    }

    #[test]
    fn default_scenes_are_valid() {
        let (scenes, errors) = parse_scenes(DEFAULT_SCENES);
        assert!(errors.is_empty(), "{errors:?}");
        let names: Vec<&str> = scenes.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Travail", "Transport", "Écoute"]);
    }

    #[test]
    fn steps_follow_a_fixed_order_whatever_the_file_order() {
        let (scenes, errors) = parse_scenes(
            "[Jeu]\nbasses = on\nanti-vent = off\nniveau = 40\nson = egaliseur\nspatial = on\n",
        );
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(
            scenes[0].steps(),
            [
                Step::Sound(SceneSound::Equalizer),
                Step::Spatial(true),
                // Le niveau impose le mode Personnalisé.
                Step::Noise(NoiseModeRequest::Custom),
                Step::Level(40),
                Step::AntiWind(false),
                Step::BassBoost(true),
            ]
        );
    }

    #[test]
    fn invalid_scenes_are_dropped_with_their_line() {
        let text = "\
bruit = arret
[Ok]
tactile = off
[Inconnu]
volume = 10
[Doublon]
bruit = arret
bruit = adaptatif
[Niveau]
bruit = arret
niveau = 10
[Eq]
egaliseur = Neutre
[Atmos]
son = profil
spatial = on
[Vide]
[ok]
tactile = on
[Mauvais
";
        let (scenes, errors) = parse_scenes(text);
        assert_eq!(scenes.len(), 1);
        assert_eq!(scenes[0].name, "Ok");
        let joined = errors.join("\n");
        for expected in [
            "ligne 1 : réglage hors d'une scène",
            "ligne 5 : réglage inconnu « volume »",
            "ligne 8 : « bruit » apparaît deux fois",
            "ligne 9 : scène « Niveau » : « niveau » exige",
            "ligne 12 : scène « Eq » : « egaliseur » et « basses » exigent",
            "ligne 14 : scène « Atmos » : « spatial = on » est incompatible",
            "ligne 17 : scène « Vide » : scène vide",
            "ligne 18 : scène « ok » déjà définie",
            "ligne 20 : titre de scène attendu",
        ] {
            assert!(
                joined.contains(expected),
                "manque « {expected} » dans\n{joined}"
            );
        }
        assert_eq!(errors.len(), 9, "{joined}");
        assert!(find(&scenes, " OK ").is_some());
    }

    #[test]
    fn application_stops_at_the_first_error_and_reports_the_rest() {
        let (scenes, _) =
            parse_scenes("[Transport]\nbruit = personnalise\nniveau = 0\nanti-vent = on\n");
        // Mode Personnalisé (séquence de l'app), puis le niveau est refusé
        // par le casque : l'anti-vent n'est pas envoyé.
        let mock = MockTransport::new()
            .expect(
                &h("FF 03 00 02 04 95 1A 00 03 00"),
                &h("FF 03 00 00 04 95 1B 00"),
            )
            .expect(
                &h("FF 03 00 01 04 95 1A 04 01"),
                &h("FF 03 00 00 04 95 1B 04"),
            )
            .expect(
                &h("FF 03 00 01 04 95 1A 02 00"),
                &h("FF 03 00 01 04 95 1B 82 05"),
            );
        let mut headset = Headset::validated_for_tests(mock, T);
        let report = apply_scene(&mut headset, &scenes[0], &[]);
        assert!(!report.is_complete());
        assert_eq!(report.applied, ["bruit : personnalisé"]);
        assert_eq!(
            report.failed.as_ref().map(|f| f.0.as_str()),
            Some("niveau ANC ↔ transparence : 0")
        );
        assert_eq!(report.skipped, ["anti-vent activé"]);
        assert!(report.summary().contains("1 sur 3 réglages"));
        assert!(headset.client().transport().is_exhausted());
    }

    #[test]
    fn spatial_is_not_sent_while_the_profile_is_selected() {
        let (scenes, _) = parse_scenes("[Film]\nspatial = on\n");
        // Mode audio lu : profil personnalisé (03) ; rien n'est écrit.
        let mock = MockTransport::new().expect(
            &h("FF 03 00 00 04 95 08 04"),
            &h("FF 03 00 02 04 95 09 04 00 03"),
        );
        let mut headset = Headset::validated_for_tests(mock, T);
        let report = apply_scene(&mut headset, &scenes[0], &[]);
        assert!(report.failed.unwrap().1.contains("profil personnalisé"));
        assert!(headset.client().transport().is_exhausted());
    }

    #[test]
    fn unknown_preset_fails_before_any_band_is_written() {
        let (scenes, _) = parse_scenes("[Eq]\nson = egaliseur\negaliseur = Inexistant\n");
        // Le préréglage est refusé avant même de lire ou modifier le mode.
        let mock = MockTransport::new();
        let mut headset = Headset::validated_for_tests(mock, T);
        let report = apply_scene(&mut headset, &scenes[0], &builtin_presets(8));
        assert!(report.applied.is_empty());
        assert!(report.failed.unwrap().1.contains("introuvable"));
        assert!(headset.client().transport().sent().is_empty());
        assert!(headset.client().transport().is_exhausted());
    }

    #[test]
    fn an_audio_mode_already_selected_is_not_written_again() {
        // Sur le M5, `0803` vers le mode courant est refusé (`0983 [80]`) :
        // la scène relit le mode et n'écrit rien.
        let (scenes, _) = parse_scenes("[Eq]\nson = egaliseur\n");
        let mock = MockTransport::new().expect(
            &h("FF 03 00 00 04 95 08 04"),
            &h("FF 03 00 02 04 95 09 04 00 01"),
        );
        let mut headset = Headset::validated_for_tests(mock, T);
        let report = apply_scene(&mut headset, &scenes[0], &[]);
        assert!(report.failed.is_none(), "{report:?}");
        assert_eq!(
            report.applied[0],
            format!("mode audio : égaliseur ({ALREADY_SELECTED_NOTE})")
        );
        assert!(headset.client().transport().is_exhausted());
    }

    #[test]
    fn formatted_scenes_read_back_identically() {
        let (scenes, errors) = parse_scenes(DEFAULT_SCENES);
        assert!(errors.is_empty());
        let mut all = scenes.clone();
        all.push(Scene {
            name: "Tout".into(),
            sound: Some(SceneSound::Equalizer),
            spatial: Some(false),
            noise: Some(NoiseModeRequest::Custom),
            level: Some(35),
            anti_wind: Some(true),
            touch: Some(false),
            equalizer: Some("Mon préréglage".into()),
            bass_boost: Some(true),
            auto: Some(Trigger::At { hour: 7, minute: 5 }),
        });
        let text = format_scenes(&all);
        assert!(text.starts_with("# Scènes de momentum-ctl-win"));
        let (again, errors) = parse_scenes(&text);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(again, all);
    }

    #[test]
    fn editor_checks_names_and_rules() {
        let ok = Scene {
            name: "Calme".into(),
            noise: Some(NoiseModeRequest::Adaptive),
            ..Scene::default()
        };
        assert!(check_scenes(std::slice::from_ref(&ok)).is_ok());
        let twice = [
            ok.clone(),
            Scene {
                name: "CALME".into(),
                ..ok.clone()
            },
        ];
        assert!(check_scenes(&twice).unwrap_err().contains("deux scènes"));
        let empty = Scene {
            name: "Vide".into(),
            ..Scene::default()
        };
        assert!(check_scene(&empty).unwrap_err().contains("scène vide"));
        let bad_name = Scene {
            name: "[x]".into(),
            ..ok.clone()
        };
        assert!(check_scene(&bad_name).is_err());
        let eq_without_sound = Scene {
            name: "Eq".into(),
            equalizer: Some("Neutre".into()),
            ..Scene::default()
        };
        assert!(
            check_scene(&eq_without_sound)
                .unwrap_err()
                .contains("son = egaliseur")
        );
    }

    #[test]
    fn an_already_selected_profile_is_reported_as_such() {
        // 2001 → profil reçu, 3605 → spatial coupé, 0804 → profil déjà actif :
        // aucune écriture, et le rapport le dit.
        let mock = MockTransport::new()
            .expect(
                &from_hex("FF 03 00 00 04 95 20 01").unwrap(),
                &from_hex("FF 03 00 01 04 95 21 01 02").unwrap(),
            )
            .expect(
                &from_hex("FF 03 00 00 04 95 36 05").unwrap(),
                &from_hex("FF 03 00 01 04 95 37 05 00").unwrap(),
            )
            .expect(
                &from_hex("FF 03 00 00 04 95 08 04").unwrap(),
                &from_hex("FF 03 00 02 04 95 09 04 00 03").unwrap(),
            );
        let mut headset = Headset::validated_for_tests(mock, Duration::from_millis(20));
        let scene = Scene {
            name: "Profil".into(),
            sound: Some(SceneSound::Profile),
            ..Scene::default()
        };
        let report = apply_scene(&mut headset, &scene, &[]);
        assert!(report.is_complete());
        assert_eq!(
            report.applied,
            [format!(
                "mode audio : profil personnalisé ({ALREADY_SELECTED_NOTE})"
            )]
        );
        assert!(headset.client().transport().is_exhausted());
    }
}
