use crate::RacletteError;

const VOLUME_DISCOUNT_THRESHOLD_GRAMS: i32 = 2000;

/// Fournit le prix d'un fromage.
pub trait CheesePriceProvider {
    /// Le prix au kilo, en centimes, ou `RacletteError::UnknownCheese`.
    fn price_per_kg_in_cents(&self, cheese: &str) -> Result<i32, RacletteError>;
}

/// Calcule le prix du fromage, remise volume comprise.
pub struct PriceCalculator<'a> {
    price_provider: &'a dyn CheesePriceProvider,
}

impl<'a> PriceCalculator<'a> {
    pub fn new(price_provider: &'a dyn CheesePriceProvider) -> Self {
        PriceCalculator { price_provider }
    }

    /// Le prix en centimes de `grams` grammes de `cheese`.
    pub fn cheese_cost(&self, cheese: &str, grams: i32) -> Result<i32, RacletteError> {
        if grams < 0 {
            return Err(RacletteError::NegativeQuantity(grams));
        }
        let price_per_kg = self.price_provider.price_per_kg_in_cents(cheese)?;
        let mut cost = (grams * price_per_kg + 500) / 1000;

        if grams >= VOLUME_DISCOUNT_THRESHOLD_GRAMS {
            cost -= cost / 10;
        }
        Ok(cost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_doubles::{StubPrice, UnknownCheeseStub};

    /// Doublure de test de type « stub » : elle renvoie toujours le même prix, sans lire de fichier.
    const STUB_PRICE_2490: StubPrice = StubPrice(2490);

    #[test]
    fn calcule_le_prix_d_un_kilo_de_fromage() {
        // Arrange
        let calculator = PriceCalculator::new(&STUB_PRICE_2490);

        // Act
        let cost = calculator.cheese_cost("raclette-savoie", 1000).unwrap();

        // Assert
        assert_eq!(cost, 2490);
    }

    #[test]
    fn arrondit_le_prix_au_centime_le_plus_proche() {
        // Arrange : 150 g à 24,90 €/kg = 3,735 € → 374 centimes
        let calculator = PriceCalculator::new(&STUB_PRICE_2490);

        // Act
        let cost = calculator.cheese_cost("raclette-savoie", 150).unwrap();

        // Assert
        assert_eq!(cost, 374);
    }

    #[test]
    fn n_applique_pas_de_remise_en_dessous_de_2_kg() {
        // Arrange : 1999 g à 10 €/kg = 1999 centimes, sans remise
        let price = StubPrice(1000);
        let calculator = PriceCalculator::new(&price);

        // Act
        let cost = calculator.cheese_cost("raclette-savoie", 1999).unwrap();

        // Assert
        assert_eq!(cost, 1999);
    }

    #[test]
    fn applique_10_pourcent_de_remise_a_partir_de_2_kg() {
        // Arrange : 2000 g à 10 €/kg = 2000 centimes, 2 kg pile incluent la remise
        let price = StubPrice(1000);
        let calculator = PriceCalculator::new(&price);

        // Act
        let cost = calculator.cheese_cost("raclette-savoie", 2000).unwrap();

        // Assert : 2000 − 200 = 1800
        assert_eq!(cost, 1800);
    }

    #[test]
    fn arrondit_la_remise_au_centime_inferieur() {
        // Arrange : 2100 g à 24,90 €/kg = 5229 centimes, remise de 522,9 → 522
        let calculator = PriceCalculator::new(&STUB_PRICE_2490);

        // Act
        let cost = calculator.cheese_cost("raclette-savoie", 2100).unwrap();

        // Assert : 5229 − 522 = 4707
        assert_eq!(cost, 4707);
    }

    #[test]
    fn refuse_une_quantite_negative() {
        // Arrange
        let calculator = PriceCalculator::new(&STUB_PRICE_2490);

        // Act
        let result = calculator.cheese_cost("raclette-savoie", -1);

        // Assert
        assert!(matches!(result, Err(RacletteError::NegativeQuantity(-1))));
    }

    #[test]
    fn laisse_remonter_l_erreur_quand_le_fromage_est_inconnu() {
        // Arrange
        let calculator = PriceCalculator::new(&UnknownCheeseStub);

        // Act
        let result = calculator.cheese_cost("raclette-inconnue", 500);

        // Assert
        assert!(matches!(result, Err(RacletteError::UnknownCheese(_))));
    }
}
