import { describe, expect, it } from 'vitest';
import { Guest } from '../../src/Guest.js';
import { ShoppingListBuilder } from '../../src/ShoppingListBuilder.js';

function guests(count: number): Guest[] {
  return Array.from({ length: count }, (_, i) => new Guest(`Convive ${i + 1}`, 'NORMAL', false));
}

describe('ShoppingListBuilder', () => {
  const builder = new ShoppingListBuilder();

  it('prépare les courses pour une tablée de 4 convives', () => {
    // Arrange
    const table = [
      new Guest('Alice', 'NORMAL', false),
      new Guest('Bob', 'NORMAL', true),
      new Guest('Chloé', 'LIGHT', false),
      new Guest('David', 'HEARTY', false),
    ];

    // Act
    const list = builder.build(table);

    // Assert
    expect(list).toEqual({ cheeseGrams: 900, potatoGrams: 1000, charcuterieGrams: 450, pickleJars: 1 });
  });

  it('prévoit 250 g de pommes de terre par convive', () => {
    // Arrange
    const table = guests(3);

    // Act
    const list = builder.build(table);

    // Assert
    expect(list.potatoGrams).toBe(750);
  });

  it('ne prévoit pas de charcuterie pour les végétariens', () => {
    // Arrange
    const table = [
      new Guest('Alice', 'NORMAL', true),
      new Guest('Bob', 'HEARTY', true),
    ];

    // Act
    const list = builder.build(table);

    // Assert
    expect(list.charcuterieGrams).toBe(0);
  });

  it('prévoit un bocal de cornichons même pour un convive seul', () => {
    // Arrange
    const table = guests(1);

    // Act
    const list = builder.build(table);

    // Assert
    expect(list.pickleJars).toBe(1);
  });

  it('prévoit un bocal de cornichons de plus dès le 5e convive', () => {
    // Arrange
    const table = guests(5);

    // Act
    const list = builder.build(table);

    // Assert
    expect(list.pickleJars).toBe(2);
  });

  it("prévoit une liste vide quand il n'y a aucun convive", () => {
    // Arrange + Act
    const list = builder.build([]);

    // Assert
    expect(list).toEqual({ cheeseGrams: 0, potatoGrams: 0, charcuterieGrams: 0, pickleJars: 0 });
  });
});
