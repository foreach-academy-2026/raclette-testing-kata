package raclette;

import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import java.util.List;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.Mockito.never;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

/**
 * Tests unitaires : le planificateur est isolé de ses dépendances (fichiers CSV)
 * grâce à des doublures de test.
 */
@ExtendWith(MockitoExtension.class)
class RaclettePartyPlannerTest {

    private final CheesePriceProvider stubPrice2490 = cheese -> 2490;

    /** Doublure de type « mock » créée par Mockito : on pourra vérifier comment elle a été appelée. */
    @Mock
    private GuestRepository guestRepository;

    @Test
    @DisplayName("prépare le plan de la soirée à partir des convives inscrits")
    void plansTheParty() {
        // Arrange : un « fake » en mémoire remplace le fichier CSV
        GuestRepository guests = new InMemoryGuestRepository(
                new Guest("Alice", Appetite.HEARTY, false),
                new Guest("Bob", Appetite.LIGHT, true),
                new Guest("Chloé", Appetite.NORMAL, false),
                new Guest("David", Appetite.NORMAL, true)
        );
        RaclettePartyPlanner planner = new RaclettePartyPlanner(guests, stubPrice2490);

        // Act
        PartyPlan plan = planner.plan("raclette-savoie");

        // Assert
        assertEquals(new PartyPlan(4, new ShoppingList(900, 1000, 300, 1), 2241), plan);
    }

    @Test
    @DisplayName("refuse de préparer une soirée sans convive")
    void noPartyWithoutGuests() {
        // Arrange : un fake vide
        RaclettePartyPlanner planner = new RaclettePartyPlanner(new InMemoryGuestRepository(), stubPrice2490);

        // Act + Assert
        assertThrows(NoGuestsException.class, () -> planner.plan("raclette-savoie"));
    }

    @Test
    @DisplayName("enregistre un nouveau convive")
    void registersANewGuest() {
        // Arrange
        when(guestRepository.findAll()).thenReturn(List.of());
        RaclettePartyPlanner planner = new RaclettePartyPlanner(guestRepository, stubPrice2490);
        Guest alice = new Guest("Alice", Appetite.HEARTY, false);

        // Act
        planner.registerGuest(alice);

        // Assert : on vérifie l'interaction avec le mock
        verify(guestRepository).save(alice);
    }

    @Test
    @DisplayName("refuse un convive déjà inscrit, sans tenir compte de la casse")
    void rejectsADuplicateGuest() {
        // Arrange : « Alice » est déjà inscrite
        when(guestRepository.findAll()).thenReturn(List.of(new Guest("Alice", Appetite.HEARTY, false)));
        RaclettePartyPlanner planner = new RaclettePartyPlanner(guestRepository, stubPrice2490);
        Guest aliceLowercase = new Guest("alice", Appetite.LIGHT, true);

        // Act + Assert : « alice » est refusée…
        assertThrows(DuplicateGuestException.class, () -> planner.registerGuest(aliceLowercase));

        // … et rien n'a été enregistré
        verify(guestRepository, never()).save(any());
    }
}
