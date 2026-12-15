import { describe, expect, it, vi } from 'vitest';
import type { CheesePriceProvider } from '../../src/CheesePriceProvider.js';
import { DuplicateGuestError, NoGuestsError } from '../../src/errors.js';
import { Guest } from '../../src/Guest.js';
import type { GuestRepository } from '../../src/GuestRepository.js';
import { RaclettePartyPlanner } from '../../src/RaclettePartyPlanner.js';
import { InMemoryGuestRepository } from './InMemoryGuestRepository.js';

/**
 * Tests unitaires : le planificateur est isolé de ses dépendances (fichiers CSV)
 * grâce à des doublures de test.
 */
const stubPrice2490: CheesePriceProvider = { pricePerKgInCents: () => 2490 };

/** Doublure de type « mock » créée avec vi.fn() : on pourra vérifier comment elle a été appelée. */
function mockGuestRepository(existingGuests: Guest[] = []) {
  return {
    findAll: vi.fn<GuestRepository['findAll']>().mockReturnValue(existingGuests),
    save: vi.fn<GuestRepository['save']>(),
  };
}

describe('RaclettePartyPlanner', () => {
  it('prépare le plan de la soirée à partir des convives inscrits', () => {
    // Arrange : un « fake » en mémoire remplace le fichier CSV
    const guests = new InMemoryGuestRepository(
      new Guest('Alice', 'HEARTY', false),
      new Guest('Bob', 'LIGHT', true),
      new Guest('Chloé', 'NORMAL', false),
      new Guest('David', 'NORMAL', true),
    );
    const planner = new RaclettePartyPlanner(guests, stubPrice2490);

    // Act
    const plan = planner.plan('raclette-savoie');

    // Assert
    expect(plan).toEqual({
      guestCount: 4,
      shoppingList: { cheeseGrams: 900, potatoGrams: 1000, charcuterieGrams: 300, pickleJars: 1 },
      cheeseCostInCents: 2241,
    });
  });

  it('refuse de préparer une soirée sans convive', () => {
    // Arrange
    const guests = new InMemoryGuestRepository();
    const planner = new RaclettePartyPlanner(guests, stubPrice2490);

    // Act & Assert
    expect(() => planner.plan('raclette-savoie')).toThrow(NoGuestsError);
  });

  it('enregistre un nouveau convive', () => {
    // Arrange
    const guestRepository = mockGuestRepository();
    const planner = new RaclettePartyPlanner(guestRepository, stubPrice2490);
    const alice = new Guest('Alice', 'HEARTY', false);

    // Act
    planner.registerGuest(alice);

    // Assert : on vérifie l'interaction avec le mock
    expect(guestRepository.save).toHaveBeenCalledWith(alice);
  });

  it('refuse un convive déjà inscrit, sans tenir compte de la casse', () => {
    // Arrange
    const guestRepository = mockGuestRepository([new Guest('Alice', 'HEARTY', false)]);
    const planner = new RaclettePartyPlanner(guestRepository, stubPrice2490);

    // Act & Assert
    expect(() => planner.registerGuest(new Guest('alice', 'LIGHT', true))).toThrow(DuplicateGuestError);
    expect(guestRepository.save).not.toHaveBeenCalled();
  });
});
