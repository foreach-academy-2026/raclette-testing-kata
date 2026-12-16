<?php

declare(strict_types=1);

namespace Raclette;

/** Calcule le prix du fromage, remise volume comprise. */
final class PriceCalculator
{
    private const VOLUME_DISCOUNT_THRESHOLD_GRAMS = 2000;

    public function __construct(private readonly CheesePriceProvider $priceProvider)
    {
    }

    /** @return int le prix en centimes de $grams grammes de $cheese */
    public function cheeseCost(string $cheese, int $grams): int
    {
        if ($grams < 0) {
            throw new \InvalidArgumentException('La quantité de fromage ne peut pas être négative');
        }
        $pricePerKg = $this->priceProvider->pricePerKgInCents($cheese);
        $cost = intdiv($grams * $pricePerKg + 500, 1000);

        if ($grams >= self::VOLUME_DISCOUNT_THRESHOLD_GRAMS) {
            $cost -= intdiv($cost, 10);
        }

        return $cost;
    }
}
