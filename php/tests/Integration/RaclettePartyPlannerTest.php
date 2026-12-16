<?php

declare(strict_types=1);

namespace Raclette\Tests\Integration;

use PHPUnit\Framework\Attributes\Test;
use PHPUnit\Framework\Attributes\TestDox;
use PHPUnit\Framework\TestCase;
use Raclette\Appetite;
use Raclette\CsvCheeseCatalog;
use Raclette\CsvGuestRepository;
use Raclette\DuplicateGuestException;
use Raclette\Guest;
use Raclette\PartyPlan;
use Raclette\RaclettePartyPlanner;
use Raclette\ShoppingList;

/**
 * Tests d'intégration : le planificateur est branché sur les vraies implémentations
 * (fichiers CSV), sans aucune doublure de test.
 */
final class RaclettePartyPlannerTest extends TestCase
{
    use TemporaryDirectory {
        setUp as createTemporaryDirectory;
    }

    private string $guestsFile;
    private CsvCheeseCatalog $catalog;

    protected function setUp(): void
    {
        $this->createTemporaryDirectory();
        $this->guestsFile = $this->tempDir . '/guests.csv';
        $cheesesFile = $this->tempDir . '/cheeses.csv';
        file_put_contents($cheesesFile, "cheese;price_per_kg_cents\nraclette-savoie;2490\nraclette-valais;3290\n");
        $this->catalog = new CsvCheeseCatalog($cheesesFile);
    }

    #[Test]
    #[TestDox("prépare le plan de la soirée à partir des fichiers CSV")]
    public function plansThePartyFromCsvFiles(): void
    {
        // Arrange
        file_put_contents(
            $this->guestsFile,
            "name;appetite;vegetarian\nAlice;HEARTY;false\nBob;LIGHT;true\nChloé;NORMAL;false\nDavid;NORMAL;true\n",
        );
        $planner = new RaclettePartyPlanner(new CsvGuestRepository($this->guestsFile), $this->catalog);

        // Act
        $plan = $planner->plan('raclette-valais');

        // Assert
        self::assertEquals(new PartyPlan(4, new ShoppingList(900, 1000, 300, 1), 2961), $plan);
    }

    #[Test]
    #[TestDox("inscrit des convives puis prépare le plan de la soirée")]
    public function registersGuestsThenPlansTheParty(): void
    {
        // Arrange : aucun fichier de convives au départ
        $planner = new RaclettePartyPlanner(new CsvGuestRepository($this->guestsFile), $this->catalog);

        // Act
        $planner->registerGuest(new Guest('Alice', Appetite::HEARTY, false));
        $planner->registerGuest(new Guest('Bob', Appetite::LIGHT, true));
        $plan = $planner->plan('raclette-valais');

        // Assert : 300 + 150 = 450 g → 500 g ; 500 g × 32,90 €/kg = 1645 centimes
        self::assertEquals(new PartyPlan(2, new ShoppingList(500, 500, 150, 1), 1645), $plan);
    }

    #[Test]
    #[TestDox("refuse un convive déjà inscrit dans le fichier")]
    public function rejectsAGuestAlreadyInTheFile(): void
    {
        // Arrange : Alice est déjà dans le fichier
        file_put_contents($this->guestsFile, "name;appetite;vegetarian\nAlice;HEARTY;false\n");
        $planner = new RaclettePartyPlanner(new CsvGuestRepository($this->guestsFile), $this->catalog);

        try {
            // Act : même nom, casse différente
            $planner->registerGuest(new Guest('ALICE', Appetite::LIGHT, true));
            self::fail('Une DuplicateGuestException était attendue');
        } catch (DuplicateGuestException) {
            // Assert : le fichier n'a pas été modifié
            self::assertSame("name;appetite;vegetarian\nAlice;HEARTY;false\n", file_get_contents($this->guestsFile));
        }
    }
}
