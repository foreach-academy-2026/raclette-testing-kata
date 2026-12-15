import type { CheesePriceProvider } from './CheesePriceProvider.js';

const VOLUME_DISCOUNT_THRESHOLD_GRAMS = 2000;

/** Calcule le prix du fromage, remise volume comprise. */
export class PriceCalculator {
  constructor(private readonly priceProvider: CheesePriceProvider) {}

  /** @returns le prix en centimes de `grams` grammes de `cheese`. */
  cheeseCost(cheese: string, grams: number): number {
    if (grams < 0) {
      throw new RangeError('La quantité de fromage ne peut pas être négative');
    }
    const pricePerKg = this.priceProvider.pricePerKgInCents(cheese);
    let cost = Math.round((grams * pricePerKg) / 1000);

    if (grams >= VOLUME_DISCOUNT_THRESHOLD_GRAMS) {
      cost -= Math.floor(cost / 10);
    }
    return cost;
  }
}
