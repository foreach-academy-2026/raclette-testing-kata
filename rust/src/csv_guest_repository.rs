use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::{Appetite, Guest, GuestRepository, RacletteError};

pub const HEADER: &str = "name;appetite;vegetarian";

/// Stocke les convives dans un fichier CSV séparé par des points-virgules :
///
/// ```text
/// name;appetite;vegetarian
/// Julien;HEARTY;false
/// ```
pub struct CsvGuestRepository {
    path: PathBuf,
}

impl CsvGuestRepository {
    pub fn new(path: impl AsRef<Path>) -> Self {
        CsvGuestRepository {
            path: path.as_ref().to_path_buf(),
        }
    }
}

impl GuestRepository for CsvGuestRepository {
    fn find_all(&self) -> Result<Vec<Guest>, RacletteError> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        fs::read_to_string(&self.path)?
            .lines()
            .skip(1)
            .filter(|line| !line.trim().is_empty())
            .map(parse)
            .collect()
    }

    fn save(&self, guest: &Guest) -> Result<(), RacletteError> {
        // Un nouveau fichier commence par la ligne d'en-tête.
        let is_new_file = !self.path.exists();
        let mut file = OpenOptions::new().create(true).append(true).open(&self.path)?;
        if is_new_file {
            writeln!(file, "{HEADER}")?;
        }
        writeln!(
            file,
            "{};{};{}",
            guest.name(),
            guest.appetite().as_str(),
            guest.is_vegetarian()
        )?;
        Ok(())
    }
}

fn parse(line: &str) -> Result<Guest, RacletteError> {
    let invalid = || RacletteError::InvalidCsvLine(line.to_string());
    let columns: Vec<&str> = line.trim().split(';').collect();
    let [name, appetite, vegetarian] = columns[..] else {
        return Err(invalid());
    };
    let appetite = Appetite::parse(appetite).ok_or_else(invalid)?;
    Guest::new(name, appetite, vegetarian == "true")
}
