import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { CsvCheeseCatalog } from '../../src/CsvCheeseCatalog.js';
import { CsvGuestRepository } from '../../src/CsvGuestRepository.js';
import { DuplicateGuestError } from '../../src/errors.js';
import { Guest } from '../../src/Guest.js';
import { RaclettePartyPlanner } from '../../src/RaclettePartyPlanner.js';

/**
 * Tests d'intégration : le planificateur est branché sur les vraies implémentations
 * (fichiers CSV), sans aucune doublure de test.
 */
describe('RaclettePartyPlanner (intégration)', () => {
  let tempDir: string;
  let guestsFile: string;
  let catalog: CsvCheeseCatalog;

  beforeEach(() => {
    tempDir = mkdtempSync(join(tmpdir(), 'raclette-'));
    guestsFile = join(tempDir, 'guests.csv');
    const cheesesFile = join(tempDir, 'cheeses.csv');
    writeFileSync(cheesesFile, 'cheese;price_per_kg_cents\nraclette-savoie;2490\nraclette-valais;3290\n');
    catalog = new CsvCheeseCatalog(cheesesFile);
  });

  afterEach(() => {
    rmSync(tempDir, { recursive: true, force: true });
  });

  it('prépare le plan de la soirée à partir des fichiers CSV', () => {
    // Arrange
    writeFileSync(
      guestsFile,
      'name;appetite;vegetarian\nAlice;HEARTY;false\nBob;LIGHT;true\nChloé;NORMAL;false\nDavid;NORMAL;true\n',
    );
    const planner = new RaclettePartyPlanner(new CsvGuestRepository(guestsFile), catalog);

    // Act
    const plan = planner.plan('raclette-valais');

    // Assert
    expect(plan).toEqual({
      guestCount: 4,
      shoppingList: { cheeseGrams: 900, potatoGrams: 1000, charcuterieGrams: 300, pickleJars: 1 },
      cheeseCostInCents: 2961,
    });
  });

  it('inscrit des convives puis prépare le plan de la soirée', () => {
    // Arrange
    const planner = new RaclettePartyPlanner(new CsvGuestRepository(guestsFile), catalog);

    // Act
    planner.registerGuest(new Guest('Alice', 'HEARTY', false));
    planner.registerGuest(new Guest('Bob', 'LIGHT', true));
    const plan = planner.plan('raclette-savoie');

    // Assert
    expect(plan).toEqual({
      guestCount: 2,
      shoppingList: { cheeseGrams: 500, potatoGrams: 500, charcuterieGrams: 150, pickleJars: 1 },
      cheeseCostInCents: 1245,
    });
  });

  it('refuse un convive déjà inscrit dans le fichier', () => {
    // Arrange
    writeFileSync(guestsFile, 'name;appetite;vegetarian\nAlice;HEARTY;false\n');
    const repository = new CsvGuestRepository(guestsFile);
    const planner = new RaclettePartyPlanner(repository, catalog);

    // Act + Assert
    expect(() => planner.registerGuest(new Guest('ALICE', 'LIGHT', true))).toThrow(DuplicateGuestError);
    expect(repository.findAll()).toHaveLength(1);
  });
});
