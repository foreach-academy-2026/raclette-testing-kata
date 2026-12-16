<?php

declare(strict_types=1);

namespace Raclette\Tests\Unit;

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\Attributes\TestDox;
use PHPUnit\Framework\TestCase;
use Raclette\Appetite;
use Raclette\Guest;

final class GuestTest extends TestCase
{
    #[Test]
    #[TestDox("crée un convive avec son nom, son appétit et son régime")]
    public function createsAGuest(): void
    {
        // Arrange + Act
        $guest = new Guest('Alice', Appetite::HEARTY, true);

        // Assert
        self::assertSame('Alice', $guest->name);
        self::assertSame(Appetite::HEARTY, $guest->appetite);
        self::assertTrue($guest->vegetarian);
    }

    #[Test]
    #[TestDox("refuse un nom vide")]
    public function rejectsAnEmptyName(): void
    {
        $this->expectException(\InvalidArgumentException::class);

        new Guest('', Appetite::NORMAL, false);
    }

    #[Test]
    #[TestDox("refuse un nom composé uniquement d'espaces")]
    public function rejectsABlankName(): void
    {
        $this->expectException(\InvalidArgumentException::class);

        new Guest('   ', Appetite::NORMAL, false);
    }
}
