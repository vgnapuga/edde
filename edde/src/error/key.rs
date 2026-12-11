use std::fmt;

pub type KeyResult<T> = std::result::Result<T, KeyError>;

#[derive(Debug)]
pub enum KeyError {
    Noise(snow::Error),
    InvalidKey,
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Noise(error) => write!(f, "key noise error: {error}"),
            Self::InvalidKey => f.write_str("invalid key length"),
        }
    }
}

impl std::error::Error for KeyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Noise(error) => Some(error),
            Self::InvalidKey => None,
        }
    }
}

impl From<snow::Error> for KeyError {
    fn from(error: snow::Error) -> Self {
        Self::Noise(error)
    }
}
