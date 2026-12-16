use crate::{
    CheesePriceProvider, Guest, GuestRepository, PriceCalculator, RacletteError, ShoppingList,
    ShoppingListBuilder,
};

/// Le plan de la soirée : nombre de convives, liste de courses et prix du fromage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartyPlan {
    pub guest_count: i32,
    pub shopping_list: ShoppingList,
    pub cheese_cost_in_cents: i32,
}

/// Organise la soirée : inscrit les convives et prépare le plan.
pub struct RaclettePartyPlanner<'a> {
    guest_repository: &'a dyn GuestRepository,
    shopping_list_builder: ShoppingListBuilder,
    price_calculator: PriceCalculator<'a>,
}

impl<'a> RaclettePartyPlanner<'a> {
    pub fn new(
        guest_repository: &'a dyn GuestRepository,
        price_provider: &'a dyn CheesePriceProvider,
    ) -> Self {
        RaclettePartyPlanner {
            guest_repository,
            shopping_list_builder: ShoppingListBuilder::new(),
            price_calculator: PriceCalculator::new(price_provider),
        }
    }

    /// Inscrit un convive. Deux convives ne peuvent pas avoir le même nom (sans tenir compte de la casse).
    pub fn register_guest(&self, guest: &Guest) -> Result<(), RacletteError> {
        let already_registered = self
            .guest_repository
            .find_all()?
            .iter()
            .any(|existing| existing.name().to_lowercase() == guest.name().to_lowercase());
        if already_registered {
            return Err(RacletteError::DuplicateGuest(guest.name().to_string()));
        }
        self.guest_repository.save(guest)
    }

    /// Prépare le plan de la soirée avec le fromage choisi.
    pub fn plan(&self, cheese: &str) -> Result<PartyPlan, RacletteError> {
        let guests = self.guest_repository.find_all()?;
        if guests.is_empty() {
            return Err(RacletteError::NoGuests);
        }
        let shopping_list = self.shopping_list_builder.build(&guests);
        let cheese_cost_in_cents = self
            .price_calculator
            .cheese_cost(cheese, shopping_list.cheese_grams)?;
        Ok(PartyPlan {
            guest_count: guests.len() as i32,
            shopping_list,
            cheese_cost_in_cents,
        })
    }
}

/// Tests unitaires : le planificateur est isolé de ses dépendances (fichiers CSV)
/// grâce à des doublures de test.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_doubles::{InMemoryGuestRepository, StubPrice};
    use crate::Appetite;

    const STUB_PRICE_2490: StubPrice = StubPrice(2490);

    #[test]
    fn prepare_le_plan_de_la_soiree_a_partir_des_convives_inscrits() {
        // Arrange : un « fake » en mémoire remplace le fichier CSV
        let guests = InMemoryGuestRepository::with(vec![
            Guest::new("Julien", Appetite::Hearty, false).unwrap(),
            Guest::new("Jb", Appetite::Hearty, true).unwrap(),
            Guest::new("Emeline", Appetite::Light, false).unwrap(),
            Guest::new("Opheline", Appetite::Light, true).unwrap(),
        ]);
        let planner = RaclettePartyPlanner::new(&guests, &STUB_PRICE_2490);

        // Act
        let plan = planner.plan("raclette-savoie").unwrap();

        // Assert
        let expected = PartyPlan {
            guest_count: 4,
            shopping_list: ShoppingList {
                cheese_grams: 900,
                potato_grams: 1000,
                charcuterie_grams: 300,
                pickle_jars: 1,
            },
            cheese_cost_in_cents: 2241,
        };
        assert_eq!(plan, expected);
    }

    #[test]
    fn refuse_de_preparer_une_soiree_sans_convive() {
        // Arrange : aucun convive inscrit
        let guests = InMemoryGuestRepository::default();
        let planner = RaclettePartyPlanner::new(&guests, &STUB_PRICE_2490);

        // Act
        let result = planner.plan("raclette-savoie");

        // Assert
        assert!(matches!(result, Err(RacletteError::NoGuests)));
    }

    #[test]
    fn enregistre_un_nouveau_convive() {
        // Arrange : le fake sert aussi d'espion (« spy ») pour vérifier les appels à save
        let guests = InMemoryGuestRepository::default();
        let planner = RaclettePartyPlanner::new(&guests, &STUB_PRICE_2490);
        let julien = Guest::new("Julien", Appetite::Hearty, false).unwrap();

        // Act
        planner.register_guest(&julien).unwrap();

        // Assert : on vérifie l'interaction avec la doublure
        assert_eq!(guests.saved(), vec![julien]);
    }

    #[test]
    fn refuse_un_convive_deja_inscrit_sans_tenir_compte_de_la_casse() {
        // Arrange : « Julien » est déjà inscrite
        let guests = InMemoryGuestRepository::with(vec![
            Guest::new("Julien", Appetite::Hearty, false).unwrap(),
        ]);
        let planner = RaclettePartyPlanner::new(&guests, &STUB_PRICE_2490);
        let duplicate = Guest::new("JULIEN", Appetite::Light, true).unwrap();

        // Act
        let result = planner.register_guest(&duplicate);

        // Assert : erreur, et rien n'a été enregistré
        assert!(matches!(result, Err(RacletteError::DuplicateGuest(_))));
        assert!(guests.saved().is_empty());
    }
}
