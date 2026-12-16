mod common;

use raclette::{CheesePriceProvider, CsvCheeseCatalog, RacletteError};
use tempfile::{tempdir, TempDir};

/// Crée un catalogue à partir d'un vrai fichier CSV. Le `TempDir` doit rester en vie
/// pendant tout le test : le dossier est supprimé quand il sort de la portée.
fn catalog() -> (TempDir, CsvCheeseCatalog) {
    let dir = tempdir().unwrap();
    let file = common::write_file(&dir, "cheeses.csv", common::CHEESES_CSV);
    (dir, CsvCheeseCatalog::new(file))
}

#[test]
fn lit_le_prix_d_un_fromage_du_catalogue() {
    let (_dir, catalog) = catalog();

    assert_eq!(catalog.price_per_kg_in_cents("raclette-valais").unwrap(), 3290);
}

#[test]
fn signale_un_fromage_absent_du_catalogue() {
    // Arrange
    let (_dir, catalog) = catalog();

    // Act
    let result = catalog.price_per_kg_in_cents("raclette-inconnue");

    // Assert
    assert!(matches!(result, Err(RacletteError::UnknownCheese(_))));
}

#[test]
fn echoue_quand_le_fichier_du_catalogue_n_existe_pas() {
    // Arrange : aucun fichier cheeses.csv dans le dossier
    let dir = tempdir().unwrap();
    let catalog = CsvCheeseCatalog::new(dir.path().join("absent.csv"));

    // Act
    let result = catalog.price_per_kg_in_cents("raclette-valais");

    // Assert
    assert!(matches!(result, Err(RacletteError::Io(_))));
}
