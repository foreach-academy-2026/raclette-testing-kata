import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { CsvCheeseCatalog } from '../../src/CsvCheeseCatalog.js';
import { UnknownCheeseError } from '../../src/errors.js';

describe('CsvCheeseCatalog', () => {
  let tempDir: string;
  let catalog: CsvCheeseCatalog;

  beforeEach(() => {
    tempDir = mkdtempSync(join(tmpdir(), 'raclette-'));
    const file = join(tempDir, 'cheeses.csv');
    writeFileSync(file, 'cheese;price_per_kg_cents\nraclette-savoie;2490\nraclette-valais;3290\n');
    catalog = new CsvCheeseCatalog(file);
  });

  afterEach(() => {
    rmSync(tempDir, { recursive: true, force: true });
  });

  it("lit le prix d'un fromage du catalogue", () => {
    expect(catalog.pricePerKgInCents('raclette-valais')).toBe(3290);
  });

  it('signale un fromage absent du catalogue', () => {
    expect(() => catalog.pricePerKgInCents('comté')).toThrow(UnknownCheeseError);
  });

  it("échoue quand le fichier du catalogue n'existe pas", () => {
    const missingCatalog = new CsvCheeseCatalog(join(tempDir, 'absent.csv'));

    expect(() => missingCatalog.pricePerKgInCents('raclette-savoie')).toThrow();
  });
});
