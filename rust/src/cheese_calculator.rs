use crate::Guest;

const CUT_GRAMS: i32 = 100;

/// Calcule la quantité de fromage à acheter.
#[derive(Debug, Default)]
pub struct CheeseCalculator;

impl CheeseCalculator {
    pub fn new() -> Self {
        CheeseCalculator
    }

    /// Somme des portions de chaque convive, arrondie à la centaine de grammes supérieure
    /// (le fromager coupe par tranches de 100 g).
    pub fn cheese_for(&self, guests: &[Guest]) -> i32 {
        let total: i32 = guests.iter().map(|guest| guest.appetite().cheese_grams()).sum();
        (total + CUT_GRAMS - 1) / CUT_GRAMS * CUT_GRAMS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Appetite;

    fn guest(name: &str, appetite: Appetite) -> Guest {
        Guest::new(name, appetite, false).unwrap()
    }

    #[test]
    fn prevoit_200_g_de_fromage_pour_un_convive_a_l_appetit_normal() {
        // Arrange
        let guests = vec![guest("Julien", Appetite::Normal)];

        // Act
        let grams = CheeseCalculator::new().cheese_for(&guests);

        // Assert
        assert_eq!(grams, 200);
    }

    #[test]
    fn ne_prevoit_pas_de_fromage_quand_il_n_y_a_aucun_convive() {
        assert_eq!(CheeseCalculator::new().cheese_for(&[]), 0);
    }

    #[test]
    fn arrondit_a_la_centaine_de_grammes_superieure() {
        // Arrange : 150 + 300 + 200 = 650 g
        let guests = vec![
            guest("Julien", Appetite::Light),
            guest("Jb", Appetite::Hearty),
            guest("Emeline", Appetite::Normal),
        ];

        // Act
        let grams = CheeseCalculator::new().cheese_for(&guests);

        // Assert : 650 g → 700 g
        assert_eq!(grams, 700);
    }

    #[test]
    fn additionne_les_portions_de_tous_les_convives() {
        // Arrange : 150 + 300 + 150 = 600 g, déjà un multiple de 100
        let guests = vec![
            guest("Julien", Appetite::Light),
            guest("Jb", Appetite::Hearty),
            guest("Emeline", Appetite::Light),
        ];

        // Act
        let grams = CheeseCalculator::new().cheese_for(&guests);

        // Assert
        assert_eq!(grams, 600);
    }

    #[test]
    fn n_arrondit_pas_un_total_deja_multiple_de_100_g() {
        // Arrange : 200 + 300 = 500 g, puis 300 + 300 = 600 g
        let half_kilo = vec![guest("Julien", Appetite::Normal), guest("Jb", Appetite::Hearty)];
        let six_hundred = vec![guest("Emeline", Appetite::Hearty), guest("Jb", Appetite::Hearty)];

        // Act
        let calculator = CheeseCalculator::new();

        // Assert
        assert_eq!(calculator.cheese_for(&half_kilo), 500);
        assert_eq!(calculator.cheese_for(&six_hundred), 600);
    }
}
