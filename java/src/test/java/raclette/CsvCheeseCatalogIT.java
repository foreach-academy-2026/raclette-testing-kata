package raclette;

import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;

class CsvCheeseCatalogIT {

    @TempDir
    Path tempDir;

    private CsvCheeseCatalog catalog;

    @BeforeEach
    void createCatalogFile() throws IOException {
        Path file = tempDir.resolve("cheeses.csv");
        Files.writeString(file, """
                cheese;price_per_kg_cents
                raclette-savoie;2490
                raclette-valais;3290
                """);
        catalog = new CsvCheeseCatalog(file);
    }

    @Test
    @DisplayName("lit le prix d'un fromage du catalogue")
    void readsThePriceOfACheese() {
        assertEquals(3290, catalog.pricePerKgInCents("raclette-valais"));
    }

    @Test
    @DisplayName("signale un fromage absent du catalogue")
    void unknownCheese() {
        assertThrows(UnknownCheeseException.class, () -> catalog.pricePerKgInCents("mimolette"));
    }

    @Test
    @DisplayName("échoue quand le fichier du catalogue n'existe pas")
    void missingFile() {
        // Arrange
        CsvCheeseCatalog missingCatalog = new CsvCheeseCatalog(tempDir.resolve("absent.csv"));

        // Act + Assert
        assertThrows(UncheckedIOException.class, () -> missingCatalog.pricePerKgInCents("raclette-savoie"));
    }
}
