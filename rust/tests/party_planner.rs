//! Tests d'intégration : le planificateur est branché sur les vraies implémentations
//! (fichiers CSV), sans aucune doublure de test.

mod common;

use raclette::{
    Appetite, CsvCheeseCatalog, CsvGuestRepository, Guest, GuestRepository, PartyPlan,
    RacletteError, RaclettePartyPlanner, ShoppingList,
};
use tempfile::tempdir;

#[test]
fn prepare_le_plan_de_la_soiree_a_partir_des_fichiers_csv() {
    // Arrange
    let dir = tempdir().unwrap();
    let guests_file = common::write_file(
        &dir,
        "guests.csv",
        "name;appetite;vegetarian\nJulien;HEARTY;false\nJb;HEARTY;true\nEmeline;LIGHT;false\nOpheline;LIGHT;true\n",
    );
    let guests = CsvGuestRepository::new(guests_file);
    let catalog = CsvCheeseCatalog::new(common::write_file(&dir, "cheeses.csv", common::CHEESES_CSV));
    let planner = RaclettePartyPlanner::new(&guests, &catalog);

    // Act
    let plan = planner.plan("raclette-valais").unwrap();

    // Assert
    let expected = PartyPlan {
        guest_count: 4,
        shopping_list: ShoppingList {
            cheese_grams: 900,
            potato_grams: 1000,
            charcuterie_grams: 300,
            pickle_jars: 1,
        },
        cheese_cost_in_cents: 2961,
    };
    assert_eq!(plan, expected);
}

#[test]
fn inscrit_des_convives_puis_prepare_le_plan_de_la_soiree() {
    // Arrange : un fichier qui n'existe pas encore, rempli par le planificateur
    let dir = tempdir().unwrap();
    let guests = CsvGuestRepository::new(dir.path().join("guests.csv"));
    let catalog = CsvCheeseCatalog::new(common::write_file(&dir, "cheeses.csv", common::CHEESES_CSV));
    let planner = RaclettePartyPlanner::new(&guests, &catalog);
    planner
        .register_guest(&Guest::new("Julien", Appetite::Hearty, false).unwrap())
        .unwrap();
    planner
        .register_guest(&Guest::new("Jb", Appetite::Hearty, true).unwrap())
        .unwrap();

    // Act
    let plan = planner.plan("raclette-valais").unwrap();

    // Assert : 300 + 300 = 600 g ; 600 g à 32,90 €/kg = 1974 centimes
    let expected = PartyPlan {
        guest_count: 2,
        shopping_list: ShoppingList {
            cheese_grams: 600,
            potato_grams: 500,
            charcuterie_grams: 150,
            pickle_jars: 1,
        },
        cheese_cost_in_cents: 1974,
    };
    assert_eq!(plan, expected);
}

#[test]
fn refuse_un_convive_deja_inscrit_dans_le_fichier() {
    // Arrange
    let dir = tempdir().unwrap();
    let guests = CsvGuestRepository::new(dir.path().join("guests.csv"));
    let catalog = CsvCheeseCatalog::new(common::write_file(&dir, "cheeses.csv", common::CHEESES_CSV));
    let planner = RaclettePartyPlanner::new(&guests, &catalog);
    planner
        .register_guest(&Guest::new("Julien", Appetite::Hearty, false).unwrap())
        .unwrap();

    // Act
    let result = planner.register_guest(&Guest::new("JULIEN", Appetite::Light, true).unwrap());

    // Assert : erreur, et le fichier ne contient toujours qu'un convive
    assert!(matches!(result, Err(RacletteError::DuplicateGuest(_))));
    assert_eq!(guests.find_all().unwrap().len(), 1);
}
