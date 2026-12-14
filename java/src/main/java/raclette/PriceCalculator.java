package raclette;

/** Calcule le prix du fromage, remise volume comprise. */
public class PriceCalculator {

    static final int VOLUME_DISCOUNT_THRESHOLD_GRAMS = 2000;

    private final CheesePriceProvider priceProvider;

    public PriceCalculator(CheesePriceProvider priceProvider) {
        this.priceProvider = priceProvider;
    }

    /** @return le prix en centimes de {@code grams} grammes de {@code cheese}. */
    public int cheeseCost(String cheese, int grams) {
        if (grams < 0) {
            throw new IllegalArgumentException("La quantité de fromage ne peut pas être négative");
        }
        int pricePerKg = priceProvider.pricePerKgInCents(cheese);
        int cost = (grams * pricePerKg + 500) / 1000;

        if (grams >= VOLUME_DISCOUNT_THRESHOLD_GRAMS) {
            cost -= cost / 10;
        }
        return cost;
    }
}
