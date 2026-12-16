package raclette;


import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;

import java.util.List;
import java.util.stream.IntStream;

import static org.junit.jupiter.api.Assertions.assertEquals;

class ShoppingListBuilderTest {

    private final ShoppingListBuilder builder = new ShoppingListBuilder();

    @Test
    @DisplayName("prépare les courses pour une tablée de 4 convives")
    void shoppingListForATableOfFour() {
        // Arrange
        List<Guest> guests = List.of(
                new Guest("Alice", Appetite.NORMAL, false),
                new Guest("Bob", Appetite.NORMAL, true),
                new Guest("Chloé", Appetite.LIGHT, false),
                new Guest("David", Appetite.HEARTY, false)
        );

        // Act
        ShoppingList list = builder.build(guests);

        // Assert
        assertEquals(new ShoppingList(900, 1000, 450, 1), list);
    }

    @Test
    @DisplayName("prévoit 250 g de pommes de terre par convive")
    void potatoesForEveryGuest() {
        // Arrange
        List<Guest> guests = guests(2);

        // Act
        ShoppingList list = builder.build(guests);

        // Assert
        assertEquals(500, list.potatoGrams());
    }

    @Test
    @DisplayName("ne prévoit pas de charcuterie pour les végétariens")
    void noCharcuterieForVegetarians() {
        // Arrange
        List<Guest> guests = List.of(
                new Guest("Alice", Appetite.NORMAL, true),
                new Guest("Bob", Appetite.NORMAL, false)
        );

        // Act
        ShoppingList list = builder.build(guests);

        // Assert
        assertEquals(150, list.charcuterieGrams());
    }

    @Test
    @DisplayName("prévoit un bocal de cornichons même pour un convive seul")
    void oneJarForASingleGuest() {
        // Arrange
        List<Guest> guests = guests(1);

        // Act
        ShoppingList list = builder.build(guests);

        // Assert
        assertEquals(1, list.pickleJars());
    }

    @Test
    @DisplayName("prévoit un bocal de cornichons de plus dès le 5e convive")
    void anExtraJarFromTheFifthGuest() {
    List<Guest> guests = guests(5);

        // Act
        ShoppingList list = builder.build(guests);

        // Assert
        assertEquals(2, list.pickleJars());
    }

    @Test
    @DisplayName("prévoit une liste vide quand il n'y a aucun convive")
    void emptyListWithoutGuests() {
       List<Guest> guests = List.of();

        // Act
        ShoppingList list = builder.build(guests);

        // Assert
        assertEquals(new ShoppingList(0, 0, 0, 0), list);
    }

    private static List<Guest> guests(int count) {
        return IntStream.rangeClosed(1, count)
                .mapToObj(i -> new Guest("Convive " + i, Appetite.NORMAL, false))
                .toList();
    }
}
