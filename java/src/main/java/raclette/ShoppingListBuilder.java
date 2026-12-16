package raclette;

import java.util.List;

/** Construit la liste de courses à partir des convives. */
public class ShoppingListBuilder {

    static final int POTATO_GRAMS_PER_GUEST = 250;
    static final int CHARCUTERIE_GRAMS_PER_MEAT_EATER = 150;
    static final int GUESTS_PER_PICKLE_JAR = 4;

    private final CheeseCalculator cheeseCalculator = new CheeseCalculator();

    public ShoppingList build(List<Guest> guests) {
        int guestCount = guests.size();
        int meatEaters = (int) guests.stream().filter(guest -> !guest.vegetarian()).count();

            return new ShoppingList(
                cheeseCalculator.cheeseFor(guests),
                guestCount * POTATO_GRAMS_PER_GUEST,
                meatEaters * CHARCUTERIE_GRAMS_PER_MEAT_EATER,
                (guestCount + GUESTS_PER_PICKLE_JAR - 1) / GUESTS_PER_PICKLE_JAR
        );
    }
}