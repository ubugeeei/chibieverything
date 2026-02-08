use std::fmt;

#[derive(Debug)]
pub enum ChibiError {
    Parse(String),
    Runtime(String),
    Compile(String),
    Io(String),
}

impl fmt::Display for ChibiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChibiError::Parse(msg) => write!(f, "Parse error: {msg}"),
            ChibiError::Runtime(msg) => write!(f, "Runtime error: {msg}"),
            ChibiError::Compile(msg) => write!(f, "Compile error: {msg}"),
            ChibiError::Io(msg) => write!(f, "IO error: {msg}"),
        }
    }
}

impl std::error::Error for ChibiError {}

impl From<std::io::Error> for ChibiError {
    fn from(e: std::io::Error) -> Self {
        ChibiError::Io(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, ChibiError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_display() {
        let err = ChibiError::Parse("unexpected token".into());
        assert_eq!(err.to_string(), "Parse error: unexpected token");
    }
}
