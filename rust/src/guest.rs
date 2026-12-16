use crate::{Appetite, RacletteError};

/// Un convive de la soirée raclette.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guest {
    name: String,
    appetite: Appetite,
    vegetarian: bool,
}

impl Guest {
    pub fn new(name: &str, appetite: Appetite, vegetarian: bool) -> Result<Guest, RacletteError> {
        if name.trim().is_empty() {
            return Err(RacletteError::InvalidGuest("un convive doit avoir un nom".to_string()));
        }
        Ok(Guest {
            name: name.to_string(),
            appetite,
            vegetarian,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn appetite(&self) -> Appetite {
        self.appetite
    }

    pub fn is_vegetarian(&self) -> bool {
        self.vegetarian
    }
}

/// Stockage des convives.
pub trait GuestRepository {
    /// Les convives, dans l'ordre où ils ont été enregistrés.
    fn find_all(&self) -> Result<Vec<Guest>, RacletteError>;

    fn save(&self, guest: &Guest) -> Result<(), RacletteError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cree_un_convive_avec_son_nom_son_appetit_et_son_regime() {
        // Arrange + Act
        let guest = Guest::new("Julien", Appetite::Hearty, true).unwrap();

        // Assert
        assert_eq!(guest.name(), "Julien");
        assert_eq!(guest.appetite(), Appetite::Hearty);
        assert!(guest.is_vegetarian());
    }

    #[test]
    fn refuse_un_nom_vide() {
        // Act
        let result = Guest::new("", Appetite::Normal, false);

        // Assert
        assert!(matches!(result, Err(RacletteError::InvalidGuest(_))));
    }

    #[test]
    fn refuse_un_nom_compose_uniquement_d_espaces() {
        // Act
        let result = Guest::new("   ", Appetite::Normal, false);

        // Assert
        assert!(matches!(result, Err(RacletteError::InvalidGuest(_))));
    }
}
