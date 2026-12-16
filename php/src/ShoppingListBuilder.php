<?php

declare(strict_types=1);

namespace Raclette;

/** Construit la liste de courses à partir des convives. */
final class ShoppingListBuilder
{
    private const POTATO_GRAMS_PER_GUEST = 250;
    private const CHARCUTERIE_GRAMS_PER_MEAT_EATER = 150;
    private const GUESTS_PER_PICKLE_JAR = 4;

    private CheeseCalculator $cheeseCalculator;

    public function __construct()
    {
        $this->cheeseCalculator = new CheeseCalculator();
    }

    /** @param list<Guest> $guests */
    public function build(array $guests): ShoppingList
    {
        $guestCount = count($guests);
        $meatEaters = count(array_filter($guests, fn (Guest $guest) => !$guest->vegetarian));

        return new ShoppingList(
            $this->cheeseCalculator->cheeseFor($guests),
            $guestCount * self::POTATO_GRAMS_PER_GUEST,
            $meatEaters * self::CHARCUTERIE_GRAMS_PER_MEAT_EATER,
            intdiv($guestCount + self::GUESTS_PER_PICKLE_JAR - 1, self::GUESTS_PER_PICKLE_JAR),
        );
    }
}
