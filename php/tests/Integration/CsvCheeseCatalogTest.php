<?php

declare(strict_types=1);

namespace Raclette\Tests\Integration;

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\Attributes\TestDox;
use PHPUnit\Framework\TestCase;
use Raclette\CsvCheeseCatalog;
use Raclette\UnknownCheeseException;

final class CsvCheeseCatalogTest extends TestCase
{
    use TemporaryDirectory {
        setUp as createTemporaryDirectory;
    }

    private CsvCheeseCatalog $catalog;

    protected function setUp(): void
    {
        $this->createTemporaryDirectory();
        $file = $this->tempDir . '/cheeses.csv';
        file_put_contents($file, "cheese;price_per_kg_cents\nraclette-savoie;2490\nraclette-valais;3290\n");
        $this->catalog = new CsvCheeseCatalog($file);
    }

    #[Test]
    #[TestDox("lit le prix d'un fromage du catalogue")]
    public function readsThePriceOfACheese(): void
    {
        self::assertSame(3290, $this->catalog->pricePerKgInCents('raclette-valais'));
    }

    #[Test]
    #[TestDox("signale un fromage absent du catalogue")]
    public function unknownCheese(): void
    {
        // Assert
        $this->expectException(UnknownCheeseException::class);

        // Act
        $this->catalog->pricePerKgInCents('camembert');
    }

    #[Test]
    #[TestDox("échoue quand le fichier du catalogue n'existe pas")]
    public function missingFile(): void
    {
        // Arrange : un chemin vers un fichier qui n'existe pas
        $catalog = new CsvCheeseCatalog($this->tempDir . '/absent.csv');

        // Assert
        $this->expectException(\RuntimeException::class);

        // Act
        $catalog->pricePerKgInCents('raclette-savoie');
    }
}
