import { describe, expect, it } from 'vitest';
import { Guest } from '../../src/Guest.js';

describe('Guest', () => {
  it('crée un convive avec son nom, son appétit et son régime', () => {
    // Arrange + Act
    const guest = new Guest('Alice', 'HEARTY', true);

    // Assert
    expect(guest.name).toBe('Alice');
    expect(guest.appetite).toBe('HEARTY');
    expect(guest.vegetarian).toBe(true);
  });

  it('refuse un nom vide', () => {
    // Arrange + Act + Assert
    expect(() => new Guest('', 'HEARTY', false)).toThrow(Error);
  });

  it("refuse un nom composé uniquement d'espaces", () => {
    // Arrange + Act + Assert
    expect(() => new Guest('   ', 'HEARTY', false)).toThrow(Error);
  });
});
