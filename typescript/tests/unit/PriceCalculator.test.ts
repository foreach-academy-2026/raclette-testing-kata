import { describe, expect, it } from 'vitest';
import type { CheesePriceProvider } from '../../src/CheesePriceProvider.js';
import { UnknownCheeseError } from '../../src/errors.js';
import { PriceCalculator } from '../../src/PriceCalculator.js';

/**
 * Doublure de test de type « stub » : elle renvoie toujours le même prix,
 * sans lire de fichier.
 */
const stubPrice2490: CheesePriceProvider = { pricePerKgInCents: () => 2490 };

describe('PriceCalculator', () => {
  const calculator = new PriceCalculator(stubPrice2490);

  it("calcule le prix d'un kilo de fromage", () => {
    // Act
    const cost = calculator.cheeseCost('raclette-savoie', 1000);

    // Assert
    expect(cost).toBe(2490);
  });

  it('arrondit le prix au centime le plus proche', () => {
    // Act : 150 g * 2490 / 1000 = 373,5 -> 374 centimes
    const cost = calculator.cheeseCost('raclette-savoie', 150);

    // Assert
    expect(cost).toBe(374);
  });

  it("n'applique pas de remise en dessous de 2 kg", () => {
    // Act : 1999 g * 2490 / 1000 = 4977,51 -> 4978 centimes (pas de remise)
    const cost = calculator.cheeseCost('raclette-savoie', 1999);

    // Assert
    expect(cost).toBe(4978);
  });

  it('applique 10 % de remise à partir de 2 kg', () => {
    // Act : 2000 g * 2490 / 1000 = 4980, remise 10 % = 498 -> 4482 centimes
    const cost = calculator.cheeseCost('raclette-savoie', 2000);

    // Assert
    expect(cost).toBe(4482);
  });

  it('arrondit la remise au centime inférieur', () => {
    // Act : 2100 g * 2490 / 1000 = 5229, remise 522,9 -> 522 -> 4707 centimes
    const cost = calculator.cheeseCost('raclette-savoie', 2100);

    // Assert
    expect(cost).toBe(4707);
  });

  it('refuse une quantité négative', () => {
    // Act + Assert
    expect(() => calculator.cheeseCost('raclette-savoie', -1)).toThrow(Error);
  });

  it("laisse remonter l'erreur quand le fromage est inconnu", () => {
    // Arrange : un stub qui simule un fromage absent du catalogue
    const unknownProvider: CheesePriceProvider = {
      pricePerKgInCents: (cheese) => {
        throw new UnknownCheeseError(cheese);
      },
    };
    const calc = new PriceCalculator(unknownProvider);

    // Act + Assert
    expect(() => calc.cheeseCost('fromage-imaginaire', 500)).toThrow(UnknownCheeseError);
  });
});
