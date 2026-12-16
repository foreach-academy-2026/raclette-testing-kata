package raclette;

import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

import static org.junit.jupiter.api.Assertions.assertEquals;

/**
 * Tests d'intégration : on utilise un vrai fichier, dans un dossier temporaire
 * créé (puis supprimé) par JUnit pour chaque test.
 */
class CsvGuestRepositoryIT {

    @TempDir
    Path tempDir;

    @Test
    @DisplayName("renvoie une liste vide quand le fichier n'existe pas encore")
    void emptyWhenTheFileDoesNotExist() {
        CsvGuestRepository repository = new CsvGuestRepository(tempDir.resolve("guests.csv"));

        assertEquals(List.of(), repository.findAll());
    }

    @Test
    @DisplayName("lit les convives d'un fichier existant")
    void readsAnExistingFile() throws IOException {
        // Arrange
        Path file = tempDir.resolve("guests.csv");
        Files.writeString(file, """
                name;appetite;vegetarian
                Alice;HEARTY;false
                Bob;LIGHT;true
                """);
        CsvGuestRepository repository = new CsvGuestRepository(file);

        // Act
        List<Guest> guests = repository.findAll();

        // Assert
        assertEquals(List.of(
                new Guest("Alice", Appetite.HEARTY, false),
                new Guest("Bob", Appetite.LIGHT, true)
        ), guests);
    }

    @Test
    @DisplayName("retrouve un convive après l'avoir enregistré")
    void findsASavedGuest() {
        // Arrange
        CsvGuestRepository repository = new CsvGuestRepository(tempDir.resolve("guests.csv"));
        Guest alice = new Guest("Alice", Appetite.HEARTY, false);

        // Act
        repository.save(alice);

        // Assert
        assertEquals(List.of(alice), repository.findAll());
    }

    @Test
    @DisplayName("conserve l'ordre d'inscription de plusieurs convives")
    void keepsTheRegistrationOrder() {
        // Arrange
        CsvGuestRepository repository = new CsvGuestRepository(tempDir.resolve("guests.csv"));
        Guest alice = new Guest("Alice", Appetite.HEARTY, false);
        Guest bob = new Guest("Bob", Appetite.LIGHT, true);
        Guest chloe = new Guest("Chloé", Appetite.NORMAL, false);

        // Act
        repository.save(alice);
        repository.save(bob);
        repository.save(chloe);

        // Assert
        assertEquals(List.of(alice, bob, chloe), repository.findAll());
    }

    @Test
    @DisplayName("écrit l'en-tête CSV en première ligne d'un nouveau fichier")
    void writesTheHeaderInANewFile() throws IOException {
        // Arrange
        Path file = tempDir.resolve("guests.csv");
        CsvGuestRepository repository = new CsvGuestRepository(file);

        // Act
        repository.save(new Guest("Alice", Appetite.HEARTY, false));

        // Assert
        List<String> lines = Files.readAllLines(file);
        assertEquals(List.of("name;appetite;vegetarian", "Alice;HEARTY;false"), lines);
    }
}
