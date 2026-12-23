//! Ligne choisie dans la liste des préréglages, distincte de la courbe du
//! casque : une relecture sans rapport n'annule pas le choix fait avant
//! « Appliquer » ou « Supprimer ».

/// Ce que la liste montrait à la dernière mise à jour.
#[derive(Clone, Debug, Default)]
pub struct PresetChoice {
    session: u64,
    names: Vec<String>,
    /// Préréglage de la courbe du casque, par son nom : sa position change
    /// avec la liste.
    current: Option<String>,
}

/// Mise à jour à faire dans la liste affichée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PresetUpdate {
    /// Noms à remplacer ; la liste perd alors sa sélection.
    pub names_changed: bool,
    /// Ligne à sélectionner (-1 : aucune) ; `None` : garder le choix.
    pub select: Option<i32>,
}

impl PresetChoice {
    /// `chosen` : ligne sélectionnée dans la liste affichée jusqu'ici ;
    /// `current` : ligne de la courbe du casque dans `names`, ou -1.
    pub fn update(
        &mut self,
        session: u64,
        names: &[String],
        current: i32,
        chosen: Option<usize>,
    ) -> PresetUpdate {
        let names_changed = self.names != names;
        let current_name = usize::try_from(current)
            .ok()
            .and_then(|i| names.get(i).cloned());
        let select = if self.session != session || self.current != current_name {
            Some(current)
        } else if names_changed {
            let kept = chosen
                .and_then(|i| self.names.get(i))
                .and_then(|name| names.iter().position(|n| n == name))
                .and_then(|i| i32::try_from(i).ok());
            Some(kept.unwrap_or(current))
        } else {
            None
        };
        *self = Self {
            session,
            names: names.to_vec(),
            current: current_name,
        };
        PresetUpdate {
            names_changed,
            select,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|n| n.to_string()).collect()
    }

    fn select(
        choice: &mut PresetChoice,
        list: &[&str],
        current: i32,
        chosen: usize,
    ) -> Option<i32> {
        choice.update(1, &names(list), current, Some(chosen)).select
    }

    #[test]
    fn an_unrelated_event_keeps_the_choice() {
        let mut choice = PresetChoice::default();
        let first = choice.update(1, &names(&["Plat", "Perso"]), 0, None);
        assert_eq!(
            first,
            PresetUpdate {
                names_changed: true,
                select: Some(0)
            }
        );
        let same = choice.update(1, &names(&["Plat", "Perso"]), 0, Some(1));
        assert_eq!(
            same,
            PresetUpdate {
                names_changed: false,
                select: None
            }
        );
        // Courbe sans nom : le choix reste aussi.
        assert_eq!(select(&mut choice, &["Plat", "Perso"], -1, 0), Some(-1));
        assert_eq!(select(&mut choice, &["Plat", "Perso"], -1, 1), None);
    }

    #[test]
    fn a_new_curve_or_connection_is_shown() {
        let list = ["Plat", "Perso", "Autre"];
        let mut choice = PresetChoice::default();
        select(&mut choice, &list, 0, 0);
        assert_eq!(select(&mut choice, &list, 2, 1), Some(2));
        assert_eq!(select(&mut choice, &list, 2, 1), None);
        // Même courbe après une reconnexion : l'ancien choix est oublié.
        let update = choice.update(2, &names(&list), 2, Some(1));
        assert_eq!(update.select, Some(2));
    }

    #[test]
    fn a_changed_list_keeps_the_chosen_name_if_it_remains() {
        let mut choice = PresetChoice::default();
        select(&mut choice, &["Plat", "Perso", "Autre"], 0, 0);
        // « Perso » supprimé, « Autre » choisi : même nom, nouvelle ligne.
        assert_eq!(select(&mut choice, &["Plat", "Autre"], 0, 2), Some(1));
        // Le préréglage choisi vient d'être supprimé : courbe du casque.
        assert_eq!(select(&mut choice, &["Plat"], 0, 1), Some(0));
        // Courbe du casque enregistrée sous un nom : montrée.
        assert_eq!(select(&mut choice, &["Plat"], -1, 0), Some(-1));
        assert_eq!(select(&mut choice, &["Plat", "Perso"], 1, 0), Some(1));
    }
}
