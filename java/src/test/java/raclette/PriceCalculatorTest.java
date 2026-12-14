package raclette;

import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;

class PriceCalculatorTest {

    /**
     * Doublure de test de type « stub » : elle renvoie toujours le même prix,
     * sans lire de fichier. CheesePriceProvider n'a qu'une méthode, une lambda suffit.
     */
    private final CheesePriceProvider stubPrice2490 = cheese -> 2490;

    private final PriceCalculator calculator = new PriceCalculator(stubPrice2490);

    @Test
    @DisplayName("calcule le prix d'un kilo de fromage")
    void priceOfOneKilo() {
        // Act
        int cost = calculator.cheeseCost("raclette-savoie", 1000);

        // Assert
        assertEquals(2490, cost);
    }

    @Test
    @DisplayName("arrondit le prix au centime le plus proche")
    void roundsToTheNearestCent() {
        // Act : 150 g à 24,90 €/kg = 373,5 centimes
        int cost = calculator.cheeseCost("raclette-savoie", 150);

        // Assert
        assertEquals(374, cost);
    }

    @Test
    @DisplayName("n'applique pas de remise en dessous de 2 kg")
    void noDiscountBelowTwoKilos() {
        // Act : 1999 g à 24,90 €/kg = 4977,51 centimes
        int cost = calculator.cheeseCost("raclette-savoie", 1999);

        // Assert
        assertEquals(4978, cost);
    }

    @Test
    @DisplayName("applique 10 % de remise à partir de 2 kg")
    void tenPercentDiscountFromTwoKilos() {
        // Act : 2000 g à 24,90 €/kg = 4980 centimes, moins 498 de remise
        int cost = calculator.cheeseCost("raclette-savoie", 2000);

        // Assert
        assertEquals(4482, cost);
    }

    @Test
    @DisplayName("arrondit la remise au centime inférieur")
    void discountIsRoundedDown() {
        // Act : 2100 g à 24,90 €/kg = 5229 centimes, remise de 522,9 arrondie à 522
        int cost = calculator.cheeseCost("raclette-savoie", 2100);

        // Assert
        assertEquals(4707, cost);
    }

    @Test
    @DisplayName("refuse une quantité négative")
    void rejectsANegativeQuantity() {
        assertThrows(IllegalArgumentException.class, () -> calculator.cheeseCost("raclette-savoie", -1));
    }

    @Test
    @DisplayName("laisse remonter l'erreur quand le fromage est inconnu")
    void unknownCheese() {
        // Arrange : un stub qui ne connaît aucun fromage
        CheesePriceProvider emptyCatalog = cheese -> {
            throw new UnknownCheeseException(cheese);
        };
        PriceCalculator calculatorWithoutCheese = new PriceCalculator(emptyCatalog);

        // Act + Assert
        assertThrows(UnknownCheeseException.class, () -> calculatorWithoutCheese.cheeseCost("comté", 500));
    }
}
