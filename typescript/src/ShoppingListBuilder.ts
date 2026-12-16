import { CheeseCalculator } from './CheeseCalculator.js';
import type { Guest } from './Guest.js';
import type { ShoppingList } from './ShoppingList.js';

const POTATO_GRAMS_PER_GUEST = 250;
const CHARCUTERIE_GRAMS_PER_MEAT_EATER = 150;
const GUESTS_PER_PICKLE_JAR = 4;

/** Construit la liste de courses à partir des convives. */
export class ShoppingListBuilder {
  private readonly cheeseCalculator = new CheeseCalculator();

  build(guests: Guest[]): ShoppingList {
    const meatEaters = guests.filter((guest) => !guest.vegetarian).length;

    return {
      cheeseGrams: this.cheeseCalculator.cheeseFor(guests),
      potatoGrams: guests.length * POTATO_GRAMS_PER_GUEST,
      charcuterieGrams: meatEaters * CHARCUTERIE_GRAMS_PER_MEAT_EATER,
      pickleJars: Math.ceil(guests.length / GUESTS_PER_PICKLE_JAR),
    };
  }
}
