<?php

declare(strict_types=1);

namespace Raclette\Tests\Unit;

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\Attributes\TestDox;
use PHPUnit\Framework\TestCase;
use Raclette\Appetite;
use Raclette\Guest;
use Raclette\ShoppingList;
use Raclette\ShoppingListBuilder;

final class ShoppingListBuilderTest extends TestCase
{
    private ShoppingListBuilder $builder;

    protected function setUp(): void
    {
        $this->builder = new ShoppingListBuilder();
    }

    #[Test]
    #[TestDox("prépare les courses pour une tablée de 4 convives")]
    public function shoppingListForATableOfFour(): void
    {
        // Arrange
        $guests = [
            new Guest('Alice', Appetite::NORMAL, false),
            new Guest('Bob', Appetite::NORMAL, true),
            new Guest('Chloé', Appetite::LIGHT, false),
            new Guest('David', Appetite::HEARTY, false),
        ];

        // Act
        $list = $this->builder->build($guests);

        // Assert
        self::assertEquals(new ShoppingList(900, 1000, 450, 1), $list);
    }

    #[Test]
    #[TestDox("prévoit 250 g de pommes de terre par convive")]
    public function potatoesForEveryGuest(): void
    {
        $guests = self::guests(3);

        $list = $this->builder->build($guests);

        self::assertSame(750, $list->potatoGrams);
    }

    #[Test]
    #[TestDox("ne prévoit pas de charcuterie pour les végétariens")]
    public function noCharcuterieForVegetarians(): void
    {
        $guests = [
            new Guest('Alice', Appetite::NORMAL, true),
            new Guest('Bob', Appetite::NORMAL, false),
            new Guest('Chloé', Appetite::NORMAL, false),
        ];

        $list = $this->builder->build($guests);

        self::assertSame(300, $list->charcuterieGrams);
    }

    #[Test]
    #[TestDox("prévoit un bocal de cornichons même pour un convive seul")]
    public function oneJarForASingleGuest(): void
    {
        $guests = self::guests(1);

        $list = $this->builder->build($guests);

        self::assertSame(1, $list->pickleJars);
    }

    #[Test]
    #[TestDox("prévoit un bocal de cornichons de plus dès le 5e convive")]
    public function anExtraJarFromTheFifthGuest(): void
    {
        $guests = self::guests(5);

        $list = $this->builder->build($guests);

        self::assertSame(2, $list->pickleJars);
    }

    #[Test]
    #[TestDox("prévoit une liste vide quand il n'y a aucun convive")]
    public function emptyListWithoutGuests(): void
    {
        $list = $this->builder->build([]);

        self::assertEquals(new ShoppingList(0, 0, 0, 0), $list);
    }

    /** @return list<Guest> */
    private static function guests(int $count): array
    {
        return array_map(fn (int $i) => new Guest("Convive $i", Appetite::NORMAL, false), range(1, $count));
    }
}
