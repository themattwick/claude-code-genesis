//! Errors with an exit code: 1 = data or configuration, 2 = bad usage.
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

/// A data error with the file name first.
pub fn in_file(path: &std::path::Path, message: impl fmt::Display) -> Error {
    Error::Data(format!("{}: {}", path.display(), message))
}

/// Reads a file as UTF-8 (without a BOM); an error always names the file.
pub fn read_utf8(path: &std::path::Path) -> Result<String> {
    let bytes = std::fs::read(path).map_err(|e| in_file(path, format!("cannot read ({e})")))?;
    let text = String::from_utf8(bytes)
        .map_err(|e| in_file(path, format!("file is not valid UTF-8 (byte {})", e.utf8_error().valid_up_to())))?;
    Ok(match text.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_string(),
        None => text,
    })
}
