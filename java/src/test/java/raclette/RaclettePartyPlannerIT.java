package raclette;

import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;

/**
 * Tests d'intégration : le planificateur est branché sur les vraies implémentations
 * (fichiers CSV), sans aucune doublure de test.
 */
class RaclettePartyPlannerIT {

    @TempDir
    Path tempDir;

    private Path guestsFile;
    private CsvCheeseCatalog catalog;

    @BeforeEach
    void setUp() throws IOException {
        guestsFile = tempDir.resolve("guests.csv");
        Path cheesesFile = tempDir.resolve("cheeses.csv");
        Files.writeString(cheesesFile, """
                cheese;price_per_kg_cents
                raclette-savoie;2490
                raclette-valais;3290
                """);
        catalog = new CsvCheeseCatalog(cheesesFile);
    }

    @Test
    @DisplayName("prépare le plan de la soirée à partir des fichiers CSV")
    void plansThePartyFromCsvFiles() throws IOException {
        // Arrange
        Files.writeString(guestsFile, """
                name;appetite;vegetarian
                Alice;HEARTY;false
                Bob;LIGHT;true
                Chloé;NORMAL;false
                David;NORMAL;true
                """);
        RaclettePartyPlanner planner = new RaclettePartyPlanner(new CsvGuestRepository(guestsFile), catalog);

        // Act
        PartyPlan plan = planner.plan("raclette-valais");

        // Assert
        assertEquals(new PartyPlan(4, new ShoppingList(900, 1000, 300, 1), 2961), plan);
    }

    @Test
    @DisplayName("inscrit des convives puis prépare le plan de la soirée")
    void registersGuestsThenPlansTheParty() {
        // Arrange : le fichier des convives n'existe pas encore
        RaclettePartyPlanner planner = new RaclettePartyPlanner(new CsvGuestRepository(guestsFile), catalog);

        // Act
        planner.registerGuest(new Guest("Alice", Appetite.HEARTY, false));
        planner.registerGuest(new Guest("Bob", Appetite.LIGHT, true));
        planner.registerGuest(new Guest("Chloé", Appetite.NORMAL, false));
        planner.registerGuest(new Guest("David", Appetite.NORMAL, true));
        PartyPlan plan = planner.plan("raclette-valais");

        // Assert
        assertEquals(new PartyPlan(4, new ShoppingList(900, 1000, 300, 1), 2961), plan);
    }

    @Test
    @DisplayName("refuse un convive déjà inscrit dans le fichier")
    void rejectsAGuestAlreadyInTheFile() throws IOException {
        // Arrange
        String content = """
                name;appetite;vegetarian
                Alice;HEARTY;false
                """;
        Files.writeString(guestsFile, content);
        RaclettePartyPlanner planner = new RaclettePartyPlanner(new CsvGuestRepository(guestsFile), catalog);

        // Act + Assert
        assertThrows(DuplicateGuestException.class,
                () -> planner.registerGuest(new Guest("ALICE", Appetite.LIGHT, true)));
        assertEquals(content, Files.readString(guestsFile));
    }
}
