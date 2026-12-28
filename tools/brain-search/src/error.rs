//! Błędy z kodem wyjścia: 1 = dane lub konfiguracja, 2 = złe użycie.
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Error {
    Data(String),
    Usage(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn exit_code(&self) -> u8 {
        match self {
            Error::Data(_) => 1,
            Error::Usage(_) => 2,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Data(m) | Error::Usage(m) => f.write_str(m),
        }
    }
}

/// Błąd danych z nazwą pliku na początku.
pub fn in_file(path: &std::path::Path, message: impl fmt::Display) -> Error {
    Error::Data(format!("{}: {}", path.display(), message))
}

/// Czyta plik jako UTF-8 (bez znacznika BOM); błąd zawsze podaje nazwę pliku.
pub fn read_utf8(path: &std::path::Path) -> Result<String> {
    let bytes = std::fs::read(path).map_err(|e| in_file(path, format!("nie można odczytać ({e})")))?;
    let text = String::from_utf8(bytes)
        .map_err(|e| in_file(path, format!("plik nie jest w UTF-8 (bajt {})", e.utf8_error().valid_up_to())))?;
    Ok(match text.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_string(),
        None => text,
    })
}
