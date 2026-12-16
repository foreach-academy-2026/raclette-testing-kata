//! Tests d'intégration : on utilise un vrai fichier, dans un dossier temporaire
//! supprimé automatiquement à la fin de chaque test.

mod common;

use std::fs;

use raclette::{Appetite, CsvGuestRepository, Guest, GuestRepository, HEADER};
use tempfile::tempdir;

#[test]
fn renvoie_une_liste_vide_quand_le_fichier_n_existe_pas_encore() {
    let dir = tempdir().unwrap();
    let repository = CsvGuestRepository::new(dir.path().join("guests.csv"));

    assert_eq!(repository.find_all().unwrap(), vec![]);
}

#[test]
fn lit_les_convives_d_un_fichier_existant() {
    // Arrange
    let dir = tempdir().unwrap();
    let file = common::write_file(
        &dir,
        "guests.csv",
        "name;appetite;vegetarian\nJulien;HEARTY;false\nJb;HEARTY;true\n",
    );
    let repository = CsvGuestRepository::new(file);

    // Act
    let guests = repository.find_all().unwrap();

    // Assert
    let expected = vec![
        Guest::new("Julien", Appetite::Hearty, false).unwrap(),
        Guest::new("Jb", Appetite::Hearty, true).unwrap(),
    ];
    assert_eq!(guests, expected);
}

#[test]
fn retrouve_un_convive_apres_l_avoir_enregistre() {
    // Arrange
    let dir = tempdir().unwrap();
    let repository = CsvGuestRepository::new(dir.path().join("guests.csv"));
    let julien = Guest::new("Julien", Appetite::Hearty, false).unwrap();

    // Act
    repository.save(&julien).unwrap();

    // Assert
    assert_eq!(repository.find_all().unwrap(), vec![julien]);
}

#[test]
fn conserve_l_ordre_d_inscription_de_plusieurs_convives() {
    // Arrange
    let dir = tempdir().unwrap();
    let repository = CsvGuestRepository::new(dir.path().join("guests.csv"));
    let guests = vec![
        Guest::new("Julien", Appetite::Hearty, false).unwrap(),
        Guest::new("Jb", Appetite::Hearty, true).unwrap(),
        Guest::new("Emeline", Appetite::Light, false).unwrap(),
    ];

    // Act
    for guest in &guests {
        repository.save(guest).unwrap();
    }

    // Assert
    assert_eq!(repository.find_all().unwrap(), guests);
}

#[test]
fn ecrit_l_en_tete_csv_en_premiere_ligne_d_un_nouveau_fichier() {
    // Arrange
    let dir = tempdir().unwrap();
    let path = dir.path().join("guests.csv");
    let repository = CsvGuestRepository::new(&path);

    // Act
    repository
        .save(&Guest::new("Julien", Appetite::Hearty, false).unwrap())
        .unwrap();

    // Assert
    let content = fs::read_to_string(&path).unwrap();
    assert_eq!(content, format!("{HEADER}\nJulien;HEARTY;false\n"));
}
