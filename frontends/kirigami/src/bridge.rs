//! Pont Rust ↔ QML : l'objet `Headset` vu par l'interface Kirigami.
//!
//! Client du service `momentum-daemon` (API D-Bus `org.openheadset.Control1`,
//! [`momentum_client`]), seul propriétaire de la connexion au casque : la
//! fenêtre peut s'ouvrir et se fermer sans couper le casque, et `ctl` ou une
//! autre interface restent utilisables en même temps. Le service démarre
//! tout seul au premier appel (activation D-Bus).
//!
//! L'objet recopie dans ses propriétés ce que calculent les modèles de vue
//! de `momentum-core` : toutes les interfaces affichent les mêmes valeurs,
//! avec les mêmes règles. Une valeur n'est présentée qu'une fois relue sur
//! le casque ; `busy` indique qu'une commande attend sa confirmation.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
    }

    unsafe extern "C++" {
        include!("momentum-kirigami/src/identity.h");
        /// Nom, fichier .desktop et icône de l'application (identity.cpp).
        fn openheadset_set_identity();
        /// Thème demandé à Qt : 0 système, 1 clair, 2 sombre (identity.cpp).
        fn openheadset_set_color_scheme(scheme: i32);
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        // État de la connexion.
        #[qproperty(QString, reconnect_notice)]
        #[qproperty(bool, can_reconnect)]
        #[qproperty(bool, connected)]
        #[qproperty(bool, writable)]
        #[qproperty(bool, busy)]
        #[qproperty(QString, title)]
        #[qproperty(QString, connection)]
        #[qproperty(QString, waiting_title)]
        #[qproperty(QString, waiting)]
        #[qproperty(QString, banner)]
        #[qproperty(bool, banner_warning)]
        #[qproperty(i32, battery)]
        #[qproperty(QString, battery_text)]
        #[qproperty(QString, stream)]
        #[qproperty(QString, headset_status)]
        #[qproperty(QString, model)]
        #[qproperty(QString, firmware)]
        // Contrôle du bruit.
        #[qproperty(QStringList, noise_modes)]
        #[qproperty(i32, noise_mode)]
        #[qproperty(i32, level)]
        #[qproperty(bool, anti_wind)]
        // Interrupteurs : valeur et disponibilité (lu et modifiable).
        #[qproperty(bool, spatial)]
        #[qproperty(bool, spatial_enabled)]
        #[qproperty(QString, spatial_reason)]
        #[qproperty(bool, head_tracking)]
        #[qproperty(bool, head_tracking_enabled)]
        #[qproperty(QString, head_tracking_reason)]
        #[qproperty(bool, touch)]
        #[qproperty(bool, touch_enabled)]
        #[qproperty(QString, touch_reason)]
        #[qproperty(bool, multipoint)]
        #[qproperty(bool, multipoint_enabled)]
        #[qproperty(QString, multipoint_reason)]
        #[qproperty(bool, smart_pause)]
        #[qproperty(bool, smart_pause_enabled)]
        #[qproperty(QString, smart_pause_reason)]
        #[qproperty(bool, auto_answer)]
        #[qproperty(bool, auto_answer_enabled)]
        #[qproperty(bool, comfort)]
        #[qproperty(bool, comfort_enabled)]
        #[qproperty(bool, transparency_pause)]
        #[qproperty(bool, transparency_pause_enabled)]
        #[qproperty(bool, battery_protection)]
        #[qproperty(bool, battery_protection_enabled)]
        #[qproperty(QStringList, auto_off_labels)]
        #[qproperty(i32, auto_off)]
        #[qproperty(bool, auto_off_enabled)]
        #[qproperty(QStringList, sidetone_labels)]
        #[qproperty(i32, sidetone)]
        #[qproperty(bool, sidetone_enabled)]
        #[qproperty(QStringList, prompt_modes)]
        #[qproperty(i32, prompt_mode)]
        #[qproperty(bool, prompts_enabled)]
        #[qproperty(i32, prompt_volume)]
        #[qproperty(bool, prompt_volume_enabled)]
        #[qproperty(QString, headset_name)]
        #[qproperty(bool, rename_enabled)]
        // Son.
        #[qproperty(QStringList, audio_modes)]
        #[qproperty(i32, audio_mode)]
        #[qproperty(bool, modes_enabled)]
        #[qproperty(bool, profile_available)]
        #[qproperty(QStringList, preset_names)]
        #[qproperty(i32, preset_index)]
        /// Préréglage personnel appliqué (supprimable), vide sinon.
        #[qproperty(QString, user_preset)]
        /// Résultat de la dernière action sur les préréglages et courbes.
        #[qproperty(QString, eq_notice)]
        #[qproperty(QString, guided_state)]
        #[qproperty(QString, slider_notice)]
        #[qproperty(u64, edit_epoch)]
        #[qproperty(bool, legacy_presets)]
        #[qproperty(bool, ab_ready)]
        #[qproperty(QString, ab_label)]
        #[qproperty(bool, bass_boost)]
        #[qproperty(i32, band_count)]
        #[qproperty(f64, min_gain)]
        #[qproperty(f64, max_gain)]
        // Change à chaque relecture de l'égaliseur (rafraîchit les curseurs).
        #[qproperty(i32, eq_revision)]
        // Icône de la zone de notification présente : fermer la fenêtre la
        // cache au lieu de quitter.
        #[qproperty(bool, tray_available)]
        // Démarré par `--cache` (ouverture de session) : fenêtre cachée.
        #[qproperty(bool, start_hidden)]
        // Page ouverte au démarrage (`--page son`…, noms de WinUI), pour les essais.
        #[qproperty(QString, start_page)]
        // Appareils appairés au casque (lus par `connection_*`).
        #[qproperty(i32, connection_count)]
        #[qproperty(i32, connection_revision)]
        // Scènes (`scenes.txt`) et résultat de la dernière appliquée.
        #[qproperty(QStringList, scene_names)]
        #[qproperty(QStringList, scene_previews)]
        #[qproperty(QString, scene_problems)]
        // Éditeur de scènes (brouillon de scenes.txt).
        #[qproperty(QStringList, scene_edit_names)]
        #[qproperty(i32, scene_edit_selected)]
        #[qproperty(bool, scene_edit_dirty)]
        #[qproperty(bool, scene_edit_can_save)]
        #[qproperty(QString, scene_edit_preview)]
        #[qproperty(QString, scene_edit_notice)]
        #[qproperty(QStringList, scene_eq_choices)]
        #[qproperty(QStringList, scene_sound_choices)]
        #[qproperty(QStringList, scene_switch_choices)]
        #[qproperty(QStringList, scene_noise_choices)]
        #[qproperty(QString, scene_form_name)]
        #[qproperty(i32, scene_form_sound)]
        #[qproperty(i32, scene_form_spatial)]
        #[qproperty(i32, scene_form_noise)]
        #[qproperty(QString, scene_form_level)]
        #[qproperty(i32, scene_form_anti_wind)]
        #[qproperty(i32, scene_form_touch)]
        #[qproperty(i32, scene_form_equalizer)]
        #[qproperty(i32, scene_form_bass)]
        #[qproperty(i32, scene_form_auto)]
        #[qproperty(QString, scene_form_auto_time)]
        #[qproperty(QStringList, scene_auto_choices)]
        #[qproperty(QString, scene_result)]
        #[qproperty(bool, scene_result_ok)]
        #[qproperty(bool, scene_pending)]
        #[qproperty(QString, scenes_url)]
        // Historique de la batterie (fichier tenu par le service).
        #[qproperty(QStringList, battery_spans)]
        #[qproperty(i32, battery_span)]
        #[qproperty(QString, battery_current)]
        #[qproperty(QString, battery_estimate)]
        #[qproperty(QString, battery_axis)]
        #[qproperty(QStringList, battery_details)]
        // Autonomie mesurée et derniers événements du journal.
        #[qproperty(QStringList, battery_autonomy)]
        #[qproperty(QStringList, battery_usage)]
        #[qproperty(QStringList, journal_lines)]
        // Notifications au choix (notifications.txt, lu par le service).
        #[qproperty(bool, notify_low_battery)]
        #[qproperty(bool, notify_connection)]
        #[qproperty(bool, notify_idle)]
        #[qproperty(bool, notify_full)]
        #[qproperty(i32, battery_revision)]
        // Page « Connexion et audio » : change à chaque mise à jour.
        #[qproperty(i32, audio_revision)]
        #[qproperty(QStringList, codec_labels)]
        #[qproperty(i32, codec_index)]
        #[qproperty(bool, codec_enabled)]
        #[qproperty(bool, audio_reading)]
        // Thème choisi : -1 aucun (système), 0 clair, 1 sombre.
        #[qproperty(i32, theme_choice)]
        /// Langue enregistrée : 0 système, 1 français, 2 anglais.
        #[qproperty(i32, language_choice)]
        #[qproperty(QString, language_notice)]
        // Assistant de premier lancement affiché ; son essai
        // (`--demo --essai-assistant`, CI seulement).
        #[qproperty(bool, assistant_open)]
        #[qproperty(bool, assistant_test)]
        // Avis de nouvelle version : choix (désactivé par défaut), lecture
        // possible (ni démonstration, ni Flatpak sans réseau), texte de la
        // dernière vérification, page de la publication plus récente.
        #[qproperty(bool, update_enabled)]
        #[qproperty(bool, update_possible)]
        #[qproperty(QString, update_text)]
        #[qproperty(QString, update_url)]
        #[qproperty(QString, settings_notice)]
        #[qproperty(bool, settings_ready)]
        // Lancement à l'ouverture de session.
        #[qproperty(bool, autostart)]
        // Lancé dans le bac à sable Flatpak (Configuration du système hors
        // d'atteinte).
        #[qproperty(bool, sandboxed)]
        // Panneau rapide (clic sur l'icône) : contenu choisi dans
        // `panneau.txt`, le même fichier que sous Windows.
        #[qproperty(bool, panel_noise)]
        #[qproperty(bool, panel_level)]
        #[qproperty(bool, panel_profile)]
        #[qproperty(bool, panel_media)]
        #[qproperty(QStringList, panel_scenes)]
        #[qproperty(QString, panel_notice)]
        // Profil personnalisé : actif, et basculable (lu, modifiable).
        #[qproperty(bool, profile_on)]
        #[qproperty(bool, profile_toggle_enabled)]
        // Essai de l'interface (`--demo --essai-interface`, CI seulement).
        #[qproperty(bool, self_test)]
        type Headset = super::HeadsetRust;

        /// Montrer la fenêtre (menu de l'icône, deuxième lancement).
        #[qsignal]
        fn show_requested(self: Pin<&mut Headset>);
        /// Clic sur l'icône de la zone de notification : panneau rapide.
        #[qsignal]
        fn panel_requested(self: Pin<&mut Headset>);
        /// « Quitter » dans le menu de l'icône.
        #[qsignal]
        fn quit_requested(self: Pin<&mut Headset>);
        /// Demande d'ouvrir la fenêtre sur la page Égaliseur (menu).
        #[qsignal]
        fn equalizer_requested(self: Pin<&mut Headset>);

        /// Gain de la bande `index`, en dB.
        /// Texte du QML dans la langue de l'interface (catalogue commun).
        #[qinvokable]
        fn tr(self: &Headset, text: &QString) -> QString;
        #[qinvokable]
        fn band_gain(self: &Headset, index: i32) -> f64;
        /// Fréquence de la bande `index` (« 325 Hz »).
        #[qinvokable]
        fn band_label(self: &Headset, index: i32) -> QString;

        #[qinvokable]
        fn set_noise_mode_index(self: Pin<&mut Headset>, index: i32);
        #[qinvokable]
        fn send_level(self: Pin<&mut Headset>, level: i32);
        #[qinvokable]
        fn reconnect_headset(self: Pin<&mut Headset>);
        #[qinvokable]
        fn send_anti_wind(self: Pin<&mut Headset>, on: bool);
        #[qinvokable]
        fn send_spatial(self: Pin<&mut Headset>, on: bool);
        #[qinvokable]
        fn send_head_tracking(self: Pin<&mut Headset>, on: bool);
        #[qinvokable]
        fn send_touch(self: Pin<&mut Headset>, on: bool);
        #[qinvokable]
        fn send_multipoint(self: Pin<&mut Headset>, on: bool);
        #[qinvokable]
        fn send_smart_pause(self: Pin<&mut Headset>, on: bool);
        #[qinvokable]
        fn send_auto_answer(self: Pin<&mut Headset>, on: bool);
        #[qinvokable]
        fn send_comfort(self: Pin<&mut Headset>, on: bool);
        #[qinvokable]
        fn send_transparency_pause(self: Pin<&mut Headset>, on: bool);
        #[qinvokable]
        fn send_battery_protection(self: Pin<&mut Headset>, on: bool);
        #[qinvokable]
        fn send_auto_off_index(self: Pin<&mut Headset>, index: i32);
        #[qinvokable]
        fn send_sidetone_index(self: Pin<&mut Headset>, index: i32);
        #[qinvokable]
        fn send_prompt_mode_index(self: Pin<&mut Headset>, index: i32);
        /// Volume des invites en % (échelle de l'app).
        #[qinvokable]
        fn send_prompt_volume(self: Pin<&mut Headset>, percent: i32);
        /// Renomme le casque ; renvoie pourquoi le nom est refusé (vide si
        /// envoyé).
        #[qinvokable]
        fn rename(self: Pin<&mut Headset>, name: QString) -> QString;
        #[qinvokable]
        fn send_audio_mode_index(self: Pin<&mut Headset>, index: i32);
        #[qinvokable]
        fn send_band(self: Pin<&mut Headset>, index: i32, db: f64);
        #[qinvokable]
        fn send_bass_boost(self: Pin<&mut Headset>, on: bool);
        #[qinvokable]
        fn send_flat(self: Pin<&mut Headset>);
        #[qinvokable]
        fn apply_preset_index(self: Pin<&mut Headset>, index: i32);
        /// Enregistre la courbe du casque comme préréglage personnel ;
        /// `true` si c'est fait.
        #[qinvokable]
        fn save_preset(self: Pin<&mut Headset>, name: QString) -> bool;
        #[qinvokable]
        fn bind_legacy_presets(self: Pin<&mut Headset>);
        /// Actions locales de l'assistant EQ, aucune nouvelle commande GAIA.
        #[qinvokable]
        fn guided_action(self: Pin<&mut Headset>, action: i32);
        #[qinvokable]
        fn guided_save(self: Pin<&mut Headset>, name: QString) -> bool;
        #[qinvokable]
        fn delete_user_preset(self: Pin<&mut Headset>);
        /// Gains saisis en dB (« -3,5 ; -1 ; … ») ; `true` si envoyés.
        #[qinvokable]
        fn apply_gains_text(self: Pin<&mut Headset>, text: QString) -> bool;
        /// Exporte la courbe dans Documents.
        #[qinvokable]
        fn export_curve(self: Pin<&mut Headset>);
        /// Importe une courbe (URL `file://` de la boîte de dialogue).
        #[qinvokable]
        fn import_curve(self: Pin<&mut Headset>, url: QString);
        /// Exporte le profil auditif dans Documents (par le service).
        #[qinvokable]
        fn export_profile(self: Pin<&mut Headset>);
        #[qinvokable]
        fn remember_a(self: Pin<&mut Headset>);
        #[qinvokable]
        fn toggle_ab(self: Pin<&mut Headset>);

        #[qinvokable]
        fn connection_name(self: &Headset, index: i32) -> QString;
        /// « Connecté », « Non connecté », « Connecté (ce PC) ».
        #[qinvokable]
        fn connection_status(self: &Headset, index: i32) -> QString;
        /// « Connecter » ou « Déconnecter ».
        #[qinvokable]
        fn connection_action(self: &Headset, index: i32) -> QString;
        /// Vrai si le bouton connecte l'appareil, faux s'il le déconnecte.
        #[qinvokable]
        fn connection_connects(self: &Headset, index: i32) -> bool;
        /// Faux pour ce PC et en lecture seule.
        #[qinvokable]
        fn connection_can_act(self: &Headset, index: i32) -> bool;
        #[qinvokable]
        fn toggle_connection(self: Pin<&mut Headset>, index: i32);

        /// Relit `scenes.txt` (créé avec des exemples s'il manque).
        #[qinvokable]
        fn reload_scenes(self: Pin<&mut Headset>);
        /// Enregistre uniquement les lectures connues, sans commande au service.
        #[qinvokable]
        fn save_current_scene(self: Pin<&mut Headset>, name: QString, replace: bool);
        #[qinvokable]
        fn apply_scene(self: Pin<&mut Headset>, index: i32);
        #[qinvokable]
        fn scene_edit_select(self: Pin<&mut Headset>, index: i32);
        /// « nouvelle », « dupliquer », « supprimer », « monter »,
        /// « descendre », « enregistrer », « annuler ».
        #[qinvokable]
        fn scene_edit_action(self: Pin<&mut Headset>, action: QString);
        /// Formulaire saisi : nom, niveau, puis les choix des listes
        /// (mode audio, spatial, bruit, anti-vent, tactile, égaliseur,
        /// basses, automatique) séparés par des virgules ; `auto_time` :
        /// heure `HH:MM` d'une scène quotidienne.
        #[qinvokable]
        fn set_scene_form(
            self: Pin<&mut Headset>,
            name: QString,
            level: QString,
            choices: QString,
            auto_time: QString,
        );

        /// Relit l'historique de la batterie sur la période choisie.
        #[qinvokable]
        fn reload_battery(self: Pin<&mut Headset>, span: i32);
        /// Lignes d'une partie de la page « Connexion et audio » :
        /// `constats` (« ⚠ texte »), `pilotage`, `systeme`, `flux`
        /// (« libellé : valeur » puis la source après une tabulation).
        #[qinvokable]
        fn audio_rows(self: &Headset, section: QString) -> QStringList;
        /// Relit uniquement le graphe PipeWire sur un fil séparé.
        #[qinvokable]
        fn reload_audio(self: Pin<&mut Headset>);
        /// Choix du codec Bluetooth (PipeWire) : réglage du PC, relu.
        #[qinvokable]
        fn send_codec_index(self: Pin<&mut Headset>, index: i32);
        /// Copie `batterie.csv` dans Documents ; message à afficher.
        #[qinvokable]
        fn export_battery(self: &Headset) -> QString;
        /// Efface l'historique (fait par le service) puis le relit.
        #[qinvokable]
        fn clear_battery(self: Pin<&mut Headset>) -> QString;
        /// Copie `journal.csv` dans Documents ; message à afficher.
        #[qinvokable]
        fn export_journal(self: &Headset) -> QString;
        /// Efface le journal (fait par le service) puis le relit.
        #[qinvokable]
        fn clear_journal(self: Pin<&mut Headset>) -> QString;
        /// Notification au choix : 0 batterie faible, 1 connexion, 2 sans son.
        #[qinvokable]
        fn set_notification(self: Pin<&mut Headset>, kind: i32, on: bool);
        /// Exporte la courbe au format GraphicEQ d'Equalizer APO.
        #[qinvokable]
        fn export_apo(self: Pin<&mut Headset>);
        /// Courbe de la batterie en tracé SVG, à la taille donnée.
        #[qinvokable]
        fn battery_chart(self: &Headset, width: f64, height: f64) -> QString;

        #[qinvokable]
        fn set_autostart_enabled(self: Pin<&mut Headset>, on: bool);
        /// Ouvre la page Raccourcis de la Configuration du système.
        #[qinvokable]
        fn open_shortcut_settings(self: &Headset);
        /// Assistant de premier lancement : nombre d'étapes, puis titre,
        /// texte, bouton Bluetooth et état du casque de chacune.
        #[qinvokable]
        fn assistant_count(self: &Headset) -> i32;
        #[qinvokable]
        fn assistant_title(self: &Headset, step: i32) -> QString;
        #[qinvokable]
        fn assistant_text(self: &Headset, step: i32) -> QString;
        #[qinvokable]
        fn assistant_bluetooth(self: &Headset, step: i32) -> bool;
        #[qinvokable]
        fn assistant_shows_connection(self: &Headset, step: i32) -> bool;
        #[qinvokable]
        fn assistant_connection_text(self: &Headset, connected: bool) -> QString;
        #[qinvokable]
        fn open_bluetooth_settings(self: &Headset);
        /// Avis de nouvelle version : enregistre le choix.
        #[qinvokable]
        fn set_update_notice(self: Pin<&mut Headset>, enabled: bool);
        /// Adresse lue par l'avis (API GitHub).
        #[qinvokable]
        fn update_check_url(self: &Headset) -> QString;
        #[qinvokable]
        fn update_started(self: Pin<&mut Headset>);
        /// Réponse de l'API (`body`) ou erreur (`error`, non vide).
        #[qinvokable]
        fn update_received(self: Pin<&mut Headset>, body: &QString, error: &QString);
        /// Rouvre l'assistant (« À propos »).
        #[qinvokable]
        fn show_assistant(self: Pin<&mut Headset>);
        /// Assistant terminé ou passé : noté vu (hors démonstration).
        #[qinvokable]
        fn finish_assistant(self: Pin<&mut Headset>);
        /// Enregistre et applique le thème (0 clair, 1 sombre).
        #[qinvokable]
        fn choose_theme(self: Pin<&mut Headset>, choice: i32);
        /// Enregistre la langue (0 système, 1 français, 2 anglais), prise en
        /// compte au prochain lancement.
        #[qinvokable]
        fn choose_language(self: Pin<&mut Headset>, choice: i32);
        /// Sauvegarde locale, indépendante de la connexion au casque.
        #[qinvokable]
        fn export_settings(self: Pin<&mut Headset>, url: QString, battery: bool);
        #[qinvokable]
        fn preview_settings(self: Pin<&mut Headset>, url: QString, battery: bool);
        #[qinvokable]
        fn confirm_settings(self: Pin<&mut Headset>);
        #[qinvokable]
        fn cancel_settings(self: Pin<&mut Headset>);
        /// Version de l'application, pour « À propos ».
        #[qinvokable]
        fn app_version(self: &Headset) -> QString;
        /// Diagnostic expurgé à copier dans un rapport.
        #[qinvokable]
        fn diagnostic(self: &Headset) -> QString;
        /// Adresse du formulaire de bogue GitHub prérempli avec ce
        /// diagnostic (déjà montré à l'utilisateur).
        #[qinvokable]
        fn issue_url(self: &Headset, diagnostic: &QString) -> QString;
        /// Panneau rapide : montre ou cache « bruit », « niveau »,
        /// « profil » ou « lecteurs ».
        #[qinvokable]
        fn set_panel_option(self: Pin<&mut Headset>, key: QString, shown: bool);
        /// Lecteurs multimédia du PC (pas le casque) : « lecture »,
        /// « suivant », « precedent » ou « pause ».
        #[qinvokable]
        fn media_action(self: Pin<&mut Headset>, action: QString);
        /// Panneau rapide : montre ou retire une scène (quatre au plus).
        #[qinvokable]
        fn set_panel_scene(self: Pin<&mut Headset>, name: QString, shown: bool);
        /// Profil personnalisé (panneau rapide), mêmes règles que le
        /// raccourci.
        #[qinvokable]
        fn send_profile(self: Pin<&mut Headset>, on: bool);
    }

    impl cxx_qt::Threading for Headset {}
    impl cxx_qt::Initialize for Headset {}
}

use momentum_core::i18n::{tr, trf};
use std::pin::Pin;
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QString, QStringList};
use momentum_client::dbus::Client;
use momentum_client::demo::{self, Demo};
use momentum_client::edits::{SliderEdits, SliderKey};
use momentum_client::service_start::StartPolicy;
use momentum_client::sound_check::{Action as GuidedAction, GuidedEq};
use momentum_client::tracker::Tracker;
use momentum_client::{Command, Event, Outcome, Snapshot};
use momentum_core::battery_log::BatteryLog;
use momentum_core::device::{
    AUTO_OFF_CHOICES, NoiseModeRequest, PromptMode, SIDETONE_LEVELS, check_name,
    prompt_volume_from_percent,
};
use momentum_core::diagnostic::{self, DiagnosticInput};
use momentum_core::hotkeys::{self, HotkeyAction};
use momentum_core::paths;
use momentum_core::pipewire_audio::{AudioReadError, PipeWireAudio};
use momentum_core::presets::{self, AbCompare, Preset};
use momentum_core::quick_panel::PanelPrefs;
use momentum_core::scene_editor::{self, SceneEditor};
use momentum_core::scenes::Scene;

fn settings_path(url: &QString) -> Result<std::path::PathBuf, String> {
    cxx_qt_lib::QUrl::from(url)
        .to_local_file()
        .filter(|path| !path.to_string().is_empty())
        .map(|path| std::path::PathBuf::from(path.to_string()))
        .ok_or_else(|| tr("Un fichier local est requis.").into())
}
use momentum_core::tray_menu::{self, MenuAction, MenuContext};
use momentum_core::ui::{IconKind, band_label, tooltip};
use momentum_core::viewmodel;

use crate::autostart;
use crate::tray::{Tray, TrayView};

/// Pause avant de recontacter un service injoignable.
const RETRY: Duration = Duration::from_secs(3);
/// Incidents gardés pour le diagnostic.
const MAX_INCIDENTS: usize = 20;

/// Heure locale « 14:05:32 ».
fn clock() -> String {
    let t = cxx_qt_lib::QTime::current_time();
    format!("{:02}:{:02}:{:02}", t.hour(), t.minute(), t.second())
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Copie `batterie.csv` dans Documents ; renvoie le message à afficher.
fn export_battery_history() -> String {
    let Some(source) = paths::battery_file() else {
        return tr("Export impossible : dossier des données introuvable.").to_string();
    };
    let Some(target) = paths::export_file("momentum-batterie", "csv", unix_now()) else {
        return tr("Export impossible : dossier Documents introuvable.").to_string();
    };
    match std::fs::copy(&source, &target) {
        Ok(_) => trf("Historique exporté dans {}.", &[&(target.display())]),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            tr("Aucun historique à exporter pour l'instant.").to_string()
        }
        Err(e) => trf("Export de l'historique impossible : {}.", &[&e]),
    }
}

/// Remet un tracé du repère 1000 × 100 (`battery_log::chart_path`) à la
/// taille de la zone de dessin.
fn scale_path(path: &str, width: f64, height: f64) -> String {
    let mut out = Vec::new();
    let mut is_x = true;
    for token in path.split_whitespace() {
        if let Ok(value) = token.parse::<f64>() {
            let scaled = if is_x {
                value * width / 1000.0
            } else {
                value * height / 100.0
            };
            out.push(format!("{scaled:.1}"));
            is_x = !is_x;
        } else {
            out.push(token.to_string());
            is_x = true;
        }
    }
    out.join(" ")
}

/// Données Rust de l'objet `Headset` : propriétés exposées à QML, puis
/// état interne (non exposé).
pub struct HeadsetRust {
    reconnect_notice: QString,
    can_reconnect: bool,
    connected: bool,
    writable: bool,
    busy: bool,
    title: QString,
    connection: QString,
    waiting_title: QString,
    waiting: QString,
    banner: QString,
    banner_warning: bool,
    battery: i32,
    battery_text: QString,
    stream: QString,
    headset_status: QString,
    model: QString,
    firmware: QString,
    noise_modes: QStringList,
    noise_mode: i32,
    level: i32,
    anti_wind: bool,
    spatial: bool,
    spatial_enabled: bool,
    spatial_reason: QString,
    head_tracking: bool,
    head_tracking_enabled: bool,
    head_tracking_reason: QString,
    touch: bool,
    touch_enabled: bool,
    touch_reason: QString,
    multipoint: bool,
    multipoint_enabled: bool,
    multipoint_reason: QString,
    smart_pause: bool,
    smart_pause_enabled: bool,
    smart_pause_reason: QString,
    auto_answer: bool,
    auto_answer_enabled: bool,
    comfort: bool,
    comfort_enabled: bool,
    transparency_pause: bool,
    transparency_pause_enabled: bool,
    battery_protection: bool,
    battery_protection_enabled: bool,
    auto_off_labels: QStringList,
    auto_off: i32,
    auto_off_enabled: bool,
    sidetone_labels: QStringList,
    sidetone: i32,
    sidetone_enabled: bool,
    prompt_modes: QStringList,
    prompt_mode: i32,
    prompts_enabled: bool,
    prompt_volume: i32,
    prompt_volume_enabled: bool,
    headset_name: QString,
    rename_enabled: bool,
    audio_modes: QStringList,
    audio_mode: i32,
    modes_enabled: bool,
    profile_available: bool,
    preset_names: QStringList,
    preset_index: i32,
    user_preset: QString,
    eq_notice: QString,
    guided_state: QString,
    slider_notice: QString,
    edit_epoch: u64,
    legacy_presets: bool,
    ab_ready: bool,
    ab_label: QString,
    bass_boost: bool,
    band_count: i32,
    min_gain: f64,
    max_gain: f64,
    eq_revision: i32,
    tray_available: bool,
    start_hidden: bool,
    start_page: QString,
    connection_count: i32,
    connection_revision: i32,
    scene_names: QStringList,
    scene_previews: QStringList,
    scene_problems: QString,
    scene_edit_names: QStringList,
    scene_edit_selected: i32,
    scene_edit_dirty: bool,
    scene_edit_can_save: bool,
    scene_edit_preview: QString,
    scene_edit_notice: QString,
    scene_eq_choices: QStringList,
    scene_sound_choices: QStringList,
    scene_switch_choices: QStringList,
    scene_noise_choices: QStringList,
    scene_form_name: QString,
    scene_form_sound: i32,
    scene_form_spatial: i32,
    scene_form_noise: i32,
    scene_form_level: QString,
    scene_form_anti_wind: i32,
    scene_form_touch: i32,
    scene_form_equalizer: i32,
    scene_form_bass: i32,
    scene_form_auto: i32,
    scene_form_auto_time: QString,
    scene_auto_choices: QStringList,
    scene_editor: SceneEditor,
    /// Formulaire tel que saisi (même invalide).
    scene_form: viewmodel::SceneForm,
    scene_result: QString,
    scene_result_ok: bool,
    scene_pending: bool,
    scenes_url: QString,
    battery_spans: QStringList,
    battery_span: i32,
    battery_current: QString,
    battery_estimate: QString,
    battery_axis: QString,
    battery_details: QStringList,
    battery_autonomy: QStringList,
    battery_usage: QStringList,
    journal_lines: QStringList,
    notify_low_battery: bool,
    notify_connection: bool,
    notify_idle: bool,
    notify_full: bool,
    battery_revision: i32,
    audio_revision: i32,
    audio_reading: bool,
    codec_labels: QStringList,
    codec_index: i32,
    codec_enabled: bool,
    codec_card: Option<momentum_core::bluetooth_codec::CodecCard>,
    pipewire_audio: Option<Result<PipeWireAudio, AudioReadError>>,
    pipewire_at: Option<String>,
    theme_choice: i32,
    language_choice: i32,
    language_notice: QString,
    assistant_open: bool,
    assistant_test: bool,
    update_enabled: bool,
    update_possible: bool,
    update_text: QString,
    update_url: QString,
    settings_notice: QString,
    settings_ready: bool,
    settings_plan: Option<momentum_core::settings_transfer::ImportPlan>,
    /// Heure de chaque lecture (page « Connexion et audio »).
    control_since: Option<String>,
    connections_at: Option<String>,
    codec_since: Option<String>,
    rate_since: Option<String>,
    autostart: bool,
    /// Minuterie de sommeil (lecteurs du PC).
    sleep_timer: momentum_client::media::SleepTimer,
    sandboxed: bool,
    panel_noise: bool,
    panel_level: bool,
    panel_profile: bool,
    panel_media: bool,
    panel_scenes: QStringList,
    panel_notice: QString,
    profile_on: bool,
    profile_toggle_enabled: bool,
    self_test: bool,

    /// Contenu du panneau rapide et texte de `panneau.txt` lu (écriture
    /// refusée si le fichier a changé entre-temps).
    panel_prefs: PanelPrefs,
    panel_loaded: Option<String>,
    commands: Option<Sender<(Command, u64)>>,
    tray: Option<Tray>,
    /// État du casque vu par le service, suivi événement par événement.
    snapshot: Snapshot,
    /// Service injoignable (affiché à la place de la recherche du casque).
    service_error: Option<String>,
    connection_rows: Vec<viewmodel::ConnectionRow>,
    scenes: Vec<Scene>,
    /// Tracé de la batterie dans le repère 1000 × 100 de `chart_path`.
    battery_path: String,
    /// Incidents récents pour le diagnostic : (heure Unix, message).
    incidents: Vec<(u64, String)>,
    user_presets: Vec<Preset>,
    ab: AbCompare,
    guided_eq: GuidedEq,
    slider_edits: SliderEdits,
    /// Numéro de la dernière commande envoyée (efface l'attente périmée).
    /// Demandes envoyées, suivies jusqu'à leur résultat (`Event::Done`).
    requests: Tracker,
}

fn string_list<'a>(items: impl IntoIterator<Item = &'a str>) -> QStringList {
    let mut list = QStringList::default();
    for item in items {
        list.append(QString::from(item));
    }
    list
}

impl Default for HeadsetRust {
    fn default() -> Self {
        Self {
            reconnect_notice: QString::default(),
            can_reconnect: false,
            connected: false,
            writable: false,
            busy: false,
            title: QString::from(tr("MOMENTUM 5")),
            connection: QString::from(tr("Recherche du casque…")),
            waiting_title: QString::from(tr("En attente du casque")),
            waiting: QString::default(),
            banner: QString::default(),
            banner_warning: false,
            battery: -1,
            battery_text: QString::default(),
            stream: QString::default(),
            headset_status: QString::default(),
            model: QString::default(),
            firmware: QString::default(),
            noise_modes: string_list(viewmodel::NOISE_MODES.map(tr)),
            noise_mode: -1,
            level: 0,
            anti_wind: false,
            spatial: false,
            spatial_enabled: false,
            spatial_reason: QString::default(),
            head_tracking: false,
            head_tracking_enabled: false,
            head_tracking_reason: QString::default(),
            touch: false,
            touch_enabled: false,
            touch_reason: QString::default(),
            multipoint: false,
            multipoint_enabled: false,
            multipoint_reason: QString::default(),
            smart_pause: false,
            smart_pause_enabled: false,
            smart_pause_reason: QString::default(),
            auto_answer: false,
            auto_answer_enabled: false,
            comfort: false,
            comfort_enabled: false,
            transparency_pause: false,
            transparency_pause_enabled: false,
            battery_protection: false,
            battery_protection_enabled: false,
            auto_off_labels: string_list(viewmodel::AUTO_OFF_LABELS.map(tr)),
            auto_off: -1,
            auto_off_enabled: false,
            sidetone_labels: string_list(viewmodel::SIDETONE_LABELS.map(tr)),
            sidetone: -1,
            sidetone_enabled: false,
            prompt_modes: string_list(viewmodel::PROMPT_MODES.map(tr)),
            prompt_mode: -1,
            prompts_enabled: false,
            prompt_volume: -1,
            prompt_volume_enabled: false,
            headset_name: QString::default(),
            rename_enabled: false,
            audio_modes: string_list(viewmodel::AUDIO_MODES.map(tr)),
            audio_mode: -1,
            modes_enabled: false,
            profile_available: false,
            preset_names: QStringList::default(),
            preset_index: -1,
            user_preset: QString::default(),
            eq_notice: QString::default(),
            guided_state: QString::from(
                serde_json::to_string(&GuidedEq::default().view(
                    &Snapshot::default(),
                    false,
                    false,
                ))
                .unwrap_or_else(|_| "{}".into())
                .as_str(),
            ),
            slider_notice: QString::default(),
            edit_epoch: 0,
            legacy_presets: false,
            ab_ready: false,
            ab_label: QString::from(tr("Écouter A")),
            bass_boost: false,
            band_count: 0,
            min_gain: -6.0,
            max_gain: 6.0,
            eq_revision: 0,
            tray_available: false,
            start_hidden: std::env::args().any(|a| a == autostart::HIDDEN_FLAG),
            start_page: std::env::args()
                .skip_while(|a| a != "--page")
                .nth(1)
                .map_or_else(QString::default, |p| QString::from(p.as_str())),
            connection_count: 0,
            connection_revision: 0,
            scene_names: QStringList::default(),
            scene_previews: QStringList::default(),
            scene_problems: QString::default(),
            scene_edit_names: QStringList::default(),
            scene_edit_selected: 0,
            scene_edit_dirty: false,
            scene_edit_can_save: false,
            scene_edit_preview: QString::default(),
            scene_edit_notice: QString::default(),
            scene_eq_choices: QStringList::default(),
            scene_sound_choices: string_list(viewmodel::SCENE_SOUND_CHOICES.map(tr)),
            scene_switch_choices: string_list(viewmodel::SCENE_SWITCH_CHOICES.map(tr)),
            scene_noise_choices: string_list(viewmodel::SCENE_NOISE_CHOICES.map(tr)),
            scene_form_name: QString::default(),
            scene_form_sound: 0,
            scene_form_spatial: 0,
            scene_form_noise: 0,
            scene_form_level: QString::default(),
            scene_form_anti_wind: 0,
            scene_form_touch: 0,
            scene_form_equalizer: 0,
            scene_form_bass: 0,
            scene_form_auto: 0,
            scene_form_auto_time: QString::default(),
            scene_auto_choices: string_list(viewmodel::SCENE_AUTO_CHOICES.map(tr)),
            scene_editor: SceneEditor::default(),
            scene_form: viewmodel::SceneForm::default(),
            scene_result: QString::default(),
            scene_result_ok: false,
            scene_pending: false,
            scenes_url: paths::scenes_file()
                .map(|p| QString::from(format!("file://{}", p.display()).as_str()))
                .unwrap_or_default(),
            battery_spans: string_list(viewmodel::BATTERY_SPANS.iter().map(|(label, _)| tr(label))),
            battery_span: 0,
            battery_current: QString::default(),
            battery_estimate: QString::default(),
            battery_axis: QString::default(),
            battery_details: QStringList::default(),
            battery_autonomy: QStringList::default(),
            battery_usage: QStringList::default(),
            journal_lines: QStringList::default(),
            notify_low_battery: momentum_core::alerts::NotificationPrefs::load().low_battery,
            notify_connection: momentum_core::alerts::NotificationPrefs::load().connection,
            notify_idle: momentum_core::alerts::NotificationPrefs::load().idle,
            notify_full: momentum_core::alerts::NotificationPrefs::load().full,
            battery_revision: 0,
            audio_revision: 0,
            audio_reading: false,
            codec_labels: QStringList::default(),
            codec_index: -1,
            codec_enabled: false,
            codec_card: None,
            pipewire_audio: None,
            pipewire_at: None,
            theme_choice: momentum_core::appearance::load().map_or(-1, i32::from),
            language_choice: match momentum_core::i18n::load_pref() {
                None => 0,
                Some(momentum_core::i18n::Lang::Fr) => 1,
                Some(momentum_core::i18n::Lang::En) => 2,
            },
            language_notice: QString::default(),
            assistant_open: momentum_core::assistant::should_show(demo::requested())
                || std::env::args().any(|a| a == "--assistant" || a == "--essai-assistant"),
            assistant_test: demo::requested() && std::env::args().any(|a| a == "--essai-assistant"),
            update_enabled: momentum_core::update_check::load_enabled(),
            update_possible: !demo::requested() && !autostart::in_flatpak(),
            update_text: QString::default(),
            update_url: QString::default(),
            settings_notice: QString::default(),
            settings_ready: false,
            settings_plan: None,
            control_since: None,
            connections_at: None,
            codec_since: None,
            rate_since: None,
            autostart: autostart::is_enabled(),
            sleep_timer: momentum_client::media::SleepTimer::default(),
            sandboxed: autostart::in_flatpak(),
            panel_noise: true,
            panel_level: true,
            panel_profile: true,
            panel_media: true,
            panel_scenes: QStringList::default(),
            panel_notice: QString::default(),
            profile_on: false,
            profile_toggle_enabled: false,
            self_test: demo::requested() && std::env::args().any(|a| a == "--essai-interface"),
            panel_prefs: paths::load_panel_prefs(),
            panel_loaded: paths::read_panel_text(),
            commands: None,
            tray: None,
            snapshot: Snapshot::default(),
            service_error: None,
            connection_rows: Vec::new(),
            scenes: Vec::new(),
            battery_path: String::new(),
            incidents: Vec::new(),
            user_presets: paths::load_user_presets(),
            ab: AbCompare::default(),
            guided_eq: GuidedEq::default(),
            slider_edits: SliderEdits::default(),
            requests: Tracker::default(),
        }
    }
}

impl cxx_qt::Initialize for qobject::Headset {
    /// Ouvre deux threads vers le service : l'un suit ses événements,
    /// l'autre lui transmet les commandes. Tout revient sur le thread Qt.
    fn initialize(mut self: Pin<&mut Self>) {
        let (tx, rx) = mpsc::channel::<(Command, u64)>();
        self.as_mut().rust_mut().commands = Some(tx.clone());
        crate::instance::attach(self.qt_thread());
        self.as_mut().reload_scenes();

        // Icône KDE : absente si aucune zone de notification n'écoute
        // (autre bureau) ; la fenêtre reste alors la seule interface.
        match Tray::spawn(self.qt_thread()) {
            Ok(handle) => {
                self.as_mut().rust_mut().tray = Some(handle);
                self.as_mut().set_tray_available(true);
            }
            Err(e) => tracing::warn!(%e, "icône de la zone de notification indisponible"),
        }

        // Raccourcis globaux KDE (absents hors de Plasma) ; une action par
        // scène connue au démarrage.
        let qt_thread = self.qt_thread();
        let scene_names: Vec<String> = self.rust().scenes.iter().map(|s| s.name.clone()).collect();
        let shortcuts = std::thread::Builder::new()
            .name("raccourcis-kde".into())
            .spawn(move || {
                let result = crate::shortcuts::run(&scene_names, |action| {
                    let _ = qt_thread.queue(move |headset| headset.on_shortcut(action));
                });
                if let Err(e) = result {
                    tracing::warn!(%e, "raccourcis KDE indisponibles");
                }
            });
        if let Err(e) = shortcuts {
            tracing::error!(%e, "lancement du thread des raccourcis");
        }

        // Mode démonstration : casque simulé, le service n'est pas joint.
        if demo::requested() {
            let mut simulated = Demo::new();
            let snapshot = simulated.snapshot();
            let qt_thread = self.qt_thread();
            let _ = qt_thread.queue(move |headset| headset.on_snapshot(snapshot));
            let spawned = std::thread::Builder::new()
                .name("demo".into())
                .spawn(move || {
                    for (last_id, (command, _)) in (1u64..).zip(rx) {
                        let _ = qt_thread.queue(move |headset| headset.on_submitted(last_id));
                        // Délai d'un vrai casque : l'interface montre son envoi.
                        std::thread::sleep(Duration::from_millis(450));
                        let outcome = if command == Command::ReconnectHeadset {
                            Outcome::SystemRequested(
                                tr("Démonstration : reconnexion simulée, aucun accès Bluetooth.")
                                    .into(),
                            )
                        } else {
                            Outcome::Applied
                        };
                        let mut events = simulated.apply(command);
                        events.push(Event::Done {
                            id: last_id,
                            outcome,
                            details: None,
                        });
                        for event in events {
                            let _ = qt_thread.queue(move |headset| headset.on_event(event));
                        }
                    }
                });
            if let Err(e) = spawned {
                tracing::error!(%e, "lancement du casque simulé");
            }
            return;
        }

        let qt_thread = self.qt_thread();
        let listener = std::thread::Builder::new()
            .name("service-evenements".into())
            .spawn(move || {
                let mut policy = StartPolicy::new(autostart::in_flatpak());
                // `Ok` : interface fermée.
                while let Err(e) = follow_service(&qt_thread, &mut policy) {
                    let reason = e.to_string();
                    let queued = qt_thread.queue(move |headset| headset.on_service_error(reason));
                    if queued.is_err() {
                        return;
                    }
                    std::thread::sleep(RETRY);
                }
            });
        if let Err(e) = listener {
            tracing::error!(%e, "lancement du thread des événements");
        }

        let qt_thread = self.qt_thread();
        let sender = std::thread::Builder::new()
            .name("service-commandes".into())
            .spawn(move || {
                let mut client: Option<Client> = None;
                for (command, session) in rx {
                    if client.is_none() {
                        client = Client::connect().ok();
                    }
                    let result = match &client {
                        Some(c) => c.submit(&command, session),
                        None => Err(momentum_client::ClientError::NoService),
                    };
                    let _ = match result {
                        Ok(id) => qt_thread.queue(move |headset| headset.on_submitted(id)),
                        // Service joint, demande refusée : ce n'est pas une
                        // panne du service (F03 de la revue).
                        Err(momentum_client::ClientError::Service(reason)) => {
                            qt_thread.queue(move |headset| headset.on_rejected(reason))
                        }
                        Err(e) => {
                            client = None;
                            let reason = e.to_string();
                            qt_thread.queue(move |headset| headset.on_service_error(reason))
                        }
                    };
                }
            });
        if let Err(e) = sender {
            tracing::error!(%e, "lancement du thread des commandes");
        }
    }
}

/// Lit l'état du service puis relaie ses événements ; ne revient qu'en cas
/// d'erreur ou de fermeture de l'interface.
fn follow_service(
    qt_thread: &cxx_qt::CxxQtThread<qobject::Headset>,
    policy: &mut StartPolicy,
) -> Result<(), momentum_client::ClientError> {
    let client = if policy.attempt() {
        Client::connect()?
    } else {
        Client::connect_running()?
    };
    // Abonnement avant la lecture de l'état : aucun événement perdu entre
    // les deux.
    let events = client.events()?;
    let snapshot = client.snapshot()?;
    policy.connected();
    tracing::info!("connecté au service momentum-daemon");
    if qt_thread
        .queue(move |headset| headset.on_snapshot(snapshot))
        .is_err()
    {
        return Ok(());
    }
    for event in events {
        if qt_thread
            .queue(move |headset| headset.on_event(event))
            .is_err()
        {
            return Ok(());
        }
    }
    policy.lost();
    Err(momentum_client::ClientError::Service(
        tr("événements du service interrompus").into(),
    ))
}

impl HeadsetRust {
    fn note_incident(&mut self, message: String) {
        self.incidents.push((unix_now(), message));
        let excess = self.incidents.len().saturating_sub(MAX_INCIDENTS);
        self.incidents.drain(..excess);
    }

    /// Préréglages de l'app (selon l'égaliseur lu) puis personnels.
    /// Heure de chaque lecture, pour la page « Connexion et audio ».
    fn note_reading_times(&mut self, event: &Event) {
        match event {
            Event::Searching | Event::Lost(_) => self.control_since = None,
            Event::Connected { .. } => self.control_since = Some(clock()),
            Event::Connections(_) => self.connections_at = Some(clock()),
            Event::State(s) => {
                let before = self.snapshot.state;
                if before.is_none_or(|b| b.codec != s.codec) {
                    self.codec_since = Some(clock());
                }
                if before.is_none_or(|b| b.sample_rate_hz != s.sample_rate_hz) {
                    self.rate_since = Some(clock());
                }
            }
            _ => {}
        }
    }

    fn all_presets(&self) -> Vec<Preset> {
        let bands = self
            .snapshot
            .equalizer
            .as_ref()
            .map_or(0, |e| e.gains.len());
        let mut all = presets::builtin_presets(bands);
        all.extend(
            self.user_presets
                .iter()
                .filter(|p| p.gains.len() == bands)
                .cloned(),
        );
        all
    }
}

impl qobject::Headset {
    /// Envoie une demande et affiche l'attente de son résultat.
    fn send(mut self: Pin<&mut Self>, command: Command) {
        if self.rust().guided_eq.active() {
            self.as_mut()
                .notice(tr("Terminez ou restaurez l'assistant EQ en cours.").into());
            self.as_mut().equalizer_requested();
            self.refresh();
            return;
        }
        self.send_raw(command);
    }

    fn send_raw(mut self: Pin<&mut Self>, command: Command) -> bool {
        let Some(tx) = self.rust().commands.clone() else {
            return false;
        };
        let session = if command == Command::ReconnectHeadset {
            0
        } else {
            self.rust().snapshot.session
        };
        if tx.send((command.clone(), session)).is_err() {
            return false;
        }
        // Un mode ou une scène choisis entre-temps remplacent le niveau en attente.
        if matches!(command, Command::SetMode(_) | Command::ApplyScene(_)) {
            self.as_mut()
                .rust_mut()
                .slider_edits
                .discard(SliderKey::Level);
        }
        if matches!(command, Command::SetEqGains(_) | Command::SetEqFlat) {
            self.as_mut().rust_mut().slider_edits.discard_bands();
        }
        self.as_mut().rust_mut().slider_edits.submitted(&command);
        if let Command::ApplyScene(name) = &command {
            self.as_mut().rust_mut().requests.sent_scene();
            self.as_mut().set_scene_pending(true);
            self.as_mut().set_scene_result_ok(false);
            self.as_mut().set_scene_result(QString::from(
                trf("Scène « {} » en cours…", &[name]).as_str(),
            ));
        } else {
            self.as_mut().rust_mut().requests.sent();
        }
        self.as_mut().rust_mut().snapshot.problem = None;
        self.as_mut().set_busy(true);
        self.refresh();
        true
    }

    /// Numéro de la demande rendu par le service.
    fn on_submitted(mut self: Pin<&mut Self>, id: u64) {
        self.as_mut().rust_mut().guided_eq.submitted(id);
        let failure = self.as_mut().rust_mut().requests.submitted(id);
        self.as_mut().finish_request(failure);
    }

    /// Demande refusée tout de suite par le service.
    fn on_rejected(mut self: Pin<&mut Self>, reason: String) {
        self.as_mut().rust_mut().guided_eq.rejected();
        let failure = self.as_mut().rust_mut().requests.rejected(&reason);
        self.as_mut().finish_request(Some(failure));
    }

    /// Montre l'échec d'une demande et met à jour l'attente.
    fn finish_request(mut self: Pin<&mut Self>, failure: Option<String>) {
        if let Some((text, ok)) = self.as_mut().rust_mut().requests.take_scene_result() {
            self.as_mut().set_scene_result(QString::from(text.as_str()));
            self.as_mut().set_scene_result_ok(ok);
            self.as_mut().set_scene_pending(false);
        }
        if let Some(notice) = self.as_mut().rust_mut().requests.take_notice() {
            self.as_mut()
                .set_reconnect_notice(QString::from(notice.as_str()));
        }
        if let Some(message) = failure {
            self.as_mut().rust_mut().ab = AbCompare::default();
            tracing::warn!(%message, "demande sans succès");
            self.as_mut().rust_mut().note_incident(message.clone());
            self.as_mut().rust_mut().snapshot.problem = Some(message);
        }
        let busy = self.rust().requests.busy();
        self.as_mut().set_busy(busy);
        self.refresh();
    }

    /// État complet lu à la connexion au service.
    fn on_snapshot(mut self: Pin<&mut Self>, snapshot: Snapshot) {
        self.as_mut().rust_mut().pipewire_audio = None;
        self.as_mut().rust_mut().pipewire_at = None;
        self.as_mut().rust_mut().snapshot = snapshot;
        self.as_mut().rust_mut().service_error = None;
        let busy = self.rust().requests.busy();
        self.as_mut().set_busy(busy);
        self.as_mut().refresh();
        self.reload_audio();
    }

    fn on_event(mut self: Pin<&mut Self>, event: Event) {
        let refresh_audio = matches!(
            &event,
            Event::Connected { .. } | Event::Lost(_) | Event::Searching
        ) || (matches!(&event, Event::State(_))
            && self.rust().snapshot.state.is_none());
        if refresh_audio {
            self.as_mut().rust_mut().pipewire_audio = None;
            self.as_mut().rust_mut().pipewire_at = None;
        }
        if let Event::Done {
            id,
            outcome,
            details,
        } = &event
        {
            self.as_mut().rust_mut().guided_eq.done(*id, outcome);
            let failure = self.as_mut().rust_mut().requests.done_with_details(
                *id,
                outcome,
                details.as_deref(),
            );
            self.as_mut().finish_request(failure);
        }
        self.as_mut().rust_mut().note_reading_times(&event);
        match &event {
            Event::Lost(reason) => {
                tracing::warn!(%reason, "connexion perdue");
                self.as_mut()
                    .rust_mut()
                    .note_incident(trf("connexion perdue : {}", &[&reason]));
            }
            Event::Refused(reason) => {
                tracing::warn!(%reason, "réglage refusé");
                self.as_mut()
                    .rust_mut()
                    .note_incident(trf("réglage refusé : {}", &[&reason]));
            }

            Event::Exported(result) => {
                let text = match result {
                    Ok(path) => trf(
                        "Profil exporté dans {} (données auditives personnelles : ne pas le publier).",
                        &[&(path.display())],
                    ),
                    Err(reason) => trf("Export du profil impossible : {}.", &[&reason]),
                };
                self.as_mut().set_eq_notice(QString::from(text.as_str()));
            }
            _ => {}
        }
        self.as_mut().rust_mut().snapshot.apply(&event);
        self.as_mut().rust_mut().service_error = None;
        self.as_mut().refresh();
        if refresh_audio {
            self.reload_audio();
        }
    }

    /// Rouvre l'éditeur sur `scenes.txt` (modifications abandonnées).
    fn reload_scene_editor(mut self: Pin<&mut Self>) {
        let text = paths::scenes_file().and_then(|p| std::fs::read_to_string(p).ok());
        let selected = self.rust().scene_editor.selected();
        let mut editor = SceneEditor::load(text, paths::scene_presets());
        editor.select(selected.min(editor.names().len().saturating_sub(1)));
        let form = editor.form();
        self.as_mut().rust_mut().scene_editor = editor;
        self.as_mut().rust_mut().scene_form = form;
    }

    /// Recopie l'éditeur et le formulaire dans les propriétés QML.
    fn push_scene_editor(mut self: Pin<&mut Self>, notice: Option<String>) {
        let e = self.rust().scene_editor.clone();
        let f = self.rust().scene_form.clone();
        let names = e.names();
        self.as_mut()
            .set_scene_edit_names(string_list(names.iter().map(String::as_str)));
        self.as_mut()
            .set_scene_edit_selected(i32::try_from(e.selected()).unwrap_or(0));
        self.as_mut().set_scene_edit_dirty(e.dirty());
        self.as_mut().set_scene_edit_can_save(e.can_save());
        self.as_mut()
            .set_scene_edit_preview(QString::from(e.preview().as_str()));
        self.as_mut()
            .set_scene_eq_choices(string_list(e.eq_choices().iter().map(String::as_str)));
        let text = e
            .problem()
            .map(|p| format!("⚠ {p}"))
            .or(notice)
            .unwrap_or_else(|| {
                tr("Le brouillon n'est écrit qu'avec « Enregistrer » ; rien n'est envoyé au casque. Le panneau et les raccourcis suivent les renommages.")
                    .to_string()
            });
        self.as_mut()
            .set_scene_edit_notice(QString::from(text.as_str()));
        self.as_mut()
            .set_scene_form_name(QString::from(f.name.as_str()));
        self.as_mut().set_scene_form_sound(f.sound);
        self.as_mut().set_scene_form_spatial(f.spatial);
        self.as_mut().set_scene_form_noise(f.noise);
        self.as_mut()
            .set_scene_form_level(QString::from(f.level.as_str()));
        self.as_mut().set_scene_form_anti_wind(f.anti_wind);
        self.as_mut().set_scene_form_touch(f.touch);
        self.as_mut().set_scene_form_equalizer(f.equalizer);
        self.as_mut().set_scene_form_bass(f.bass_boost);
        self.as_mut().set_scene_form_auto(f.auto);
        self.as_mut()
            .set_scene_form_auto_time(QString::from(f.auto_time.as_str()));
    }

    /// Choix du menu de l'icône (mêmes actions que WinUI).
    pub fn on_menu_action(mut self: Pin<&mut Self>, action: MenuAction) {
        match action {
            MenuAction::ReconnectHeadset => self.as_mut().reconnect_headset(),
            MenuAction::OpenWindow => self.as_mut().show_requested(),
            MenuAction::OpenEqualizer => self.as_mut().equalizer_requested(),
            MenuAction::Quit => {
                if self.rust().guided_eq.active() {
                    self.as_mut()
                        .notice(tr("Terminez ou restaurez l'assistant EQ en cours.").into());
                    self.as_mut().equalizer_requested();
                } else {
                    self.as_mut().quit_requested();
                }
            }
            MenuAction::ReloadScenes => {
                self.as_mut().reload_scenes();
                self.refresh();
            }
            MenuAction::Media(media) => self.as_mut().start_media(media),
            MenuAction::SleepTimer(Some(minutes)) => {
                self.rust().sleep_timer.start(minutes, |result| {
                    if let Err(reason) = result {
                        eprintln!("minuterie de sommeil : {reason}");
                    }
                });
                self.refresh();
            }
            MenuAction::SleepTimer(None) => {
                self.rust().sleep_timer.cancel();
                self.refresh();
            }
            MenuAction::Autostart => {
                let on = !self.autostart();
                self.as_mut().set_autostart_enabled(on);
                self.refresh();
            }
            action => {
                let snapshot = &self.rust().snapshot;
                let command = snapshot
                    .state
                    .filter(|_| snapshot.read_only.is_none())
                    .and_then(|s| momentum_client::menu::command_for(&action, &s));
                if let Some(command) = command {
                    self.send(command);
                }
            }
        }
    }

    /// Raccourci global : mêmes règles que WinUI sous Windows.
    fn on_shortcut(mut self: Pin<&mut Self>, action: HotkeyAction) {
        let snapshot = &self.rust().snapshot;
        let state = snapshot.state.filter(|_| snapshot.read_only.is_none());
        let command = match (action, state) {
            (HotkeyAction::OpenWindow, _) => {
                self.as_mut().show_requested();
                None
            }
            (HotkeyAction::CycleNoise, Some(s)) => {
                Some(Command::SetMode(hotkeys::next_noise_mode(s.noise.mode())))
            }
            (HotkeyAction::ToggleProfile, Some(s)) => {
                hotkeys::profile_toggle(&s).map(Command::SetSoundProfile)
            }
            (HotkeyAction::Scene(name), Some(_)) => Some(Command::ApplyScene(name)),
            _ => None,
        };
        if let Some(command) = command {
            self.send(command);
        }
    }

    /// Service injoignable : l'état affiché n'est plus garanti.
    fn on_service_error(mut self: Pin<&mut Self>, reason: String) {
        // Une nouvelle tentative échoue toutes les trois secondes : un seul
        // incident par raison, sinon ils chassent les autres du diagnostic.
        if self.rust().service_error.as_ref() != Some(&reason) {
            tracing::warn!(%reason, "service momentum-daemon");
            self.as_mut()
                .rust_mut()
                .note_incident(trf("service injoignable : {}", &[&reason]));
        }
        self.as_mut().rust_mut().snapshot = Snapshot::default();
        self.as_mut().rust_mut().pipewire_audio = None;
        self.as_mut().rust_mut().pipewire_at = None;
        self.as_mut().rust_mut().service_error = Some(reason);
        self.as_mut().rust_mut().requests.reset();
        self.as_mut().finish_request(None);
        self.refresh();
    }

    /// Recopie l'état courant dans les propriétés QML.
    fn refresh(mut self: Pin<&mut Self>) {
        let snapshot = self.rust().snapshot.clone();
        let busy = self.rust().requests.busy();
        self.as_mut().rust_mut().guided_eq.sync(&snapshot);
        if self.as_mut().rust_mut().slider_edits.sync(&snapshot) {
            self.as_mut().rust_mut().ab = AbCompare::default();
        }
        self.as_mut().rust_mut().slider_edits.finish_if_idle(busy);
        let r = self.rust();
        let guided_state = serde_json::to_string(&r.guided_eq.view(
            &snapshot,
            busy,
            !r.slider_edits.is_empty(),
        ))
        .unwrap_or_else(|_| "{}".into());
        let guided_active = r.guided_eq.active();
        let s = &r.snapshot;
        let name = s
            .info
            .as_ref()
            .and_then(|i| i.name.clone())
            .or_else(|| s.device_name.clone());
        let read_only = s
            .read_only
            .as_ref()
            .map(|reason| trf("Lecture seule : {}", &[&reason]));
        let problem = r
            .service_error
            .as_ref()
            .map(|e| trf("Service OpenHeadset Control injoignable : {}", &[&e]))
            .or_else(|| s.problem.clone());
        // La liste des appareils n'est pas affichée par ce client.
        let v = viewmodel::main_view(
            name.as_deref(),
            s.state.as_ref(),
            &[],
            problem.as_deref(),
            read_only.as_deref(),
        )
        .with_system_battery(s.system_battery)
        .with_service_down(r.service_error.is_some());
        let can_reconnect = r.service_error.is_none() && !r.requests.busy();
        let st = viewmodel::settings_view(s.state.as_ref(), s.info.as_ref(), v.writable);
        let presets = r.all_presets();
        let ab_ready = r.ab.ready();
        let ab_label = r.ab.label();
        let slider_notice = r.slider_edits.notice(s);
        let edit_epoch = r.slider_edits.epoch();
        let display_prompt = r
            .slider_edits
            .value(SliderKey::PromptVolume)
            .map_or(st.prompt_volume, |v| {
                i32::from(momentum_core::device::prompt_volume_percent(v as i8))
            });
        let display_level = r
            .slider_edits
            .value(SliderKey::Level)
            .map_or(v.controls.level, i32::from);
        let legacy_presets = r.user_presets.iter().any(|p| p.topology.is_none());
        let sv = viewmodel::sound_view(
            s.state.as_ref(),
            s.equalizer.as_ref().map(|e| e.gains.as_slice()),
            &presets,
            v.writable,
        );
        let battery = s.state.map_or(-1, |st| i32::from(st.battery));
        let multipoint = s.info.as_ref().and_then(|i| i.multipoint);
        let multipoint_enabled = s.state.is_some() && s.read_only.is_none() && multipoint.is_some();
        let model = s
            .info
            .as_ref()
            .and_then(|i| i.model.clone())
            .unwrap_or_default();
        let firmware = s
            .info
            .as_ref()
            .and_then(|i| i.firmware.clone())
            .unwrap_or_default();
        let eq = s.equalizer.clone();
        let c = v.controls.clone();
        let availability = momentum_core::home_presentation::home_availability(
            s.state.as_ref(),
            s.info.as_ref(),
            v.writable,
        );
        let rows: Vec<viewmodel::ConnectionRow> = if s.state.is_some() {
            s.connections
                .iter()
                .map(|d| viewmodel::connection_row(&d.name, d.connected, d.this_device, v.writable))
                .collect()
        } else {
            Vec::new()
        };
        let scene_names: Vec<String> = r.scenes.iter().map(|sc| sc.name.clone()).collect();
        let tray_view = TrayView {
            kind: IconKind::from_state(s.state.as_ref()),
            tooltip: tooltip(name.as_deref(), s.state.as_ref(), problem.as_deref()),
            entries: tray_menu::tray_menu(
                s.state.as_ref(),
                &MenuContext {
                    name: name.as_deref(),
                    problem: problem.as_deref(),
                    writable: v.writable,
                    can_reconnect: r.service_error.is_none() && !r.requests.busy(),
                    scenes: &scene_names,
                    autostart: r.autostart,
                    autostart_label: tr("Lancer à l'ouverture de session"),
                    sleep_remaining: r.sleep_timer.remaining_minutes(),
                },
            ),
        };
        if let Some(tray) = &r.tray {
            tray.update(tray_view);
        }
        let audio_revision = r.audio_revision.wrapping_add(1);
        let toggle = s.state.and_then(|st| hotkeys::profile_toggle(&st));
        // `profile_toggle` donne la valeur à envoyer : `false` quand actif.
        let profile_on = toggle == Some(false);
        let profile_toggle_enabled = v.writable && toggle.is_some();
        if rows != r.connection_rows {
            let count = i32::try_from(rows.len()).unwrap_or(0);
            let revision = r.connection_revision.wrapping_add(1);
            self.as_mut().rust_mut().connection_rows = rows;
            self.as_mut().set_connection_count(count);
            self.as_mut().set_connection_revision(revision);
        }

        let mut h = self.as_mut();
        h.as_mut().set_audio_revision(audio_revision);
        h.as_mut().set_title(QString::from(v.title.as_str()));
        h.as_mut()
            .set_connection(QString::from(v.connection.as_str()));
        h.as_mut().set_can_reconnect(can_reconnect);
        h.as_mut().set_connected(v.connected);
        h.as_mut().set_writable(v.writable && !guided_active);
        h.as_mut()
            .set_waiting_title(QString::from(v.waiting_title.as_str()));
        h.as_mut().set_waiting(QString::from(v.waiting.as_str()));
        let banner = if v.banner.is_empty() && demo::requested() {
            tr("Démonstration : données simulées (aucun casque, aucun service)").to_string()
        } else {
            v.banner.clone()
        };
        h.as_mut().set_banner(QString::from(banner.as_str()));
        h.as_mut().set_banner_warning(v.banner_is_warning);
        h.as_mut().set_battery(battery);
        h.as_mut()
            .set_battery_text(QString::from(v.battery_text.as_str()));
        h.as_mut().set_stream(QString::from(v.stream.as_str()));
        // Charge et port, lus sur le casque (comme l'accueil de WinUI).
        let summary = momentum_core::home_presentation::headset_summary(snapshot.state.as_ref());
        h.as_mut().set_headset_status(QString::from(
            format!("{} · {}", summary.charge, summary.wearing).as_str(),
        ));
        h.as_mut().set_model(QString::from(model.as_str()));
        h.as_mut().set_firmware(QString::from(firmware.as_str()));
        h.as_mut().set_noise_mode(c.noise_mode);
        h.as_mut().set_level(display_level);
        h.as_mut().set_edit_epoch(edit_epoch);
        h.as_mut()
            .set_slider_notice(QString::from(slider_notice.as_str()));
        h.as_mut().set_legacy_presets(legacy_presets);
        h.as_mut()
            .set_guided_state(QString::from(guided_state.as_str()));
        h.as_mut().set_anti_wind(c.anti_wind);
        h.as_mut().set_profile_on(profile_on);
        h.as_mut()
            .set_profile_toggle_enabled(profile_toggle_enabled);
        // Un réglage grisé dit pourquoi (audio spatial arrêté, profil
        // personnalisé sélectionné, valeur non lue).
        h.as_mut()
            .set_spatial_reason(QString::from(availability.spatial.hint().as_str()));
        h.as_mut()
            .set_head_tracking_reason(QString::from(availability.tracking.hint().as_str()));
        h.as_mut()
            .set_touch_reason(QString::from(availability.touch.hint().as_str()));
        h.as_mut()
            .set_multipoint_reason(QString::from(availability.multipoint.hint().as_str()));
        h.as_mut()
            .set_smart_pause_reason(QString::from(availability.smart_pause.hint().as_str()));
        h.as_mut().set_spatial(c.spatial_on);
        h.as_mut().set_spatial_enabled(c.spatial_enabled);
        h.as_mut().set_head_tracking(c.head_tracking_on);
        h.as_mut()
            .set_head_tracking_enabled(c.head_tracking_enabled);
        h.as_mut().set_touch(c.touch_on);
        h.as_mut().set_touch_enabled(c.touch_enabled);
        h.as_mut().set_multipoint(multipoint == Some(true));
        h.as_mut().set_multipoint_enabled(multipoint_enabled);
        h.as_mut().set_smart_pause(st.smart_pause.on);
        h.as_mut().set_smart_pause_enabled(st.smart_pause.enabled);
        h.as_mut().set_auto_answer(st.auto_answer.on);
        h.as_mut().set_auto_answer_enabled(st.auto_answer.enabled);
        h.as_mut().set_comfort(st.comfort_call.on);
        h.as_mut().set_comfort_enabled(st.comfort_call.enabled);
        h.as_mut().set_transparency_pause(st.transparency_pause.on);
        h.as_mut()
            .set_transparency_pause_enabled(st.transparency_pause.enabled);
        h.as_mut().set_battery_protection(st.battery_protection.on);
        h.as_mut()
            .set_battery_protection_enabled(st.battery_protection.enabled);
        h.as_mut().set_auto_off(st.auto_off);
        h.as_mut().set_auto_off_enabled(st.auto_off_enabled);
        h.as_mut().set_sidetone(st.sidetone);
        h.as_mut().set_sidetone_enabled(st.sidetone_enabled);
        h.as_mut().set_prompt_mode(st.prompt_mode);
        h.as_mut().set_prompts_enabled(st.prompts_enabled);
        h.as_mut().set_prompt_volume(display_prompt);
        h.as_mut()
            .set_prompt_volume_enabled(st.prompt_volume_enabled);
        h.as_mut().set_headset_name(QString::from(st.name.as_str()));
        h.as_mut().set_rename_enabled(st.rename_enabled);
        h.as_mut().set_audio_mode(sv.audio_mode);
        h.as_mut().set_modes_enabled(sv.modes_enabled);
        h.as_mut().set_profile_available(sv.profile_available);
        h.as_mut()
            .set_preset_names(string_list(sv.preset_names.iter().map(String::as_str)));
        h.as_mut().set_preset_index(sv.current_preset);
        let user_preset = usize::try_from(sv.current_preset)
            .ok()
            .and_then(|i| presets.get(i))
            .filter(|p| !p.builtin)
            .map_or_else(QString::default, |p| QString::from(p.name.as_str()));
        h.as_mut().set_user_preset(user_preset);
        h.as_mut().set_ab_ready(ab_ready);
        h.as_mut().set_ab_label(QString::from(ab_label));
        if let Some(eq) = eq {
            h.as_mut().set_bass_boost(eq.bass_boost);
            h.as_mut()
                .set_band_count(i32::try_from(eq.gains.len()).unwrap_or(0));
            h.as_mut().set_min_gain(f64::from(eq.min_gain) / 10.0);
            h.as_mut().set_max_gain(f64::from(eq.max_gain) / 10.0);
            let revision = h.rust().eq_revision.wrapping_add(1);
            h.as_mut().set_eq_revision(revision);
        }
    }

    fn tr(&self, text: &QString) -> QString {
        QString::from(momentum_core::i18n::translate(&text.to_string()).as_str())
    }

    fn band_gain(&self, index: i32) -> f64 {
        if let Ok(band) = u8::try_from(index)
            && let Some(value) = self.rust().slider_edits.value(SliderKey::Band(band))
        {
            return f64::from(value) / 10.0;
        }
        usize::try_from(index)
            .ok()
            .and_then(|i| {
                self.rust()
                    .snapshot
                    .equalizer
                    .as_ref()?
                    .gains
                    .get(i)
                    .copied()
            })
            .map_or(0.0, |g| f64::from(g) / 10.0)
    }

    fn band_label(&self, index: i32) -> QString {
        let count = self
            .rust()
            .snapshot
            .equalizer
            .as_ref()
            .map_or(0, |e| e.gains.len());
        match usize::try_from(index) {
            Ok(i) if i < count => QString::from(band_label(i, count).as_str()),
            _ => QString::default(),
        }
    }

    fn set_noise_mode_index(self: Pin<&mut Self>, index: i32) {
        let mode = match index {
            0 => NoiseModeRequest::Adaptive,
            1 => NoiseModeRequest::Custom,
            _ => NoiseModeRequest::Off,
        };
        self.send(Command::SetMode(mode));
    }

    fn reconnect_headset(mut self: Pin<&mut Self>) {
        if self.rust().service_error.is_none() && !self.rust().requests.busy() {
            self.as_mut().set_reconnect_notice(QString::default());
            self.send(Command::ReconnectHeadset);
        }
    }

    fn send_level(self: Pin<&mut Self>, level: i32) {
        self.send(Command::SetLevel(level.clamp(0, 100) as u8));
    }

    fn send_anti_wind(self: Pin<&mut Self>, on: bool) {
        self.send(Command::SetAntiWind(on));
    }

    fn send_spatial(self: Pin<&mut Self>, on: bool) {
        self.send(Command::SetSpatial(on));
    }

    fn send_head_tracking(self: Pin<&mut Self>, on: bool) {
        self.send(Command::SetHeadTracking(on));
    }

    fn send_touch(self: Pin<&mut Self>, on: bool) {
        self.send(Command::SetTouchControls(on));
    }

    fn send_multipoint(self: Pin<&mut Self>, on: bool) {
        self.send(Command::SetMultipoint(on));
    }

    fn send_smart_pause(self: Pin<&mut Self>, on: bool) {
        self.send(Command::SetSmartPause(on));
    }

    fn send_auto_answer(self: Pin<&mut Self>, on: bool) {
        self.send(Command::SetAutoAnswer(on));
    }

    fn send_comfort(self: Pin<&mut Self>, on: bool) {
        self.send(Command::SetComfortCall(on));
    }

    fn send_transparency_pause(self: Pin<&mut Self>, on: bool) {
        self.send(Command::SetTransparencyPause(on));
    }

    fn send_battery_protection(self: Pin<&mut Self>, on: bool) {
        self.send(Command::SetBatteryProtection(on));
    }

    fn send_sidetone_index(self: Pin<&mut Self>, index: i32) {
        if let Some(&level) = usize::try_from(index)
            .ok()
            .and_then(|i| SIDETONE_LEVELS.get(i))
        {
            self.send(Command::SetSidetone(level));
        }
    }

    fn send_auto_off_index(self: Pin<&mut Self>, index: i32) {
        if let Some(&seconds) = usize::try_from(index)
            .ok()
            .and_then(|i| AUTO_OFF_CHOICES.get(i))
        {
            self.send(Command::SetAutoOff(seconds));
        }
    }

    fn send_prompt_mode_index(self: Pin<&mut Self>, index: i32) {
        self.send(Command::SetPromptMode(if index == 0 {
            PromptMode::TonesOnly
        } else {
            PromptMode::TonesAndVoice
        }));
    }

    fn send_prompt_volume(self: Pin<&mut Self>, percent: i32) {
        // Plusieurs % donnent la même valeur du casque : on compare celles-ci.
        let value = prompt_volume_from_percent(percent.clamp(0, 100) as u8);
        let current = self
            .rust()
            .snapshot
            .info
            .as_ref()
            .and_then(|i| i.prompt_volume);
        if current.is_some_and(|c| c != value)
            || self
                .rust()
                .slider_edits
                .value(SliderKey::PromptVolume)
                .is_some()
        {
            self.send(Command::SetPromptVolume(value));
        }
    }

    fn rename(self: Pin<&mut Self>, name: QString) -> QString {
        let name = name.to_string().trim().to_string();
        let current = self
            .rust()
            .snapshot
            .info
            .as_ref()
            .and_then(|i| i.name.clone());
        if let Err(e) = check_name(&name) {
            return QString::from(e.to_string().as_str());
        }
        if current.as_deref() == Some(name.as_str()) {
            return QString::from(tr("nom refusé : c'est déjà le nom du casque"));
        }
        self.send(Command::SetName(name));
        QString::default()
    }

    fn send_audio_mode_index(self: Pin<&mut Self>, index: i32) {
        self.send(match index {
            1 => Command::SetSpeechClarity(true),
            2 => Command::SetSoundProfile(true),
            _ => Command::SetSpeechClarity(false),
        });
    }

    fn send_band(self: Pin<&mut Self>, index: i32, db: f64) {
        let tenths = (db * 10.0)
            .round()
            .clamp(f64::from(i8::MIN), f64::from(i8::MAX)) as i8;
        if let Ok(band) = u8::try_from(index) {
            self.send(Command::SetEqBand(band, tenths));
        }
    }

    fn send_bass_boost(self: Pin<&mut Self>, on: bool) {
        self.send(Command::SetBassBoost(on));
    }

    fn send_flat(self: Pin<&mut Self>) {
        self.send(Command::SetEqFlat);
    }

    fn paired_row(&self, index: i32) -> Option<&viewmodel::ConnectionRow> {
        usize::try_from(index)
            .ok()
            .and_then(|i| self.rust().connection_rows.get(i))
    }

    fn connection_name(&self, index: i32) -> QString {
        self.paired_row(index)
            .map(|r| QString::from(r.name.as_str()))
            .unwrap_or_default()
    }

    fn connection_status(&self, index: i32) -> QString {
        self.paired_row(index)
            .map(|r| QString::from(r.status.as_str()))
            .unwrap_or_default()
    }

    fn connection_action(&self, index: i32) -> QString {
        self.paired_row(index)
            .map(|r| QString::from(r.action.as_str()))
            .unwrap_or_default()
    }

    fn connection_connects(&self, index: i32) -> bool {
        self.paired_row(index).is_some_and(|r| r.connect)
    }

    fn connection_can_act(&self, index: i32) -> bool {
        self.paired_row(index).is_some_and(|r| r.can_act)
    }

    fn toggle_connection(self: Pin<&mut Self>, index: i32) {
        let Some(row) = self.paired_row(index).filter(|r| r.can_act).cloned() else {
            return;
        };
        let Ok(index) = usize::try_from(index) else {
            return;
        };
        let device = self
            .rust()
            .snapshot
            .connections
            .get(index)
            .map(|c| c.id.clone())
            .filter(|id| !id.is_empty());
        self.send(Command::ToggleConnection {
            index,
            name: row.name,
            connect: row.connect,
            device,
        });
    }

    fn scene_edit_select(mut self: Pin<&mut Self>, index: i32) {
        if let Ok(i) = usize::try_from(index)
            && i != self.rust().scene_editor.selected()
        {
            self.as_mut().rust_mut().scene_editor.select(i);
            let form = self.rust().scene_editor.form();
            self.as_mut().rust_mut().scene_form = form;
            self.as_mut().push_scene_editor(None);
        }
    }

    fn scene_edit_action(mut self: Pin<&mut Self>, action: QString) {
        let notice = {
            let editor = &mut self.as_mut().rust_mut().scene_editor;
            match action.to_string().as_str() {
                "nouvelle" => editor.new_scene(),
                "dupliquer" => editor.duplicate(),
                "supprimer" => editor.delete(),
                "monter" => editor.move_by(-1),
                "descendre" => editor.move_by(1),
                "enregistrer" => {
                    let result = scene_editor::save(editor);
                    let notice = match result {
                        Ok((message, _)) => message,
                        Err(reason) => trf("Non enregistré : {}", &[&reason]),
                    };
                    // Les raccourcis KDE des scènes suivent au prochain
                    // démarrage du client.
                    self.as_mut().reload_scene_editor();
                    self.as_mut().reload_scenes();
                    self.as_mut().push_scene_editor(Some(notice));
                    return;
                }
                "annuler" => {
                    self.as_mut().reload_scene_editor();
                    self.as_mut()
                        .push_scene_editor(Some(tr("Modifications abandonnées.").to_string()));
                    return;
                }
                _ => return,
            }
            None
        };
        let form = self.rust().scene_editor.form();
        self.as_mut().rust_mut().scene_form = form;
        self.as_mut().push_scene_editor(notice);
    }

    fn set_scene_form(
        mut self: Pin<&mut Self>,
        name: QString,
        level: QString,
        choices: QString,
        auto_time: QString,
    ) {
        let c: Vec<i32> = choices
            .to_string()
            .split(',')
            .map(|v| v.trim().parse().unwrap_or(0))
            .collect();
        let get = |i: usize| c.get(i).copied().unwrap_or(0);
        let (sound, spatial, noise, anti_wind, touch, equalizer, bass) =
            (get(0), get(1), get(2), get(3), get(4), get(5), get(6));
        let form = viewmodel::SceneForm {
            name: name.to_string(),
            sound,
            spatial,
            noise,
            level: level.to_string(),
            anti_wind,
            touch,
            equalizer,
            bass_boost: bass,
            auto: get(7),
            auto_time: auto_time.to_string(),
        };
        if form == self.rust().scene_form {
            return;
        }
        self.as_mut().rust_mut().scene_editor.set_form(&form);
        self.as_mut().rust_mut().scene_form = form;
        self.as_mut().push_scene_editor(None);
    }

    fn save_current_scene(mut self: Pin<&mut Self>, name: QString, replace: bool) {
        let snapshot = self.rust().snapshot.clone();
        let result = snapshot
            .state
            .as_ref()
            .ok_or_else(|| tr("Aucun état connu à enregistrer.").to_string())
            .and_then(|state| {
                momentum_core::scene_capture::save_current(
                    &name.to_string(),
                    state,
                    snapshot.equalizer.as_ref(),
                    snapshot
                        .info
                        .as_ref()
                        .filter(|_| snapshot.read_only.is_none()),
                    replace,
                )
                .map_err(|e| e.to_string())
            });
        let (message, ok) = match result {
            Ok(scene) => {
                self.as_mut().rust_mut().user_presets = paths::load_user_presets();
                self.as_mut().reload_scenes();
                self.as_mut().refresh();
                (
                    trf(
                        "Scène « {} » enregistrée (rien n'a été envoyé au casque).",
                        &[&scene.name],
                    ),
                    true,
                )
            }
            Err(error) => (trf("Non enregistré : {}", &[&error]), false),
        };
        self.as_mut()
            .set_scene_result(QString::from(message.as_str()));
        self.as_mut().set_scene_result_ok(ok);
    }

    fn reload_scenes(mut self: Pin<&mut Self>) {
        // Une modification en cours dans l'éditeur n'est pas perdue.
        if !self.rust().scene_editor.dirty() {
            self.as_mut().reload_scene_editor();
            self.as_mut().push_scene_editor(None);
        }
        let (scenes, errors) = paths::load_scenes();
        let names = string_list(scenes.iter().map(|s| s.name.as_str()));
        let previews: Vec<String> = scenes.iter().map(viewmodel::scene_preview).collect();
        self.as_mut().rust_mut().scenes = scenes;
        self.as_mut().set_scene_names(names);
        self.as_mut()
            .set_scene_previews(string_list(previews.iter().map(String::as_str)));
        self.as_mut()
            .set_scene_problems(QString::from(errors.join("\n").as_str()));
        // Un renommage ou une suppression de scène a pu changer le panneau.
        self.as_mut().rust_mut().panel_prefs = paths::load_panel_prefs();
        self.as_mut().rust_mut().panel_loaded = paths::read_panel_text();
        self.as_mut().push_panel();
    }

    /// Recopie le contenu du panneau rapide dans les propriétés QML.
    fn push_panel(mut self: Pin<&mut Self>) {
        let all: Vec<String> = self.rust().scenes.iter().map(|s| s.name.clone()).collect();
        let prefs = self.rust().panel_prefs.clone();
        self.as_mut().set_panel_noise(prefs.noise);
        self.as_mut().set_panel_level(prefs.level);
        self.as_mut().set_panel_profile(prefs.profile);
        self.as_mut().set_panel_media(prefs.media);
        let shown = prefs.shown_scenes(&all);
        self.as_mut()
            .set_panel_scenes(string_list(shown.iter().map(String::as_str)));
    }

    /// Écrit `panneau.txt` ; relu si le fichier a changé entre-temps.
    fn store_panel(mut self: Pin<&mut Self>) {
        let text = self.rust().panel_prefs.to_text();
        let written = paths::panel_file()
            .ok_or_else(|| tr("dossier des données introuvable").to_string())
            .and_then(|path| {
                paths::write_if_unchanged(&path, self.rust().panel_loaded.as_deref(), &text)
            });
        let notice = match written {
            Ok(()) => {
                self.as_mut().rust_mut().panel_loaded = Some(text);
                tr("Panneau enregistré.").to_string()
            }
            Err(e) => {
                self.as_mut().rust_mut().panel_prefs = paths::load_panel_prefs();
                self.as_mut().rust_mut().panel_loaded = paths::read_panel_text();
                trf("Panneau non enregistré : {}.", &[&e])
            }
        };
        self.as_mut()
            .set_panel_notice(QString::from(notice.as_str()));
        self.push_panel();
    }

    fn set_panel_option(mut self: Pin<&mut Self>, key: QString, shown: bool) {
        let prefs = &mut self.as_mut().rust_mut().panel_prefs;
        match key.to_string().as_str() {
            "bruit" => prefs.noise = shown,
            "niveau" => prefs.level = shown,
            "profil" => prefs.profile = shown,
            "lecteurs" => prefs.media = shown,
            _ => return,
        }
        self.store_panel();
    }

    fn media_action(mut self: Pin<&mut Self>, action: QString) {
        let Some(media) = momentum_client::media::MediaAction::parse(&action.to_string()) else {
            return;
        };
        self.as_mut().start_media(media);
    }

    fn start_media(mut self: Pin<&mut Self>, media: momentum_client::media::MediaAction) {
        let qt_thread = self.qt_thread();
        if let Err(reason) = momentum_client::media::dispatch(media, move |result| {
            if let Err(reason) = result {
                let _ = qt_thread.queue(move |headset| {
                    headset.notice(trf("{} : {}", &[&media.label(), &reason]))
                });
            }
        }) {
            self.as_mut()
                .notice(trf("{} : {}", &[&media.label(), &reason]));
        }
    }

    fn set_panel_scene(mut self: Pin<&mut Self>, name: QString, shown: bool) {
        let all: Vec<String> = self.rust().scenes.iter().map(|s| s.name.clone()).collect();
        let name = name.to_string();
        let result = self
            .as_mut()
            .rust_mut()
            .panel_prefs
            .set_scene(&all, &name, shown);
        match result {
            Ok(()) => self.store_panel(),
            Err(reason) => {
                self.as_mut()
                    .set_panel_notice(QString::from(reason.as_str()));
                // La case revient à l'état enregistré.
                self.push_panel();
            }
        }
    }

    fn send_profile(self: Pin<&mut Self>, on: bool) {
        let snapshot = &self.rust().snapshot;
        // `profile_toggle` donne la valeur à envoyer : l'inverse de l'état.
        let current = snapshot
            .state
            .filter(|_| snapshot.read_only.is_none())
            .and_then(|s| hotkeys::profile_toggle(&s));
        if current == Some(on) {
            self.send(Command::SetSoundProfile(on));
        }
    }

    fn apply_scene(self: Pin<&mut Self>, index: i32) {
        let Some(name) = usize::try_from(index)
            .ok()
            .and_then(|i| self.rust().scenes.get(i).map(|s| s.name.clone()))
        else {
            return;
        };
        self.send(Command::ApplyScene(name));
    }

    fn reload_battery(mut self: Pin<&mut Self>, span: i32) {
        let now = unix_now();
        let log = paths::battery_file()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|text| BatteryLog::parse(&text, now))
            .unwrap_or_default();
        let current = self.rust().snapshot.state.map(|s| s.battery);
        let span_index = usize::try_from(span).unwrap_or(0);
        let view = viewmodel::battery_view(&log, now, span_index, current);
        let details: Vec<String> = view
            .details
            .iter()
            .map(|r| trf("{} : {}", &[&r.label, &r.value]))
            .collect();
        let revision = self.rust().battery_revision.wrapping_add(1);
        self.as_mut().rust_mut().battery_path = view.path;
        self.as_mut().set_battery_span(span);
        self.as_mut()
            .set_battery_current(QString::from(view.current.as_str()));
        self.as_mut()
            .set_battery_estimate(QString::from(view.estimate.as_str()));
        self.as_mut()
            .set_battery_axis(QString::from(view.axis_start.as_str()));
        self.as_mut()
            .set_battery_details(string_list(details.iter().map(String::as_str)));
        let events = momentum_core::journal::load(now);
        let autonomy = momentum_core::battery_log::autonomy_lines(&log, &events);
        self.as_mut()
            .set_battery_autonomy(string_list(autonomy.iter().map(String::as_str)));
        let usage = momentum_core::battery_log::usage_lines(&log, &events, now);
        self.as_mut()
            .set_battery_usage(string_list(usage.iter().map(String::as_str)));
        let journal = momentum_core::journal::lines(&events, now, 30);
        self.as_mut()
            .set_journal_lines(string_list(journal.iter().map(String::as_str)));
        self.as_mut().set_battery_revision(revision);
    }

    fn battery_chart(&self, width: f64, height: f64) -> QString {
        QString::from(scale_path(&self.rust().battery_path, width, height).as_str())
    }

    fn audio_rows(&self, section: QString) -> QStringList {
        let r = self.rust();
        let connections: Vec<_> = r
            .snapshot
            .connections
            .iter()
            .enumerate()
            .map(|(i, c)| c.to_connection(i))
            .collect();
        let name = r
            .snapshot
            .info
            .as_ref()
            .and_then(|i| i.name.clone())
            .or_else(|| r.snapshot.device_name.clone());
        let v = viewmodel::pipewire_audio_view(
            &viewmodel::AudioInputs {
                device_name: name.as_deref(),
                state: r.snapshot.state.as_ref(),
                connections: &connections,
                control_since: r.control_since.as_deref(),
                connections_at: r.connections_at.as_deref(),
                codec_since: r.codec_since.as_deref(),
                rate_since: r.rate_since.as_deref(),
                windows: None,
                windows_at: None,
            },
            r.pipewire_audio.as_ref(),
            r.pipewire_at.as_deref(),
        );
        let rows = |rows: Vec<viewmodel::InfoRow>| -> Vec<String> {
            rows.into_iter()
                .map(|row| format!("{} : {}\t{}", row.label, row.value, row.source))
                .collect()
        };
        let lines = match section.to_string().as_str() {
            "constats" => v
                .findings
                .into_iter()
                .map(|(problem, text)| format!("{} {text}", if problem { "⚠" } else { "•" }))
                .collect(),
            "pilotage" => rows(v.control),
            "systeme" => rows(v.windows),
            "flux" => rows(v.stream),
            _ => Vec::new(),
        };
        string_list(lines.iter().map(String::as_str))
    }

    fn reload_audio(mut self: Pin<&mut Self>) {
        if *self.audio_reading() {
            return;
        }
        let r = self.rust();
        let id = r
            .snapshot
            .headset_id
            .clone()
            .filter(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit()));
        let session = r.snapshot.session;
        if r.snapshot.state.is_none() || id.is_none() {
            self.as_mut().rust_mut().pipewire_audio = Some(Err(AudioReadError::NoIdentity));
            let revision = self.rust().audio_revision.wrapping_add(1);
            self.as_mut().set_audio_revision(revision);
            return;
        }
        let Some(id) = id else {
            return;
        };
        self.as_mut().set_audio_reading(true);
        let qt_thread = self.qt_thread();
        let spawned = std::thread::Builder::new()
            .name("lecture-pipewire".into())
            .spawn(move || {
                let result = if demo::requested() {
                    Ok(PipeWireAudio {
                        outputs: vec![momentum_core::pipewire_audio::Output {
                            profile: Some(momentum_core::pipewire_audio::Profile::A2dp),
                            codec: Some("AAC"),
                            default: Some(true),
                        }],
                        default_headset: Some(true),
                    })
                } else {
                    crate::pipewire::read(&id)
                };
                let codecs = if demo::requested() {
                    None
                } else {
                    momentum_core::bluetooth_codec::read(&id)
                };
                let _ = qt_thread.queue(move |mut headset| {
                    headset.as_mut().set_audio_reading(false);
                    headset.as_mut().show_codecs(codecs);
                    if !crate::pipewire::is_current(&headset.rust().snapshot, session, &id) {
                        // Un résultat de l'ancienne connexion ne devient jamais actuel.
                        headset.as_mut().reload_audio();
                        return;
                    }
                    headset.as_mut().rust_mut().pipewire_audio = Some(result);
                    headset.as_mut().rust_mut().pipewire_at = Some(clock());
                    let revision = headset.rust().audio_revision.wrapping_add(1);
                    headset.as_mut().set_audio_revision(revision);
                });
            });
        if spawned.is_err() {
            self.as_mut().set_audio_reading(false);
            self.as_mut().rust_mut().pipewire_audio = Some(Err(AudioReadError::Unavailable));
            let revision = self.rust().audio_revision.wrapping_add(1);
            self.as_mut().set_audio_revision(revision);
        }
    }

    /// Recopie les codecs proposés dans la liste de la page audio.
    fn show_codecs(
        mut self: Pin<&mut Self>,
        card: Option<momentum_core::bluetooth_codec::CodecCard>,
    ) {
        let labels: Vec<String> = card
            .iter()
            .flat_map(|c| c.choices.iter().map(|x| x.label.clone()))
            .collect();
        let active = card
            .as_ref()
            .and_then(|c| c.choices.iter().position(|x| x.active))
            .and_then(|i| i32::try_from(i).ok())
            .unwrap_or(-1);
        self.as_mut().rust_mut().codec_card = card;
        self.as_mut().set_codec_enabled(!labels.is_empty());
        self.as_mut()
            .set_codec_labels(string_list(labels.iter().map(String::as_str)));
        self.as_mut().set_codec_index(active);
    }

    fn send_codec_index(mut self: Pin<&mut Self>, index: i32) {
        let r = self.rust();
        let id = r.snapshot.headset_id.clone();
        let wanted = usize::try_from(index).ok().and_then(|i| {
            r.codec_card
                .as_ref()
                .and_then(|c| c.choices.get(i))
                .filter(|c| !c.active)
                .map(|c| c.profile.clone())
        });
        let (Some(id), Some(wanted)) = (id, wanted) else {
            return;
        };
        let qt_thread = self.as_ref().qt_thread();
        let spawned = std::thread::Builder::new()
            .name("codec".into())
            .spawn(move || {
                let result = momentum_core::bluetooth_codec::select(&id, &wanted);
                let reread = momentum_core::bluetooth_codec::read(&id);
                let _ = qt_thread.queue(move |mut headset| {
                    if let Err(reason) = result {
                        headset.as_mut().notice(reason);
                    }
                    headset.as_mut().show_codecs(reread);
                });
            });
        if spawned.is_err() {
            self.as_mut()
                .notice(tr("codec : changement refusé par PipeWire").to_string());
        }
    }

    fn export_battery(&self) -> QString {
        QString::from(export_battery_history().as_str())
    }

    fn clear_battery(mut self: Pin<&mut Self>) -> QString {
        let Some(tx) = self.rust().commands.clone() else {
            return QString::from(tr("Effacement impossible : service injoignable."));
        };
        // Sans casque aussi : connexion 0 (indifférente). Un refus du service
        // s'affiche comme pour toute demande.
        if tx.send((Command::ClearBatteryHistory, 0)).is_err() {
            return QString::from(tr("Effacement impossible : service injoignable."));
        }
        self.as_mut().rust_mut().requests.sent();
        self.as_mut().set_busy(true);
        // Le service réécrit le fichier : relecture un peu plus tard.
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(600));
            let _ = qt_thread.queue(|mut headset| {
                let span = *headset.battery_span();
                headset.as_mut().reload_battery(span);
            });
        });
        let span = *self.battery_span();
        self.as_mut().reload_battery(span);
        QString::from(tr("Effacement de l'historique demandé au service."))
    }

    fn choose_theme(mut self: Pin<&mut Self>, choice: i32) {
        let dark = choice == 1;
        if let Err(e) = momentum_core::appearance::store(dark) {
            tracing::warn!(%e, "apparence.txt");
        }
        qobject::openheadset_set_color_scheme(if dark { 2 } else { 1 });
        self.as_mut().set_theme_choice(i32::from(dark));
    }

    fn choose_language(mut self: Pin<&mut Self>, choice: i32) {
        use momentum_core::i18n::{Lang, store_pref};
        let lang = match choice {
            1 => Some(Lang::Fr),
            2 => Some(Lang::En),
            _ => None,
        };
        let notice = match store_pref(lang) {
            Ok(()) => {
                self.as_mut().set_language_choice(choice);
                tr("Langue enregistrée : appliquée au prochain lancement de l'interface.")
                    .to_string()
            }
            Err(e) => trf("Langue non enregistrée : {}.", &[&e]),
        };
        self.as_mut()
            .set_language_notice(QString::from(notice.as_str()));
    }

    fn assistant_step(&self, step: i32) -> Option<momentum_core::assistant::Step> {
        let steps = momentum_core::assistant::steps(momentum_core::assistant::Platform::Linux);
        usize::try_from(step)
            .ok()
            .and_then(|i| steps.into_iter().nth(i))
    }

    fn assistant_count(&self) -> i32 {
        momentum_core::assistant::steps(momentum_core::assistant::Platform::Linux)
            .len()
            .try_into()
            .unwrap_or(0)
    }

    fn assistant_title(&self, step: i32) -> QString {
        QString::from(self.assistant_step(step).map_or("", |s| s.title))
    }

    fn assistant_text(&self, step: i32) -> QString {
        QString::from(self.assistant_step(step).map_or("", |s| s.text))
    }

    fn assistant_bluetooth(&self, step: i32) -> bool {
        self.assistant_step(step).is_some_and(|s| {
            s.action == Some(momentum_core::assistant::StepAction::BluetoothSettings)
        })
    }

    fn assistant_shows_connection(&self, step: i32) -> bool {
        self.assistant_step(step)
            .is_some_and(|s| s.shows_connection)
    }

    fn assistant_connection_text(&self, connected: bool) -> QString {
        QString::from(momentum_core::assistant::connection_text(connected))
    }

    fn open_bluetooth_settings(&self) {
        if let Err(e) = std::process::Command::new("systemsettings")
            .arg("kcm_bluetooth")
            .spawn()
        {
            tracing::warn!(%e, "ouverture des réglages Bluetooth de KDE");
        }
    }

    fn set_update_notice(mut self: Pin<&mut Self>, enabled: bool) {
        if let Err(e) = momentum_core::update_check::store_enabled(enabled) {
            tracing::warn!(%e, "avis de nouvelle version");
        }
        self.as_mut().set_update_enabled(enabled);
        self.as_mut().set_update_text(QString::default());
        self.as_mut().set_update_url(QString::default());
    }

    fn app_version(&self) -> QString {
        QString::from(env!("CARGO_PKG_VERSION"))
    }

    fn update_check_url(&self) -> QString {
        QString::from(momentum_core::update_check::LATEST_URL)
    }

    fn update_started(mut self: Pin<&mut Self>) {
        self.as_mut()
            .set_update_text(QString::from(tr("Vérification en cours…")));
        self.as_mut().set_update_url(QString::default());
    }

    fn update_received(mut self: Pin<&mut Self>, body: &QString, error: &QString) {
        use momentum_core::update_check::Outcome;
        let current = env!("CARGO_PKG_VERSION");
        let (body, error) = (body.to_string(), error.to_string());
        let outcome = Outcome::from_response(
            current,
            if error.is_empty() {
                Ok(&body)
            } else {
                Err(&error)
            },
        );
        let url = match &outcome {
            Outcome::Available(r) => r.url.as_str(),
            _ => "",
        };
        self.as_mut().set_update_url(QString::from(url));
        self.as_mut()
            .set_update_text(QString::from(outcome.text(current).as_str()));
    }

    fn show_assistant(mut self: Pin<&mut Self>) {
        self.as_mut().set_assistant_open(true);
    }

    fn finish_assistant(mut self: Pin<&mut Self>) {
        self.as_mut().set_assistant_open(false);
        if !demo::requested()
            && let Err(e) = momentum_core::assistant::mark_seen()
        {
            tracing::warn!(%e, "assistant : état non enregistré");
        }
    }

    fn open_shortcut_settings(&self) {
        if let Err(e) = std::process::Command::new("systemsettings")
            .arg("kcm_keys")
            .spawn()
        {
            tracing::warn!(%e, "ouverture des raccourcis KDE");
        }
    }

    fn export_settings(mut self: Pin<&mut Self>, url: QString, battery: bool) {
        self.as_mut().cancel_settings();
        let result = settings_path(&url).and_then(|path| {
            let dir = paths::data_dir().ok_or(tr("Dossier des données introuvable."))?;
            momentum_core::settings_transfer::export(&dir, &path, battery)
                .map_err(|e| e.to_string())
        });
        self.as_mut().set_settings_notice(QString::from(
            result
                .unwrap_or_else(|e| trf("Export refusé : {}", &[&e]))
                .as_str(),
        ));
    }

    fn preview_settings(mut self: Pin<&mut Self>, url: QString, battery: bool) {
        self.as_mut().cancel_settings();
        let result = settings_path(&url).and_then(|path| {
            let dir = paths::data_dir().ok_or(tr("Dossier des données introuvable."))?;
            momentum_core::settings_transfer::prepare_import(&dir, &path, battery)
                .map_err(|e| e.to_string())
        });
        let message = match result {
            Ok(plan) => {
                let summary = plan.summary().to_string();
                self.as_mut().rust_mut().settings_plan = Some(plan);
                self.as_mut().set_settings_ready(true);
                summary
            }
            Err(error) => trf("Import refusé : {}", &[&error]),
        };
        self.as_mut()
            .set_settings_notice(QString::from(message.as_str()));
    }

    fn confirm_settings(mut self: Pin<&mut Self>) {
        let Some(plan) = self.as_mut().rust_mut().settings_plan.take() else {
            return;
        };
        self.as_mut().set_settings_ready(false);
        let message = plan
            .apply()
            .unwrap_or_else(|e| trf("Import refusé : {}", &[&e]));
        self.as_mut()
            .set_settings_notice(QString::from(message.as_str()));
    }

    fn cancel_settings(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().settings_plan = None;
        self.as_mut().set_settings_ready(false);
        self.as_mut()
            .set_settings_notice(QString::from(tr("Import annulé.")));
    }

    fn set_autostart_enabled(mut self: Pin<&mut Self>, on: bool) {
        if let Err(e) = autostart::set(on) {
            tracing::warn!(%e, "lancement à l'ouverture de session");
        }
        self.as_mut().set_autostart(autostart::is_enabled());
    }

    fn diagnostic(&self) -> QString {
        let r = self.rust();
        let s = &r.snapshot;
        let now = unix_now();
        let incidents: Vec<(u64, String)> = r
            .incidents
            .iter()
            .map(|(time, message)| (now.saturating_sub(*time), message.clone()))
            .collect();
        // Dossier personnel, nom d'utilisateur et noms d'appareils masqués.
        let home = std::env::var("HOME").unwrap_or_default();
        let user = std::env::var("USER").unwrap_or_default();
        let system = std::fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|text| diagnostic::os_release_name(&text));
        let battery_entries = paths::battery_file()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map_or(0, |text| BatteryLog::parse(&text, now).entries().len());
        let mut secrets: Vec<&str> = vec![home.as_str(), user.as_str()];
        secrets.extend(s.device_name.as_deref());
        secrets.extend(s.info.as_ref().and_then(|i| i.name.as_deref()));
        secrets.extend(s.connections.iter().map(|d| d.name.as_str()));
        let text = diagnostic::build(&DiagnosticInput {
            app_version: env!("CARGO_PKG_VERSION"),
            os_version: system.as_deref(),
            connected: s.state.is_some(),
            read_only: s.read_only.as_deref(),
            info: s.info.as_ref(),
            state: s.state.as_ref(),
            eq_bands: s.equalizer.as_ref().map(|e| e.gains.len()),
            paired_devices: s.state.is_some().then_some(s.connections.len()),
            battery_entries,
            incidents: &incidents,
            secrets: &secrets,
        });
        QString::from(text.as_str())
    }

    fn issue_url(&self, diagnostic: &QString) -> QString {
        let system = std::fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|text| diagnostic::os_release_name(&text));
        let url = diagnostic::issue_url(
            env!("CARGO_PKG_VERSION"),
            diagnostic::ISSUE_INTERFACE_KDE,
            system.as_deref(),
            &diagnostic.to_string(),
        );
        QString::from(url.as_str())
    }

    fn notice(mut self: Pin<&mut Self>, text: String) {
        self.as_mut().set_eq_notice(QString::from(text.as_str()));
    }

    fn save_preset(mut self: Pin<&mut Self>, name: QString) -> bool {
        let Some(gains) = self
            .rust()
            .snapshot
            .equalizer
            .as_ref()
            .map(|e| e.gains.clone())
        else {
            return false;
        };
        let name = name.to_string().trim().to_string();
        // Relu puis modifié : rien d'enregistré par une autre interface n'est perdu.
        let Some(topology) = self.rust().snapshot.eq_topology() else {
            return false;
        };
        match paths::upsert_user_preset_for(&name, &gains, &topology) {
            Ok(list) => {
                self.as_mut().rust_mut().user_presets = list;
                self.as_mut()
                    .notice(trf("Préréglage « {} » enregistré sur ce PC.", &[&name]));
                self.refresh();
                true
            }
            Err(reason) => {
                self.notice(trf("Préréglage non enregistré : {}.", &[&reason]));
                false
            }
        }
    }

    fn bind_legacy_presets(mut self: Pin<&mut Self>) {
        let Some(topology) = self.rust().snapshot.eq_topology() else {
            return;
        };
        match paths::bind_legacy_presets(&topology) {
            Ok(list) => {
                self.as_mut().rust_mut().user_presets = list;
                self.as_mut().notice(
                    tr("Association enregistrée sur ce PC, sans modifier le casque.").into(),
                );
            }
            Err(reason) => self.as_mut().notice(reason),
        }
        self.refresh();
    }

    fn delete_user_preset(mut self: Pin<&mut Self>) {
        let name = self.user_preset().to_string();
        if name.is_empty() {
            return;
        }
        let text = match paths::remove_user_preset(&name) {
            Ok(list) => {
                self.as_mut().rust_mut().user_presets = list;
                trf("Préréglage « {} » supprimé.", &[&name])
            }
            Err(e) => trf("Suppression non enregistrée : {}.", &[&e]),
        };
        self.as_mut().notice(text);
        self.refresh();
    }

    fn apply_gains_text(self: Pin<&mut Self>, text: QString) -> bool {
        let Some(eq) = self.rust().snapshot.equalizer.clone() else {
            return false;
        };
        match presets::parse_gains_db(&text.to_string(), eq.gains.len(), eq.min_gain, eq.max_gain) {
            Ok(gains) if gains == eq.gains => {
                self.notice(tr("Ce sont déjà les gains du casque.").to_string());
                false
            }
            Ok(gains) => {
                self.send(Command::SetEqGains(gains));
                true
            }
            Err(reason) => {
                self.notice(trf("Gains non appliqués : {}.", &[&reason]));
                false
            }
        }
    }

    fn export_journal(&self) -> QString {
        QString::from(momentum_core::journal::export(unix_now()).as_str())
    }

    fn clear_journal(mut self: Pin<&mut Self>) -> QString {
        let Some(tx) = self.rust().commands.clone() else {
            return QString::from(tr("Effacement impossible : service injoignable."));
        };
        if tx.send((Command::ClearJournal, 0)).is_err() {
            return QString::from(tr("Effacement impossible : service injoignable."));
        }
        self.as_mut().rust_mut().requests.sent();
        self.as_mut().set_busy(true);
        // Le service réécrit le fichier : relecture un peu plus tard.
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(600));
            let _ = qt_thread.queue(|mut headset| {
                let span = *headset.battery_span();
                headset.as_mut().reload_battery(span);
            });
        });
        QString::from(tr("Effacement du journal demandé au service."))
    }

    fn set_notification(mut self: Pin<&mut Self>, kind: i32, on: bool) {
        let mut prefs = momentum_core::alerts::NotificationPrefs::load();
        match kind {
            0 => prefs.low_battery = on,
            1 => prefs.connection = on,
            2 => prefs.idle = on,
            _ => prefs.full = on,
        }
        if let Err(e) = prefs.store() {
            tracing::warn!(%e, "notifications.txt");
        }
        let saved = momentum_core::alerts::NotificationPrefs::load();
        self.as_mut().set_notify_low_battery(saved.low_battery);
        self.as_mut().set_notify_connection(saved.connection);
        self.as_mut().set_notify_idle(saved.idle);
        self.as_mut().set_notify_full(saved.full);
    }

    fn export_apo(self: Pin<&mut Self>) {
        let Some(eq) = self.rust().snapshot.equalizer.as_ref() else {
            return;
        };
        let notice = match presets::format_graphic_eq(&eq.gains) {
            Err(e) => e,
            Ok(text) => match paths::export_file("momentum-egaliseur-apo", "txt", unix_now()) {
                Some(path) => match std::fs::write(&path, text) {
                    Ok(()) => trf(
                        "Courbe exportée pour Equalizer APO dans {}.",
                        &[&(path.display())],
                    ),
                    Err(e) => trf("Export de la courbe impossible : {}.", &[&e]),
                },
                None => tr("Export impossible : dossier personnel introuvable.").to_string(),
            },
        };
        self.notice(notice);
    }

    fn export_curve(self: Pin<&mut Self>) {
        let r = self.rust();
        let Some(eq) = r.snapshot.equalizer.as_ref() else {
            return;
        };
        let model = r.snapshot.info.as_ref().and_then(|i| i.model.as_deref());
        let text = presets::format_curve(model, &eq.gains, eq.bass_boost);
        let notice = match paths::export_file("momentum-egaliseur", "txt", unix_now()) {
            Some(path) => match std::fs::write(&path, text) {
                Ok(()) => trf("Courbe exportée dans {}.", &[&(path.display())]),
                Err(e) => trf("Export de la courbe impossible : {}.", &[&e]),
            },
            None => tr("Export impossible : dossier personnel introuvable.").to_string(),
        };
        self.notice(notice);
    }

    fn import_curve(mut self: Pin<&mut Self>, url: QString) {
        let Some(eq) = self.rust().snapshot.equalizer.clone() else {
            return;
        };
        let url = url.to_string();
        let path = std::path::PathBuf::from(url.strip_prefix("file://").unwrap_or(&url));
        let model = self
            .rust()
            .snapshot
            .info
            .as_ref()
            .and_then(|i| i.model.clone());
        let parsed = std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| {
                presets::parse_curve(
                    &text,
                    model.as_deref(),
                    eq.gains.len(),
                    eq.min_gain,
                    eq.max_gain,
                )
            });
        let notice = match parsed {
            Ok(curve) => {
                if curve.gains != eq.gains {
                    self.as_mut().send(Command::SetEqGains(curve.gains));
                }
                if let Some(on) = curve.bass_boost.filter(|&on| on != eq.bass_boost) {
                    self.as_mut().send(Command::SetBassBoost(on));
                }
                trf("Courbe importée depuis {}.", &[&(path.display())])
            }
            Err(reason) => trf("Courbe non importée : {}.", &[&reason]),
        };
        self.notice(notice);
    }

    fn export_profile(self: Pin<&mut Self>) {
        match paths::export_file("momentum-profil", "json", unix_now()) {
            Some(path) => self.send(Command::ExportProfile(path)),
            None => {
                self.notice(tr("Export impossible : dossier personnel introuvable.").to_string())
            }
        }
    }

    fn guided_action(mut self: Pin<&mut Self>, action: i32) {
        let action = match action {
            0 => GuidedAction::Start,
            1 => GuidedAction::Less,
            2 => GuidedAction::Reference,
            3 => GuidedAction::More,
            4 => GuidedAction::Next,
            5 => GuidedAction::Initial,
            6 => GuidedAction::Result,
            7 => GuidedAction::Restore,
            8 => GuidedAction::Dismiss,
            _ => return,
        };
        let snapshot = self.rust().snapshot.clone();
        let busy = self.rust().requests.busy();
        let drafts = !self.rust().slider_edits.is_empty();
        if action == GuidedAction::Start
            && self
                .rust()
                .guided_eq
                .view(&snapshot, busy, drafts)
                .can_start
        {
            let Some(eq) = snapshot.equalizer.as_ref() else {
                return;
            };
            if let Err(error) = paths::save_guided_reference(eq) {
                self.as_mut().notice(trf(
                    "Copie initiale impossible : {}. Assistant non démarré.",
                    &[&error],
                ));
                self.refresh();
                return;
            }
            self.as_mut().rust_mut().ab = AbCompare::default();
        }
        match self
            .as_mut()
            .rust_mut()
            .guided_eq
            .action(action, &snapshot, busy, drafts)
        {
            Ok(Some(command)) => {
                if !self.as_mut().send_raw(command) {
                    self.as_mut().rust_mut().guided_eq.rejected();
                }
            }
            Ok(None) => {}
            Err(reason) => self.as_mut().notice(reason.into()),
        }
        self.refresh();
    }

    fn guided_save(mut self: Pin<&mut Self>, name: QString) -> bool {
        let result = self
            .rust()
            .guided_eq
            .curve_to_save(&self.rust().snapshot, self.rust().requests.busy())
            .map_err(str::to_string)
            .and_then(|(gains, topology)| {
                paths::create_user_preset_for(name.to_string().trim(), &gains, &topology)
            });
        let saved = match result {
            Ok(list) => {
                self.as_mut().rust_mut().user_presets = list;
                self.as_mut().rust_mut().guided_eq.saved();
                true
            }
            Err(reason) => {
                self.as_mut().notice(reason);
                false
            }
        };
        self.refresh();
        saved
    }

    fn remember_a(mut self: Pin<&mut Self>) {
        let Some(gains) = self
            .rust()
            .snapshot
            .equalizer
            .as_ref()
            .map(|e| e.gains.clone())
        else {
            return;
        };
        let Some(topology) = self.rust().snapshot.eq_topology() else {
            return;
        };
        if let Err(reason) = self.as_mut().rust_mut().ab.remember_for(&topology, &gains) {
            self.notice(reason.into());
            return;
        }
        self.as_mut().notice(
            tr("Courbe A mémorisée : modifiez l'égaliseur (B), puis comparez.").to_string(),
        );
        self.refresh();
    }

    fn toggle_ab(mut self: Pin<&mut Self>) {
        let Some(current) = self
            .rust()
            .snapshot
            .equalizer
            .as_ref()
            .map(|e| e.gains.clone())
        else {
            return;
        };
        let Some(topology) = self.rust().snapshot.eq_topology() else {
            return;
        };
        match self.as_mut().rust_mut().ab.toggle_for(&topology, &current) {
            Ok(Some(gains)) if gains != current => self.as_mut().send(Command::SetEqGains(gains)),
            Err(reason) => self.as_mut().notice(reason.into()),
            _ => {}
        }
        self.refresh();
    }

    fn apply_preset_index(mut self: Pin<&mut Self>, index: i32) {
        let preset = usize::try_from(index)
            .ok()
            .and_then(|i| self.rust().all_presets().get(i).cloned());
        if let Some(preset) = preset {
            match self
                .rust()
                .snapshot
                .eq_topology()
                .ok_or(tr("Topologie de l'égaliseur non disponible."))
                .and_then(|t| preset.check_topology(&t))
            {
                Ok(()) => self.send(Command::SetEqGains(preset.gains)),
                Err(reason) => {
                    self.as_mut().notice(reason.into());
                    self.refresh();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::scale_path;

    #[test]
    fn chart_path_is_scaled_to_the_view() {
        assert_eq!(
            scale_path("M 0.0 30.0 L 500.0 40.0 M 1000.0 100.0", 200.0, 50.0),
            "M 0.0 15.0 L 100.0 20.0 M 200.0 50.0"
        );
    }
}
